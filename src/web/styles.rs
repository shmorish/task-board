//! アプリのスタイルシート。
//!
//! Tailwind やアセットバンドラを持ち込まずに済ませるため、CSSは1つの定数に
//! まとめてルートレイアウトの `<style>` に埋め込む。外部ファイルに切り出す
//! 段階になったら `asset!` とアセットバンドルへ移す。

/// `<style>` にそのまま流し込むCSS。
pub const APP_CSS: &str = r"
:root {
  color-scheme: light dark;
  --bg: #f6f7f9;
  --surface: #ffffff;
  --border: #dfe3e8;
  --text: #1b1f24;
  --muted: #616a75;
  --accent: #2f6fed;
  --danger: #c0392b;
  --radius: 10px;
}

@media (prefers-color-scheme: dark) {
  :root {
    --bg: #16181d;
    --surface: #1e2126;
    --border: #333841;
    --text: #e8eaed;
    --muted: #9aa3ae;
    --accent: #6f9dff;
    --danger: #ef7b6d;
  }
}

* { box-sizing: border-box; }

body {
  margin: 0;
  background: var(--bg);
  color: var(--text);
  font-family: system-ui, -apple-system, 'Hiragino Sans', 'Noto Sans JP', sans-serif;
  line-height: 1.6;
}

.site-header {
  border-bottom: 1px solid var(--border);
  background: var(--surface);
  padding: 0.9rem 1.25rem;
}

.brand {
  color: var(--text);
  font-size: 1.05rem;
  font-weight: 700;
  text-decoration: none;
}

main {
  margin: 0 auto;
  max-width: 46rem;
  padding: 2rem 1.25rem 4rem;
}

h1 { font-size: 1.5rem; margin: 0 0 1.25rem; }
h2 { font-size: 1.15rem; margin: 0 0 0.75rem; }

a { color: var(--accent); }

.card {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  margin-bottom: 1.25rem;
  padding: 1.25rem;
}

.notice {
  background: color-mix(in srgb, var(--danger) 12%, transparent);
  border: 1px solid var(--danger);
  border-radius: var(--radius);
  color: var(--danger);
  margin: 0 0 1.25rem;
  padding: 0.7rem 0.9rem;
}

.task-form { display: flex; gap: 0.6rem; margin-bottom: 1.5rem; }
.task-form .input { flex: 1; }

.input {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  color: var(--text);
  font: inherit;
  padding: 0.55rem 0.7rem;
  width: 100%;
}

.button {
  background: var(--surface);
  border: 1px solid var(--border);
  border-radius: var(--radius);
  color: var(--text);
  cursor: pointer;
  font: inherit;
  padding: 0.55rem 1rem;
  white-space: nowrap;
}

.button:hover { border-color: var(--accent); }
.button.primary { background: var(--accent); border-color: var(--accent); color: #ffffff; }
.button.danger { color: var(--danger); }
.button.link { background: none; border: none; padding: 0.2rem 0.4rem; text-decoration: underline; }

:where(a, .button, .input):focus-visible {
  outline: 2px solid var(--accent);
  outline-offset: 2px;
}

.filters { display: flex; gap: 0.5rem; margin-bottom: 1rem; }

.filter {
  border: 1px solid var(--border);
  border-radius: 999px;
  color: var(--muted);
  padding: 0.3rem 0.85rem;
  text-decoration: none;
}

.filter.is-current { background: var(--surface); border-color: var(--accent); color: var(--accent); }
.filter .count { font-variant-numeric: tabular-nums; margin-left: 0.35rem; }

.task-list { list-style: none; margin: 0; padding: 0; }

.task {
  align-items: center;
  border: 1px solid var(--border);
  border-radius: var(--radius);
  background: var(--surface);
  display: flex;
  gap: 0.75rem;
  margin-bottom: 0.5rem;
  padding: 0.6rem 0.85rem;
}

.task-title { color: var(--text); flex: 1; text-decoration: none; }
.task-title:hover { text-decoration: underline; }
.task-title.is-done { color: var(--muted); text-decoration: line-through; }

.inline-form { display: inline-flex; margin: 0; }

.empty { color: var(--muted); }

.detail-actions { display: flex; gap: 0.6rem; margin-top: 1rem; }
.back-link { display: inline-block; margin-top: 1.5rem; }
";
