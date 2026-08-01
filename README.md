# rust-web — topcoat によるフルスタックタスク管理アプリ

[topcoat](https://github.com/tokio-rs/topcoat) 0.5 と [Toasty](https://github.com/tokio-rs/toasty) 0.7（SQLite）で作ったタスク管理アプリ。
HTMLはすべてサーバー側で組み立てるため、フロントとバックが1つの Rust クレートに同居する。

## 動かす

```sh
# 依存とツールチェーン（rust-toolchain.toml で 1.97.0 に固定済み）
cargo run                      # http://127.0.0.1:3000

# 開発時（自動リビルド + ライブリロード）
cargo install topcoat-cli      # 初回のみ
topcoat dev

# ポートを変える
HOST=0.0.0.0 PORT=8080 cargo run
```

データは `tasks.db`（SQLite ファイル）に永続化される。接続先は `DATABASE_URL` で差し替えられる（例: `DATABASE_URL=sqlite::memory:`）。

## テスト

```sh
cargo test        # 単体38件 + 統合29件
cargo clippy --all-targets
cargo fmt && topcoat fmt   # topcoat fmt は view! などマクロ内を整える
```

統合テストはポートを開かず `Router::handle` を直接呼び、テストごとに独立したインメモリ SQLite を使う。

## 画面とエンドポイント

| メソッド | パス | 内容 |
| --- | --- | --- |
| GET | `/` | 一覧（`?filter=all\|active\|done`、`?notice=<code>`） |
| GET | `/tasks/{task_id}` | 詳細・編集 |
| POST | `/tasks` | 追加 → 303 `/` |
| POST | `/tasks/{task_id}/toggle` | 完了状態の切り替え → 303 `/` |
| POST | `/tasks/{task_id}/rename` | タイトル変更 → 303 `/tasks/{id}` |
| POST | `/tasks/{task_id}/delete` | 削除 → 303 `/?notice=deleted` |
| GET | `/api/tasks` | JSON 一覧（`?filter=` 対応、`meta` に件数） |
| POST | `/api/tasks` | JSON 追加（`{"title": "..."}`） |
| GET | `/api/health` | 稼働確認 |

フォーム系はすべて Post/Redirect/Get で応答するので、リロードで二重登録は起きない。

## 構成

```
src/
├── main.rs                 起動（DB接続 → サーバー起動）
├── lib.rs                  ライブラリ入口（統合テストからも使う）
├── db.rs                   接続・初回スキーマ作成・Cx からのハンドル取得
├── task/                   ドメイン
│   ├── model.rs            Toasty モデル
│   ├── title.rs            タイトル検証（純粋関数）
│   ├── filter.rs           絞り込み条件（純粋関数）
│   ├── summary.rs          件数集計と絞り込み（純粋関数）
│   └── repository.rs       永続化（Toasty のステートメントはここだけ）
└── web/                    HTTP層
    ├── mod.rs              ルーター組み立て（discover + app_context）
    ├── layout.rs           ルートレイアウト（404画面の差し替えを含む）
    ├── params.rs           #[path_param] の宣言
    ├── query.rs            #[query_params] の宣言
    ├── notice.rs           通知コード → 表示文言
    ├── styles.rs           CSS
    ├── api_response.rs     JSON のエンベロープ
    ├── components/         task_form / filter_nav / task_list
    ├── pages/              home / task_detail
    └── routes/             tasks（フォーム受け口）/ api（JSON）
```

DB問い合わせを増やさないため、一覧は全件を1回読み、絞り込みと件数集計はメモリ上で行う（`task/summary.rs`）。件数が実用上の規模を超えたら `done` に `#[index]` を付けてクエリ側で絞り込むこと。

## 設計上の決めごと

- **入力検証は1か所**: フォームもJSON APIも `task::title::normalize_title` を通す。ブラウザ側の `maxlength` は補助にすぎない。
- **エラー通知はコードで渡す**: 入力エラーはリダイレクト先へ識別子（`title-empty` など）だけを載せ、文言は `web::notice` の対応表から引く。利用者の入力をURLや画面に持ち回らない。
- **404の見せ方を揃える**: 存在しないID・数値でないIDはどちらも404。ルートレイアウトが `NotFoundError` を受け止めて共通の404画面に差し替える（ルート未一致のURLはレイアウトを通らず素の404）。
- **モデルとAPI表現を分ける**: `web::routes::api::TaskDto` を挟み、永続化モデルの変更がAPIの契約に直接漏れないようにする。
- **スキーマ作成は初回のみ**: `push_schema` は `CREATE TABLE` を無条件に発行するため、ファイルDBが未作成のときだけ実行する（`db::connect`）。スキーマ変更を伴う運用に入る際は Toasty のマイグレーションへ移行する。

## 未着手（topcoat の機能として残しているもの）

- Tailwind + Topcoat UI（`topcoat ui`）による見た目の作り込み
- `$(...)` / `#[shard]` によるクライアント側の反応性（現状は素のフォーム送信のみ）
- セッション認証（`topcoat-session`）
- `asset!` を使った外部CSS・画像の配信

topcoat 自体が early-stage・experimental であり、破壊的変更が入りうる点には注意。
