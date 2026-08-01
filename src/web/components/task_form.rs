//! タスク追加フォーム。

use topcoat::{
    Result,
    view::{component, view},
};

use crate::task::title::MAX_TITLE_CHARS;

/// 一覧ページ上部に置く新規追加フォーム。
///
/// `maxlength` はサーバー側の検証と同じ上限を使う。ブラウザ側の制限は入力の
/// 補助にすぎないので、値そのものは必ずサーバーで再検証する。
#[component]
pub async fn task_form() -> Result {
    view! {
        <form class="task-form" method="post" action="/tasks">
            <input
                class="input"
                type="text"
                name="title"
                placeholder="やることを入力"
                aria-label="タスクのタイトル"
                maxlength=(MAX_TITLE_CHARS)
                autocomplete="off"
                required=""
            >
            <button class="button primary" type="submit">"追加"</button>
        </form>
    }
}
