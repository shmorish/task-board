//! 詳細・編集ページ（`GET /tasks/{task_id}`）。

use topcoat::{
    Result,
    context::Cx,
    router::{error::RouterErrorExt, page, path_param, query_params},
    view::view,
};

use crate::{
    db,
    task::{repository, title::MAX_TITLE_CHARS},
    web::{notice::notice_message, params::TaskId, query::PageQuery},
};

#[page("/tasks/{task_id}")]
async fn task_detail(cx: &Cx) -> Result {
    let id = *path_param::<TaskId>(cx)?;

    // 見つからないIDはルートレイアウトが404画面に差し替える。
    let task = repository::find(&mut db::handle(cx), id)
        .await?
        .ok_or_not_found()?;

    let notice = query_params::<PageQuery>(cx)?
        .notice
        .as_deref()
        .and_then(notice_message);

    view! {
        <h1>"タスクの編集"</h1>

        match notice {
            Some(message) => <p class="notice" role="status">(message)</p>,
            None => "",
        }

        <section class="card">
            <h2>"タイトル"</h2>

            <form method="post" action=(("/tasks/", task.id, "/rename"))>
                <div class="task-form">
                    <input
                        class="input"
                        type="text"
                        name="title"
                        value=(&task.title)
                        aria-label="タスクのタイトル"
                        maxlength=(MAX_TITLE_CHARS)
                        required=""
                    >
                    <button class="button primary" type="submit">"保存"</button>
                </div>
            </form>
        </section>

        <section class="card">
            <h2>"状態"</h2>

            <p>
                "現在: "
                if task.done {
                    "完了"
                } else {
                    "未完了"
                }
            </p>

            <div class="detail-actions">
                <form method="post" action=(("/tasks/", task.id, "/toggle"))>
                    <button class="button" type="submit">
                        if task.done {
                            "未完了に戻す"
                        } else {
                            "完了にする"
                        }
                    </button>
                </form>

                <form method="post" action=(("/tasks/", task.id, "/delete"))>
                    <button class="button danger" type="submit">"削除"</button>
                </form>
            </div>
        </section>

        <a class="back-link" href="/">"タスク一覧へ戻る"</a>
    }
}
