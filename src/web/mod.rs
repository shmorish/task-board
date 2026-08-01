//! HTTP層。ルーターの組み立てと、ページ・フォーム処理・JSON APIの登録。

pub mod api_response;
pub mod components;
pub mod layout;
pub mod notice;
pub mod pages;
pub mod params;
pub mod query;
pub mod routes;
pub mod styles;

use toasty::Db;
use topcoat::router::{Router, RouterBuilderDiscoverExt};

/// アプリのルーターを組み立てる。
///
/// `#[page]` / `#[layout]` / `#[route]` はリンク時に収集されるので、
/// [`discover`](RouterBuilderDiscoverExt::discover) だけで全ハンドラが載る。
/// データベースハンドルはアプリコンテキストとして共有し、各ハンドラは
/// [`crate::db::handle`] で取り出す。
#[must_use]
pub fn router(db: Db) -> Router {
    Router::builder().discover().app_context(db).build()
}
