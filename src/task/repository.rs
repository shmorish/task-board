//! タスクの永続化。Toasty のステートメントはこのモジュールにだけ書く。

use toasty::Db;
use topcoat::Result;

use crate::task::Task;

/// すべてのタスクを登録順（ID昇順）で返す。
///
/// 表示側の絞り込みは [`crate::task::summary::filter_tasks`] が受け持つ。
/// 件数が実用上の規模を超えたら、`done` に `#[index]` を付けてクエリ側で
/// 絞り込むよう置き換えること。
///
/// # Errors
///
/// クエリの実行に失敗した場合。
pub async fn all(db: &mut Db) -> Result<Vec<Task>> {
    let tasks = Task::all()
        .order_by(Task::fields().id().asc())
        .exec(db)
        .await?;

    Ok(tasks)
}

/// IDでタスクを1件引く。存在しなければ [`None`]。
///
/// # Errors
///
/// クエリの実行に失敗した場合。「見つからない」はエラーにしない。
pub async fn find(db: &mut Db, id: u64) -> Result<Option<Task>> {
    match Task::get_by_id(db, id).await {
        Ok(task) => Ok(Some(task)),
        Err(error) if error.is_record_not_found() => Ok(None),
        Err(error) => Err(error.into()),
    }
}

/// 未完了のタスクを1件作る。
///
/// `title` は [`crate::task::title::normalize_title`] を通した値を渡すこと。
///
/// # Errors
///
/// 挿入に失敗した場合。
pub async fn create(db: &mut Db, title: &str) -> Result<Task> {
    let task = toasty::create!(Task { title, done: false })
        .exec(db)
        .await?;

    Ok(task)
}

/// 完了状態を書き換える。
///
/// # Errors
///
/// 更新に失敗した場合。
pub async fn set_done(db: &mut Db, mut task: Task, done: bool) -> Result<()> {
    toasty::update!(task { done }).exec(db).await?;

    Ok(())
}

/// タイトルを書き換える。
///
/// `title` は [`crate::task::title::normalize_title`] を通した値を渡すこと。
///
/// # Errors
///
/// 更新に失敗した場合。
pub async fn rename(db: &mut Db, mut task: Task, title: String) -> Result<()> {
    toasty::update!(task { title }).exec(db).await?;

    Ok(())
}

/// タスクを削除する。
///
/// # Errors
///
/// 削除に失敗した場合。
pub async fn delete(db: &mut Db, id: u64) -> Result<()> {
    Task::delete_by_id(db, id).await?;

    Ok(())
}
