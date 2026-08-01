//! タスクのドメイン層。
//!
//! 永続化に触る処理は [`repository`] に閉じ込め、検証（[`title`]）・絞り込み
//! （[`filter`]）・集計（[`summary`]）はデータベース無しで単体テストできる純粋
//! 関数として分けている。

pub mod filter;
pub mod model;
pub mod repository;
pub mod summary;
pub mod title;

pub use filter::TaskFilter;
pub use model::Task;
pub use summary::TaskCounts;
