//! ページ共通のクエリ文字列。

use topcoat::router::query_params;

/// 一覧・詳細・JSON APIが共通で読むクエリ。
///
/// 解釈側（[`crate::task::TaskFilter::from_query`] と
/// [`crate::web::notice::notice_message`]）が未知の値を無視するので、値の
/// 内容そのものは検証しない。文字列として読めなかったときだけ一覧へ戻す。
#[query_params(error = redirect("/"))]
pub struct PageQuery {
    /// 一覧の絞り込み条件。
    pub filter: Option<String>,
    /// リダイレクト後に表示する通知コード。
    pub notice: Option<String>,
}
