//! JSON APIの統合テスト。

mod support;

use serde_json::Value;
use support::{body_text, create_task, get, post_form, post_json, test_app};
use topcoat::router::StatusCode;

/// レスポンスボディをJSONとして読む。
async fn body_json(response: topcoat::router::Response) -> Value {
    let text = body_text(response).await;

    serde_json::from_str(&text).expect("JSONとして解釈できませんでした")
}

#[tokio::test]
async fn health_endpoint_reports_ok() {
    let app = test_app().await;

    let response = app.handle(get("/api/health")).await;

    assert_eq!(response.status(), StatusCode::OK);
    assert_eq!(body_text(response).await, "ok");
}

#[tokio::test]
async fn listing_returns_an_empty_payload_without_tasks() {
    let app = test_app().await;

    let json = body_json(app.handle(get("/api/tasks")).await).await;

    assert_eq!(json["success"], Value::Bool(true));
    assert_eq!(json["data"], Value::Array(vec![]));
    assert_eq!(json["meta"]["total"], 0);
    assert_eq!(json["meta"]["active"], 0);
    assert_eq!(json["meta"]["done"], 0);
}

#[tokio::test]
async fn listing_returns_tasks_with_counts() {
    let app = test_app().await;

    create_task(&app, "APIから読む").await;
    create_task(&app, "完了済みにする").await;
    app.handle(post_form("/tasks/2/toggle", "done=on")).await;

    let json = body_json(app.handle(get("/api/tasks")).await).await;

    assert_eq!(
        json["data"].as_array().expect("配列ではありません").len(),
        2
    );
    assert_eq!(json["data"][0]["id"], 1);
    assert_eq!(json["data"][0]["title"], "APIから読む");
    assert_eq!(json["data"][0]["done"], Value::Bool(false));
    assert_eq!(json["data"][1]["done"], Value::Bool(true));
    assert_eq!(json["meta"]["total"], 2);
    assert_eq!(json["meta"]["active"], 1);
    assert_eq!(json["meta"]["done"], 1);
}

#[tokio::test]
async fn listing_honours_the_filter_query() {
    let app = test_app().await;

    create_task(&app, "未完了だけ残す").await;
    create_task(&app, "完了にする").await;
    app.handle(post_form("/tasks/2/toggle", "done=on")).await;

    let active = body_json(app.handle(get("/api/tasks?filter=active")).await).await;
    let done = body_json(app.handle(get("/api/tasks?filter=done")).await).await;

    assert_eq!(
        active["data"].as_array().expect("配列ではありません").len(),
        1
    );
    assert_eq!(active["data"][0]["title"], "未完了だけ残す");
    assert_eq!(
        done["data"].as_array().expect("配列ではありません").len(),
        1
    );
    assert_eq!(done["data"][0]["title"], "完了にする");

    // meta は絞り込みに関係なく全体の件数を返す。
    assert_eq!(active["meta"]["total"], 2);
}

#[tokio::test]
async fn creating_a_task_returns_the_created_record() {
    let app = test_app().await;

    let response = app
        .handle(post_json("/api/tasks", r#"{"title":"APIで作る"}"#))
        .await;

    assert_eq!(response.status(), StatusCode::OK);

    let json = body_json(response).await;

    assert_eq!(json["success"], Value::Bool(true));
    assert_eq!(json["data"]["id"], 1);
    assert_eq!(json["data"]["title"], "APIで作る");
    assert_eq!(json["data"]["done"], Value::Bool(false));
    // 単体レスポンスに meta は載せない。
    assert!(json.get("meta").is_none());
}

#[tokio::test]
async fn created_task_is_visible_from_the_html_page() {
    let app = test_app().await;

    app.handle(post_json("/api/tasks", r#"{"title":"画面にも出る"}"#))
        .await;

    let html = body_text(app.handle(get("/")).await).await;

    assert!(html.contains("画面にも出る"));
}

#[tokio::test]
async fn creating_with_a_blank_title_is_a_bad_request() {
    let app = test_app().await;

    let response = app
        .handle(post_json("/api/tasks", r#"{"title":"   "}"#))
        .await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);

    // タスクは作られていない。
    let json = body_json(app.handle(get("/api/tasks")).await).await;

    assert_eq!(json["meta"]["total"], 0);
}

#[tokio::test]
async fn creating_with_an_overlong_title_is_a_bad_request() {
    let app = test_app().await;
    let body = serde_json::json!({ "title": "あ".repeat(121) }).to_string();

    let response = app.handle(post_json("/api/tasks", &body)).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn creating_without_a_title_field_is_a_bad_request() {
    let app = test_app().await;

    let response = app.handle(post_json("/api/tasks", "{}")).await;

    assert_eq!(response.status(), StatusCode::BAD_REQUEST);
}

#[tokio::test]
async fn get_is_not_allowed_on_the_form_endpoint() {
    let app = test_app().await;

    let response = app.handle(get("/tasks")).await;

    assert_eq!(response.status(), StatusCode::METHOD_NOT_ALLOWED);
}
