//! JSON API。
//!
//! 画面はサーバー側で組み立てるのでUIにAPIは不要だが、外部クライアント向けの
//! 入口としてタスクの参照と追加を公開する。

use serde::{Deserialize, Serialize};
use topcoat::{
    Result,
    context::Cx,
    router::{content::Json, error::bad_request, query_params, route},
};

use crate::{
    db,
    task::{
        Task, TaskCounts, TaskFilter, repository, summary::filter_tasks, title::normalize_title,
    },
    web::{
        api_response::{ApiResponse, ResponseMeta},
        query::PageQuery,
    },
};

/// APIが返すタスク表現。
///
/// 永続化モデルと分けておき、モデルの変更がAPIの契約に直接漏れないようにする。
#[derive(Debug, Serialize)]
struct TaskDto {
    id: u64,
    title: String,
    done: bool,
}

impl From<&Task> for TaskDto {
    fn from(task: &Task) -> Self {
        Self {
            id: task.id,
            title: task.title.clone(),
            done: task.done,
        }
    }
}

/// 稼働確認用。
#[route(GET "/api/health")]
async fn health() -> Result<&'static str> {
    Ok("ok")
}

/// タスクを一覧する。`?filter=active|done` で絞り込める。
#[route(GET "/api/tasks")]
async fn list_tasks(cx: &Cx) -> Result<Json<ApiResponse<Vec<TaskDto>>>> {
    let query = query_params::<PageQuery>(cx)?;
    let filter = TaskFilter::from_query(query.filter.as_deref());

    let tasks = repository::all(&mut db::handle(cx)).await?;
    let counts = TaskCounts::from_tasks(&tasks);

    let data = filter_tasks(&tasks, filter)
        .into_iter()
        .map(TaskDto::from)
        .collect();

    Ok(Json(ApiResponse::with_meta(
        data,
        ResponseMeta::from(&counts),
    )))
}

/// 追加するタスク。
#[derive(Deserialize)]
struct NewTask {
    title: String,
}

/// タスクを追加する。検証に失敗した場合は400を返す。
#[route(POST "/api/tasks")]
async fn create_task(cx: &Cx, Json(input): Json<NewTask>) -> Result<Json<ApiResponse<TaskDto>>> {
    let title = normalize_title(&input.title).map_err(|error| bad_request(error.message()))?;

    let task = repository::create(&mut db::handle(cx), &title).await?;

    Ok(Json(ApiResponse::ok(TaskDto::from(&task))))
}
