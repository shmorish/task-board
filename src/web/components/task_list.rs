//! タスク一覧とその行。

use topcoat::{
    Result,
    view::{class, component, view},
};

use crate::task::{Task, TaskFilter};

/// 絞り込み済みのタスクを並べる。空のときは条件に応じた文言を出す。
#[component]
pub async fn task_list(tasks: &[&Task], filter: TaskFilter) -> Result {
    view! {
        if tasks.is_empty() {
            <p class="empty">(filter.empty_message())</p>
        } else {
            <ul class="task-list">
                for task in tasks {
                    <li class="task">
                        toggle_form(task: task)

                        <a
                            class=(class!("task-title", "is-done" if task.done))
                            href=(("/tasks/", task.id))
                        >
                            (&task.title)
                        </a>

                        delete_form(task: task)
                    </li>
                }
            </ul>
        }
    }
}

/// 完了状態を切り替えるチェックボックス。
///
/// JavaScript を前提にしないため、チェックボックス自体をフォームの送信ボタン
/// として扱う（`onchange` はスクリプトが有効なときの手間を省くだけの補助）。
#[component]
pub async fn toggle_form(task: &Task) -> Result {
    view! {
        <form
            class="inline-form"
            method="post"
            action=(("/tasks/", task.id, "/toggle"))
        >
            <input
                type="checkbox"
                name="done"
                checked=(task.done)
                aria-label=((
                    "「",
                    &task.title,
                    "」の完了状態を切り替える",
                ))
                onchange="this.form.submit()"
            >
            <noscript>
                <button class="button link" type="submit">"切替"</button>
            </noscript>
        </form>
    }
}

/// 一覧から直接削除するボタン。
#[component]
pub async fn delete_form(task: &Task) -> Result {
    view! {
        <form
            class="inline-form"
            method="post"
            action=(("/tasks/", task.id, "/delete"))
        >
            <button
                class="button link danger"
                type="submit"
                aria-label=(("「", &task.title, "」を削除する"))
            >
                "削除"
            </button>
        </form>
    }
}
