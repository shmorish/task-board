//! フォーム送信の受け口。
//!
//! いずれも Post/Redirect/Get で応答する（303を返す）ので、リロードで同じ
//! 操作が二度実行されることはない。

use serde::Deserialize;
use topcoat::{
    Result,
    context::Cx,
    router::{
        content::Form,
        error::{RouterErrorExt, SeeOther, see_other},
        path_param, route,
    },
};

use crate::{
    db,
    task::{repository, title::normalize_title},
    web::{notice, params::TaskId},
};

/// タイトルだけを送るフォーム。
#[derive(Deserialize)]
struct TitleForm {
    title: String,
}

/// タスクを追加する。
#[route(POST "/tasks")]
async fn create(cx: &Cx, Form(form): Form<TitleForm>) -> Result<SeeOther> {
    match normalize_title(&form.title) {
        Ok(title) => {
            repository::create(&mut db::handle(cx), &title).await?;

            Ok(see_other("/"))
        }
        // 入力し直せるように一覧へ戻し、理由は識別子だけをクエリで伝える。
        Err(error) => Ok(see_other(&format!("/?notice={}", error.code()))),
    }
}

/// 完了状態を切り替える。
///
/// 一覧からも詳細からも呼ばれるので、遷移先は一覧に揃えている。
#[route(POST "/tasks/{task_id}/toggle")]
async fn toggle(cx: &Cx) -> Result<SeeOther> {
    let id = *path_param::<TaskId>(cx)?;
    let mut db = db::handle(cx);

    let task = repository::find(&mut db, id).await?.ok_or_not_found()?;
    let done = !task.done;

    repository::set_done(&mut db, task, done).await?;

    Ok(see_other("/"))
}

/// タイトルを付け替える。
#[route(POST "/tasks/{task_id}/rename")]
async fn rename(cx: &Cx, Form(form): Form<TitleForm>) -> Result<SeeOther> {
    let id = *path_param::<TaskId>(cx)?;
    let mut db = db::handle(cx);

    let task = repository::find(&mut db, id).await?.ok_or_not_found()?;

    match normalize_title(&form.title) {
        Ok(title) => {
            repository::rename(&mut db, task, title).await?;

            Ok(see_other(&format!("/tasks/{id}")))
        }
        Err(error) => Ok(see_other(&format!("/tasks/{id}?notice={}", error.code()))),
    }
}

/// タスクを削除する。
#[route(POST "/tasks/{task_id}/delete")]
async fn delete(cx: &Cx) -> Result<SeeOther> {
    let id = *path_param::<TaskId>(cx)?;
    let mut db = db::handle(cx);

    // 既に消えているIDは404にする。存在しない操作を成功として返さないため。
    repository::find(&mut db, id).await?.ok_or_not_found()?;
    repository::delete(&mut db, id).await?;

    Ok(see_other(&format!("/?notice={}", notice::DELETED)))
}
