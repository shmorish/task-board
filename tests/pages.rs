//! 画面とフォーム操作の統合テスト。

mod support;

use support::{body_text, create_task, get, location, post_form, test_app, urlencode};
use topcoat::router::StatusCode;

#[tokio::test]
async fn home_shows_the_empty_state_without_tasks() {
    let app = test_app().await;

    let response = app.handle(get("/")).await;

    assert_eq!(response.status(), StatusCode::OK);

    let html = body_text(response).await;

    assert!(html.contains("タスク一覧"));
    assert!(html.contains("タスクがまだありません"));
}

#[tokio::test]
async fn created_task_appears_on_the_home_page() {
    let app = test_app().await;

    create_task(&app, "設計をまとめる").await;

    let html = body_text(app.handle(get("/")).await).await;

    assert!(html.contains("設計をまとめる"));
    assert!(!html.contains("タスクがまだありません"));
}

#[tokio::test]
async fn title_is_trimmed_before_it_is_stored() {
    let app = test_app().await;

    create_task(&app, "   前後に空白   ").await;

    let html = body_text(app.handle(get("/")).await).await;

    assert!(html.contains(">前後に空白<"));
}

#[tokio::test]
async fn blank_title_is_rejected_and_reported() {
    let app = test_app().await;

    let response = app.handle(post_form("/tasks", "title=+++")).await;

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&response), "/?notice=title-empty");

    // リダイレクト先でメッセージが表示され、タスクは作られていない。
    let html = body_text(app.handle(get("/?notice=title-empty")).await).await;

    assert!(html.contains("タイトルを入力してください"));
    assert!(html.contains("タスクがまだありません"));
}

#[tokio::test]
async fn overlong_title_is_rejected() {
    let app = test_app().await;
    let title = "あ".repeat(121);

    let response = app
        .handle(post_form("/tasks", &format!("title={}", urlencode(&title))))
        .await;

    assert_eq!(location(&response), "/?notice=title-too-long");

    let html = body_text(app.handle(get("/")).await).await;

    assert!(html.contains("タスクがまだありません"));
}

#[tokio::test]
async fn toggling_marks_a_task_as_done() {
    let app = test_app().await;

    create_task(&app, "テストを書く").await;

    let response = app.handle(post_form("/tasks/1/toggle", "done=on")).await;

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&response), "/");

    // 完了タブに現れ、未完了タブからは消える。
    let done = body_text(app.handle(get("/?filter=done")).await).await;
    let active = body_text(app.handle(get("/?filter=active")).await).await;

    assert!(done.contains("テストを書く"));
    assert!(!active.contains("テストを書く"));
    assert!(active.contains("未完了のタスクはありません"));
}

#[tokio::test]
async fn toggling_twice_returns_to_the_original_state() {
    let app = test_app().await;

    create_task(&app, "往復させる").await;

    app.handle(post_form("/tasks/1/toggle", "done=on")).await;
    app.handle(post_form("/tasks/1/toggle", "")).await;

    let active = body_text(app.handle(get("/?filter=active")).await).await;

    assert!(active.contains("往復させる"));
}

#[tokio::test]
async fn filters_show_only_matching_tasks() {
    let app = test_app().await;

    create_task(&app, "未完了のまま").await;
    create_task(&app, "完了にする").await;

    app.handle(post_form("/tasks/2/toggle", "done=on")).await;

    let all = body_text(app.handle(get("/")).await).await;
    let active = body_text(app.handle(get("/?filter=active")).await).await;
    let done = body_text(app.handle(get("/?filter=done")).await).await;

    assert!(all.contains("未完了のまま") && all.contains("完了にする"));
    assert!(active.contains("未完了のまま") && !active.contains("完了にする"));
    assert!(!done.contains("未完了のまま") && done.contains("完了にする"));
}

#[tokio::test]
async fn unknown_filter_value_falls_back_to_all() {
    let app = test_app().await;

    create_task(&app, "全部出る").await;

    let response = app.handle(get("/?filter=%3Cscript%3E")).await;

    assert_eq!(response.status(), StatusCode::OK);

    let html = body_text(response).await;

    assert!(html.contains("全部出る"));
}

#[tokio::test]
async fn detail_page_shows_the_task_title() {
    let app = test_app().await;

    create_task(&app, "詳細を開く").await;

    let response = app.handle(get("/tasks/1")).await;

    assert_eq!(response.status(), StatusCode::OK);

    let html = body_text(response).await;

    assert!(html.contains("タスクの編集"));
    assert!(html.contains("詳細を開く"));
}

#[tokio::test]
async fn renaming_updates_the_title() {
    let app = test_app().await;

    create_task(&app, "旧タイトル").await;

    let body = format!("title={}", urlencode("新タイトル"));
    let response = app.handle(post_form("/tasks/1/rename", &body)).await;

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&response), "/tasks/1");

    let html = body_text(app.handle(get("/")).await).await;

    assert!(html.contains("新タイトル"));
    assert!(!html.contains("旧タイトル"));
}

#[tokio::test]
async fn renaming_with_a_blank_title_keeps_the_original() {
    let app = test_app().await;

    create_task(&app, "変えない").await;

    let response = app.handle(post_form("/tasks/1/rename", "title=+")).await;

    assert_eq!(location(&response), "/tasks/1?notice=title-empty");

    let html = body_text(app.handle(get("/tasks/1?notice=title-empty")).await).await;

    assert!(html.contains("変えない"));
    assert!(html.contains("タイトルを入力してください"));
}

#[tokio::test]
async fn deleting_removes_the_task() {
    let app = test_app().await;

    create_task(&app, "消えるタスク").await;

    let response = app.handle(post_form("/tasks/1/delete", "")).await;

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&response), "/?notice=deleted");

    let html = body_text(app.handle(get("/?notice=deleted")).await).await;

    assert!(!html.contains("消えるタスク"));
    assert!(html.contains("タスクを削除しました"));
}

#[tokio::test]
async fn deleting_the_same_task_twice_reports_not_found() {
    let app = test_app().await;

    create_task(&app, "一度だけ消せる").await;

    app.handle(post_form("/tasks/1/delete", "")).await;

    let response = app.handle(post_form("/tasks/1/delete", "")).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn detail_page_of_a_missing_task_is_a_not_found_page() {
    let app = test_app().await;

    let response = app.handle(get("/tasks/999")).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);

    let html = body_text(response).await;

    // レイアウトを通した404画面が返る。
    assert!(html.contains("ページが見つかりません"));
}

#[tokio::test]
async fn non_numeric_task_id_is_a_not_found_page() {
    let app = test_app().await;

    let response = app.handle(get("/tasks/abc")).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn unknown_path_is_a_not_found_response() {
    let app = test_app().await;

    let response = app.handle(get("/does-not-exist")).await;

    assert_eq!(response.status(), StatusCode::NOT_FOUND);
}

#[tokio::test]
async fn titles_are_escaped_in_the_rendered_html() {
    let app = test_app().await;

    create_task(&app, r#"<script>alert("1")</script>"#).await;

    let html = body_text(app.handle(get("/")).await).await;

    // テキストノードでは `<` と `>` がエスケープされる。
    assert!(html.contains(r#"&lt;script&gt;alert("1")&lt;/script&gt;"#));

    // タグとして解釈されうる位置には生のまま出ていない。
    assert!(!html.contains("><script>"));

    // 属性値では引用符がエスケープされるので、属性を抜け出せない。
    // （`<` と `>` は引用符付き属性値の中では通常の文字なのでそのまま残る）
    assert!(html.contains("&quot;1&quot;"));
    assert!(!html.contains(r#"aria-label="「<script>alert("1")"#));
}

#[tokio::test]
async fn counts_are_shown_for_each_filter_tab() {
    let app = test_app().await;

    create_task(&app, "1件目").await;
    create_task(&app, "2件目").await;

    app.handle(post_form("/tasks/1/toggle", "done=on")).await;

    let html = body_text(app.handle(get("/")).await).await;

    assert!(html.contains("すべて"));
    assert!(html.contains("未完了"));
    assert!(html.contains("完了"));
    // 全2件・未完了1件・完了1件の件数がタブに出る。
    assert_eq!(html.matches(r#"<span class="count">1</span>"#).count(), 2);
    assert_eq!(html.matches(r#"<span class="count">2</span>"#).count(), 1);
}
