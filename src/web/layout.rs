//! すべてのページを包むルートレイアウト。

use topcoat::{
    Result,
    router::{StatusCode, error::NotFoundError, layout},
    view::{Unescaped, view},
};

use crate::web::styles::APP_CSS;

/// HTML全体の骨組みを組み立てる。
///
/// ページが返した [`NotFoundError`] はここで受け止めて、同じ見た目の404
/// 画面に差し替える。ルートに一致しないURLはレイアウトへ届かず、ルーターが
/// 素の404を返す。
#[layout("/")]
async fn root_layout(slot: Result) -> Result {
    let content = match slot {
        Err(error) if error.downcast_ref::<NotFoundError>().is_some() => view! {
            (StatusCode::NOT_FOUND)
            <h1>"ページが見つかりません"</h1>
            <p class="empty">
                "URLが変わったか、タスクが削除された可能性があります。"
            </p>
            <p><a class="back-link" href="/">"タスク一覧へ戻る"</a></p>
        },
        content => content,
    }?;

    view! {
        <!DOCTYPE html>
        <html lang="ja">
            <head>
                <meta charset="utf-8">
                <meta name="viewport" content="width=device-width, initial-scale=1">
                <title>"タスク管理"</title>
                // CSSは信頼できる自前の文字列なので、HTMLエスケープを通さずに出す。
                <style>(Unescaped::new_unchecked(APP_CSS))</style>
                // `topcoat dev` のライブリロード用スクリプト。
                topcoat::dev::script()
            </head>
            <body>
                <header class="site-header">
                    <a class="brand" href="/">"Task Board"</a>
                </header>
                <main>(content)</main>
            </body>
        </html>
    }
}
