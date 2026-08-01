//! 統合テスト共通のヘルパ。
//!
//! `topcoat::start` を使わず [`Router::handle`] を直接呼ぶので、ポートを
//! 開かずにHTTPの入口から検証できる。データベースはテストごとに独立した
//! インメモリSQLiteを使う。

// テストファイルごとに使うヘルパが異なるため、未使用の警告は抑止する。
#![allow(dead_code)]

use rust_web::{db, web};
use topcoat::router::{Body, HeaderValue, Method, Request, Response, Router, StatusCode, header};

/// レスポンスボディを読み込む上限（1MiB）。
const BODY_LIMIT: usize = 1 << 20;

/// インメモリDBに接続したテスト用ルーターを組み立てる。
pub async fn test_app() -> Router {
    let db = db::connect(db::IN_MEMORY_URL)
        .await
        .expect("インメモリDBへ接続できませんでした");

    web::router(db)
}

/// `GET` リクエストを組み立てる。
pub fn get(uri: &str) -> Request {
    build(Method::GET, uri, None)
}

/// URLエンコードされたフォームを `POST` する。
pub fn post_form(uri: &str, body: &str) -> Request {
    build(
        Method::POST,
        uri,
        Some(("application/x-www-form-urlencoded", body.to_owned())),
    )
}

/// JSONボディを `POST` する。
pub fn post_json(uri: &str, body: &str) -> Request {
    build(
        Method::POST,
        uri,
        Some(("application/json", body.to_owned())),
    )
}

fn build(method: Method, uri: &str, body: Option<(&str, String)>) -> Request {
    let (content_type, body) = match body {
        Some((content_type, body)) => (Some(content_type), Body::from(body)),
        None => (None, Body::empty()),
    };

    let mut request = Request::new(body);

    *request.method_mut() = method;
    *request.uri_mut() = uri.parse().expect("URIとして解釈できませんでした");

    if let Some(content_type) = content_type {
        request.headers_mut().insert(
            header::CONTENT_TYPE,
            HeaderValue::from_str(content_type).expect("Content-Typeが不正です"),
        );
    }

    request
}

/// レスポンスボディをUTF-8文字列として読む。
pub async fn body_text(response: Response) -> String {
    let bytes = topcoat::router::to_bytes(response.into_body(), BODY_LIMIT)
        .await
        .expect("レスポンスボディを読めませんでした");

    String::from_utf8(bytes.to_vec()).expect("レスポンスボディがUTF-8ではありません")
}

/// `Location` ヘッダーの値。
pub fn location(response: &Response) -> &str {
    response
        .headers()
        .get(header::LOCATION)
        .expect("Locationヘッダーがありません")
        .to_str()
        .expect("LocationヘッダーがASCIIではありません")
}

/// タスクを1件追加し、リダイレクト先を確認する。
pub async fn create_task(app: &Router, title: &str) {
    let body = format!("title={}", urlencode(title));
    let response = app.handle(post_form("/tasks", &body)).await;

    assert_eq!(response.status(), StatusCode::SEE_OTHER);
    assert_eq!(location(&response), "/");
}

/// フォーム値として安全な最小限のパーセントエンコード。
pub fn urlencode(value: &str) -> String {
    value
        .bytes()
        .map(|byte| match byte {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => {
                (byte as char).to_string()
            }
            b' ' => "+".to_owned(),
            _ => format!("%{byte:02X}"),
        })
        .collect()
}
