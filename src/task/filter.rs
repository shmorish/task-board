//! 一覧の絞り込み条件。

/// 一覧に表示するタスクの範囲。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub enum TaskFilter {
    /// すべてのタスク。
    #[default]
    All,
    /// 未完了のタスクだけ。
    Active,
    /// 完了したタスクだけ。
    Done,
}

impl TaskFilter {
    /// 画面のタブに並べる順序。
    pub const TABS: [Self; 3] = [Self::All, Self::Active, Self::Done];

    /// クエリ文字列の値から復元する。
    ///
    /// 未知の値はエラーにせず [`TaskFilter::All`] として扱う。手で書き換えられた
    /// URLでもエラー画面を出さないため。
    #[must_use]
    pub fn from_query(value: Option<&str>) -> Self {
        match value {
            Some("active") => Self::Active,
            Some("done") => Self::Done,
            _ => Self::All,
        }
    }

    /// クエリ文字列に載せる値。
    #[must_use]
    pub const fn as_query(self) -> &'static str {
        match self {
            Self::All => "all",
            Self::Active => "active",
            Self::Done => "done",
        }
    }

    /// 画面に表示するラベル。
    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::All => "すべて",
            Self::Active => "未完了",
            Self::Done => "完了",
        }
    }

    /// この条件で一覧を開くためのパス。
    #[must_use]
    pub const fn href(self) -> &'static str {
        match self {
            Self::All => "/",
            Self::Active => "/?filter=active",
            Self::Done => "/?filter=done",
        }
    }

    /// 一覧が空のときに表示する文言。
    #[must_use]
    pub const fn empty_message(self) -> &'static str {
        match self {
            Self::All => "タスクがまだありません。最初のタスクを追加してください。",
            Self::Active => "未完了のタスクはありません。",
            Self::Done => "完了したタスクはまだありません。",
        }
    }

    /// 完了状態がこの条件に合うかどうか。
    #[must_use]
    pub const fn matches(self, done: bool) -> bool {
        match self {
            Self::All => true,
            Self::Active => !done,
            Self::Done => done,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn defaults_to_all() {
        assert_eq!(TaskFilter::default(), TaskFilter::All);
    }

    #[test]
    fn parses_known_query_values() {
        assert_eq!(TaskFilter::from_query(Some("active")), TaskFilter::Active);
        assert_eq!(TaskFilter::from_query(Some("done")), TaskFilter::Done);
        assert_eq!(TaskFilter::from_query(Some("all")), TaskFilter::All);
    }

    #[test]
    fn falls_back_to_all_for_unknown_or_missing_values() {
        assert_eq!(TaskFilter::from_query(None), TaskFilter::All);
        assert_eq!(TaskFilter::from_query(Some("")), TaskFilter::All);
        assert_eq!(TaskFilter::from_query(Some("ACTIVE")), TaskFilter::All);
        assert_eq!(TaskFilter::from_query(Some("<script>")), TaskFilter::All);
    }

    #[test]
    fn query_values_round_trip() {
        for filter in TaskFilter::TABS {
            assert_eq!(TaskFilter::from_query(Some(filter.as_query())), filter);
        }
    }

    #[test]
    fn all_matches_both_states() {
        assert!(TaskFilter::All.matches(true));
        assert!(TaskFilter::All.matches(false));
    }

    #[test]
    fn active_matches_only_unfinished_tasks() {
        assert!(TaskFilter::Active.matches(false));
        assert!(!TaskFilter::Active.matches(true));
    }

    #[test]
    fn done_matches_only_finished_tasks() {
        assert!(TaskFilter::Done.matches(true));
        assert!(!TaskFilter::Done.matches(false));
    }

    #[test]
    fn every_tab_has_its_own_label_and_href() {
        let labels: Vec<_> = TaskFilter::TABS
            .iter()
            .map(|filter| filter.label())
            .collect();
        let hrefs: Vec<_> = TaskFilter::TABS
            .iter()
            .map(|filter| filter.href())
            .collect();

        assert_eq!(labels.len(), 3);
        assert_eq!(hrefs.len(), 3);

        for tab in TaskFilter::TABS {
            assert_eq!(
                labels.iter().filter(|label| **label == tab.label()).count(),
                1
            );
            assert_eq!(hrefs.iter().filter(|href| **href == tab.href()).count(), 1);
        }
    }
}
