//! タスクタイトルの検証。
//!
//! フォームとJSON APIの両方がここを通るので、入力の正規化ルールは1か所だけ。

/// タイトルの最大文字数。バイト数ではなく文字数で数える。
pub const MAX_TITLE_CHARS: usize = 120;

/// タイトルが受け付けられなかった理由。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum TitleError {
    /// 空文字、または空白だけだった。
    Empty,
    /// [`MAX_TITLE_CHARS`] を超えていた。
    TooLong {
        /// 実際の文字数。
        chars: usize,
    },
}

impl TitleError {
    /// [`TitleError::Empty`] の識別子。
    pub const EMPTY_CODE: &'static str = "title-empty";

    /// [`TitleError::TooLong`] の識別子。
    pub const TOO_LONG_CODE: &'static str = "title-too-long";

    /// リダイレクト先のクエリに載せる短い識別子。
    ///
    /// 利用者の入力そのものをURLに載せないための対応。
    #[must_use]
    pub const fn code(self) -> &'static str {
        match self {
            Self::Empty => Self::EMPTY_CODE,
            Self::TooLong { .. } => Self::TOO_LONG_CODE,
        }
    }

    /// JSON APIの `error` フィールドに載せる説明。
    #[must_use]
    pub fn message(self) -> String {
        match self {
            Self::Empty => "タイトルを入力してください。".to_owned(),
            Self::TooLong { chars } => {
                format!(
                    "タイトルは{MAX_TITLE_CHARS}文字以内で入力してください（現在{chars}文字）。"
                )
            }
        }
    }
}

impl std::fmt::Display for TitleError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.message())
    }
}

impl std::error::Error for TitleError {}

/// 入力されたタイトルを前後の空白を落として検証する。
///
/// # Errors
///
/// 空白のみ、または [`MAX_TITLE_CHARS`] を超える場合。
pub fn normalize_title(raw: &str) -> Result<String, TitleError> {
    let trimmed = raw.trim();

    if trimmed.is_empty() {
        return Err(TitleError::Empty);
    }

    let chars = trimmed.chars().count();

    if chars > MAX_TITLE_CHARS {
        return Err(TitleError::TooLong { chars });
    }

    Ok(trimmed.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn trims_surrounding_whitespace() {
        assert_eq!(
            normalize_title("  買い物に行く \n"),
            Ok("買い物に行く".to_owned())
        );
    }

    #[test]
    fn keeps_inner_whitespace() {
        assert_eq!(
            normalize_title("設計 と 実装"),
            Ok("設計 と 実装".to_owned())
        );
    }

    #[test]
    fn rejects_empty_input() {
        assert_eq!(normalize_title(""), Err(TitleError::Empty));
    }

    #[test]
    fn rejects_whitespace_only_input() {
        assert_eq!(normalize_title(" \t\u{3000}\n"), Err(TitleError::Empty));
    }

    #[test]
    fn accepts_input_at_the_length_limit() {
        let title = "あ".repeat(MAX_TITLE_CHARS);

        assert_eq!(normalize_title(&title), Ok(title));
    }

    #[test]
    fn rejects_input_over_the_length_limit() {
        let title = "あ".repeat(MAX_TITLE_CHARS + 1);

        assert_eq!(
            normalize_title(&title),
            Err(TitleError::TooLong {
                chars: MAX_TITLE_CHARS + 1
            })
        );
    }

    #[test]
    fn counts_characters_not_bytes() {
        // 3バイト文字を上限ぴったり並べてもバイト数では超過している。
        let title = "あ".repeat(MAX_TITLE_CHARS);

        assert!(title.len() > MAX_TITLE_CHARS);
        assert!(normalize_title(&title).is_ok());
    }

    #[test]
    fn error_codes_are_distinct() {
        assert_ne!(
            TitleError::Empty.code(),
            TitleError::TooLong { chars: 1 }.code()
        );
    }

    #[test]
    fn too_long_message_mentions_the_actual_length() {
        let message = TitleError::TooLong { chars: 200 }.message();

        assert!(message.contains("200"));
        assert!(message.contains(&MAX_TITLE_CHARS.to_string()));
    }
}
