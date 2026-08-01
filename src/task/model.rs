//! 永続化モデル。

/// タスク1件。
///
/// `id` はデータベース側の自動採番に任せる。
#[derive(Debug, toasty::Model)]
pub struct Task {
    #[key]
    #[auto]
    pub id: u64,

    pub title: String,

    pub done: bool,
}
