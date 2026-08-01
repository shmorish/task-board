//! リダイレクト後に表示するメッセージの解決。
//!
//! 入力エラーは Post/Redirect/Get でやり直すため、理由はクエリに載せて次の
//! GETへ渡す。載せるのは短い識別子だけで、画面に出す文言はここで対応表から
//! 引く。利用者の入力をそのままURLや画面に持ち回さないための設計。

use crate::task::title::{MAX_TITLE_CHARS, TitleError};

/// 削除完了を伝える通知コード。
pub const DELETED: &str = "deleted";

/// 通知コードに対応する文言。未知のコードには何も表示しない。
#[must_use]
pub fn notice_message(code: &str) -> Option<String> {
    match code {
        TitleError::EMPTY_CODE => Some(TitleError::Empty.message()),
        // 実際の文字数はリダイレクト先へ持ち回さないので上限だけを伝える。
        TitleError::TOO_LONG_CODE => Some(format!(
            "タイトルは{MAX_TITLE_CHARS}文字以内で入力してください。"
        )),
        DELETED => Some("タスクを削除しました。".to_owned()),
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_empty_title_notice() {
        assert_eq!(
            notice_message(TitleError::Empty.code()),
            Some(TitleError::Empty.message())
        );
    }

    #[test]
    fn resolves_too_long_title_notice() {
        let message = notice_message(TitleError::TooLong { chars: 500 }.code());

        assert!(message.is_some_and(|message| message.contains(&MAX_TITLE_CHARS.to_string())));
    }

    #[test]
    fn resolves_deleted_notice() {
        assert!(notice_message(DELETED).is_some());
    }

    #[test]
    fn ignores_unknown_codes() {
        assert_eq!(notice_message(""), None);
        assert_eq!(notice_message("unknown"), None);
    }

    #[test]
    fn ignores_injected_markup() {
        // クエリを手で書き換えられても表示対象にはならない。
        assert_eq!(notice_message("<script>alert(1)</script>"), None);
    }
}
