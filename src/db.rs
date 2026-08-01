//! データベース接続とリクエストからのハンドル取得。

use toasty::Db;
use topcoat::{
    Result,
    context::{Cx, app_context},
};

/// 接続先を差し替えるための環境変数名。
pub const DATABASE_URL_ENV: &str = "DATABASE_URL";

/// 既定の接続先。カレントディレクトリのファイルDBに永続化する。
pub const DEFAULT_DATABASE_URL: &str = "sqlite:tasks.db";

/// テスト用のインメモリ接続先。プロセス終了で消える。
pub const IN_MEMORY_URL: &str = "sqlite::memory:";

/// `url` に接続し、必要ならスキーマを作成した [`Db`] を返す。
///
/// `push_schema` は `CREATE TABLE` を無条件に発行するため、既存のファイルDBに
/// 対して呼ぶと失敗する。そこで接続前にファイルの有無を見て初回だけ実行する。
/// スキーマ変更を伴う運用に入る際は Toasty のマイグレーションへ移行すること。
///
/// # Errors
///
/// 接続に失敗した場合、または初回のスキーマ作成に失敗した場合。
pub async fn connect(url: &str) -> Result<Db> {
    let needs_schema = needs_schema(url);

    let db = Db::builder()
        .models(toasty::models!(crate::*))
        .connect(url)
        .await
        .map_err(|error| context(error, format_args!("データベースへ接続できません ({url})")))?;

    if needs_schema {
        db.push_schema()
            .await
            .map_err(|error| context(error, format_args!("スキーマの作成に失敗しました")))?;
    }

    Ok(db)
}

/// Toasty のエラーに利用者向けの説明を重ねる。
///
/// もとのエラーは原因として保持されるので、`{error:#}` で連鎖ごと表示できる。
fn context(error: toasty::Error, message: std::fmt::Arguments<'_>) -> toasty::Error {
    error.context(toasty::Error::from_args(message))
}

/// リクエストコンテキストからデータベースハンドルを取り出す。
///
/// Toasty のステートメントは可変ハンドルを要求する。[`Db`] は接続プールへの
/// ハンドルなので、複製してもコストはほとんどかからない。
///
/// # Panics
///
/// ルーターに [`Db`] を登録せずに呼び出した場合。
#[must_use]
pub fn handle(cx: &Cx) -> Db {
    app_context::<Db>(cx).clone()
}

/// スキーマ作成が必要な接続先かどうかを判定する。
///
/// ファイルDBは未作成のときだけ、それ以外（インメモリなど）は毎回必要になる。
fn needs_schema(url: &str) -> bool {
    match sqlite_file_path(url) {
        Some(path) => !std::path::Path::new(path).exists(),
        None => true,
    }
}

/// SQLite のURLからファイルパスを取り出す。ファイルDB以外では [`None`]。
fn sqlite_file_path(url: &str) -> Option<&str> {
    let path = url.strip_prefix("sqlite:")?;

    // `sqlite::memory:` や `sqlite:file::memory:?cache=shared` はファイルを持たない。
    if path.starts_with(':') || path.contains(":memory:") {
        return None;
    }

    (!path.is_empty()).then_some(path)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sqlite_file_path_extracts_relative_path() {
        assert_eq!(sqlite_file_path("sqlite:tasks.db"), Some("tasks.db"));
    }

    #[test]
    fn sqlite_file_path_extracts_absolute_path() {
        assert_eq!(
            sqlite_file_path("sqlite:/tmp/tasks.db"),
            Some("/tmp/tasks.db")
        );
    }

    #[test]
    fn sqlite_file_path_rejects_in_memory_urls() {
        assert_eq!(sqlite_file_path(IN_MEMORY_URL), None);
        assert_eq!(sqlite_file_path("sqlite:file::memory:?cache=shared"), None);
    }

    #[test]
    fn sqlite_file_path_rejects_other_backends() {
        assert_eq!(sqlite_file_path("postgresql://localhost/tasks"), None);
    }

    #[test]
    fn sqlite_file_path_rejects_empty_path() {
        assert_eq!(sqlite_file_path("sqlite:"), None);
    }

    #[test]
    fn in_memory_urls_always_need_schema() {
        assert!(needs_schema(IN_MEMORY_URL));
    }

    #[test]
    fn missing_database_file_needs_schema() {
        assert!(needs_schema("sqlite:/tmp/rust-web-does-not-exist.db"));
    }

    #[test]
    fn existing_database_file_keeps_its_schema() {
        // このテスト自身のソースファイルを「存在するファイル」として使う。
        let url = format!("sqlite:{}", file!());

        assert!(!needs_schema(&url));
    }
}
