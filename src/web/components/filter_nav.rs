//! 絞り込みタブ。

use topcoat::{
    Result,
    view::{class, component, view},
};

use crate::task::{TaskCounts, TaskFilter};

/// 「すべて / 未完了 / 完了」のタブと各件数を表示する。
#[component]
pub async fn filter_nav(current: TaskFilter, counts: &TaskCounts) -> Result {
    view! {
        <nav class="filters" aria-label="絞り込み">
            for filter in TaskFilter::TABS {
                let is_current = filter == current;

                <a
                    class=(class!("filter", "is-current" if is_current))
                    href=(filter.href())
                    if is_current {
                        aria-current="page"
                    }
                >
                    (filter.label())
                    <span class="count">(counts.of(filter))</span>
                </a>
            }
        </nav>
    }
}
