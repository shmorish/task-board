//! JSON APIのレスポンス形式。

use serde::Serialize;

use crate::task::TaskCounts;

/// JSON APIの共通エンベロープ。
///
/// 失敗はHTTPステータス（400や404）で表すため、このエンベロープは成功時だけ
/// を扱う。`success` はクライアントが分岐しやすいように常に載せる。
#[derive(Debug, Serialize)]
pub struct ApiResponse<T> {
    /// 常に `true`。
    pub success: bool,
    /// 本体。
    pub data: T,
    /// 一覧系のみが持つ付加情報。
    #[serde(skip_serializing_if = "Option::is_none")]
    pub meta: Option<ResponseMeta>,
}

impl<T> ApiResponse<T> {
    /// 本体だけを返す。
    #[must_use]
    pub const fn ok(data: T) -> Self {
        Self {
            success: true,
            data,
            meta: None,
        }
    }

    /// 本体と件数情報を返す。
    #[must_use]
    pub const fn with_meta(data: T, meta: ResponseMeta) -> Self {
        Self {
            success: true,
            data,
            meta: Some(meta),
        }
    }
}

/// 一覧レスポンスに添える件数情報。
#[derive(Debug, Serialize)]
pub struct ResponseMeta {
    /// 全件数。
    pub total: usize,
    /// 未完了の件数。
    pub active: usize,
    /// 完了済みの件数。
    pub done: usize,
}

impl From<&TaskCounts> for ResponseMeta {
    fn from(counts: &TaskCounts) -> Self {
        Self {
            total: counts.total,
            active: counts.active,
            done: counts.done,
        }
    }
}
