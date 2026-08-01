//! 一覧ページ（`GET /`）。

use topcoat::{
    Result,
    context::Cx,
    router::{page, query_params},
    view::view,
};

use crate::{
    db,
    task::{TaskCounts, TaskFilter, repository, summary::filter_tasks},
    web::{
        components::{filter_nav::filter_nav, task_form::task_form, task_list::task_list},
        notice::notice_message,
        query::PageQuery,
    },
};

#[page("/")]
async fn home(cx: &Cx) -> Result {
    let query = query_params::<PageQuery>(cx)?;
    let filter = TaskFilter::from_query(query.filter.as_deref());

    // 全件を1回だけ読み、絞り込みと件数集計はメモリ上で行う。
    let tasks = repository::all(&mut db::handle(cx)).await?;
    let counts = TaskCounts::from_tasks(&tasks);
    let visible = filter_tasks(&tasks, filter);

    let notice = query.notice.as_deref().and_then(notice_message);

    view! {
        <h1>"タスク一覧"</h1>

        match notice {
            Some(message) => <p class="notice" role="status">(message)</p>,
            None => "",
        }

        task_form()
        filter_nav(current: filter, counts: &counts)
        task_list(tasks: &visible, filter: filter)
    }
}
