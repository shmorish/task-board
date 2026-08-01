//! 取得済みタスクの集計と絞り込み。
//!
//! 一覧ページは全件を1回だけ読み、表示用の絞り込みと件数集計をここで行う。
//! データベースへ問い合わせを増やさずに済み、純粋関数なので単体テストも容易。

use crate::task::{Task, TaskFilter};

/// 完了状態ごとの件数。
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct TaskCounts {
    /// 全件数。
    pub total: usize,
    /// 未完了の件数。
    pub active: usize,
    /// 完了済みの件数。
    pub done: usize,
}

impl TaskCounts {
    /// 取得済みのタスクから件数を数える。
    #[must_use]
    pub fn from_tasks(tasks: &[Task]) -> Self {
        let done = tasks.iter().filter(|task| task.done).count();

        Self {
            total: tasks.len(),
            active: tasks.len() - done,
            done,
        }
    }

    /// 絞り込み条件に対応する件数。
    #[must_use]
    pub const fn of(&self, filter: TaskFilter) -> usize {
        match filter {
            TaskFilter::All => self.total,
            TaskFilter::Active => self.active,
            TaskFilter::Done => self.done,
        }
    }
}

/// 絞り込み条件に合うタスクだけを、元の順序のまま借用で返す。
#[must_use]
pub fn filter_tasks(tasks: &[Task], filter: TaskFilter) -> Vec<&Task> {
    tasks
        .iter()
        .filter(|task| filter.matches(task.done))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// テスト用のタスクを組み立てる。
    fn task(id: u64, title: &str, done: bool) -> Task {
        Task {
            id,
            title: title.to_owned(),
            done,
        }
    }

    fn sample() -> Vec<Task> {
        vec![
            task(1, "設計する", false),
            task(2, "実装する", true),
            task(3, "テストを書く", false),
        ]
    }

    #[test]
    fn counts_empty_input_as_all_zero() {
        assert_eq!(TaskCounts::from_tasks(&[]), TaskCounts::default());
    }

    #[test]
    fn counts_each_state() {
        let counts = TaskCounts::from_tasks(&sample());

        assert_eq!(counts.total, 3);
        assert_eq!(counts.active, 2);
        assert_eq!(counts.done, 1);
    }

    #[test]
    fn active_and_done_always_sum_to_total() {
        let counts = TaskCounts::from_tasks(&sample());

        assert_eq!(counts.active + counts.done, counts.total);
    }

    #[test]
    fn counts_are_readable_per_filter() {
        let counts = TaskCounts::from_tasks(&sample());

        assert_eq!(counts.of(TaskFilter::All), 3);
        assert_eq!(counts.of(TaskFilter::Active), 2);
        assert_eq!(counts.of(TaskFilter::Done), 1);
    }

    #[test]
    fn all_filter_keeps_every_task() {
        let tasks = sample();

        let ids: Vec<_> = filter_tasks(&tasks, TaskFilter::All)
            .iter()
            .map(|task| task.id)
            .collect();

        assert_eq!(ids, vec![1, 2, 3]);
    }

    #[test]
    fn active_filter_keeps_unfinished_tasks_in_order() {
        let tasks = sample();

        let ids: Vec<_> = filter_tasks(&tasks, TaskFilter::Active)
            .iter()
            .map(|task| task.id)
            .collect();

        assert_eq!(ids, vec![1, 3]);
    }

    #[test]
    fn done_filter_keeps_finished_tasks() {
        let tasks = sample();

        let ids: Vec<_> = filter_tasks(&tasks, TaskFilter::Done)
            .iter()
            .map(|task| task.id)
            .collect();

        assert_eq!(ids, vec![2]);
    }

    #[test]
    fn filtering_an_empty_list_yields_nothing() {
        assert!(filter_tasks(&[], TaskFilter::Active).is_empty());
    }
}
