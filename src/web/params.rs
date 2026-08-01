//! URLパスから読み取るパラメータの宣言。

use topcoat::router::path_param;

/// `{task_id}` を `u64` として解釈する。
///
/// 数値でない値は404にする。存在しないタスクを開いたときと見え方を揃えるため。
#[path_param(error = not_found)]
pub(crate) struct TaskId(u64);
