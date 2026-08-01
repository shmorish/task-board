use rust_web::{db, web};

#[tokio::main]
async fn main() {
    if let Err(error) = run().await {
        eprintln!("起動に失敗しました: {error:#}");
        std::process::exit(1);
    }
}

/// データベースへ接続し、HTTPサーバーを起動する。
async fn run() -> topcoat::Result<()> {
    let database_url =
        std::env::var(db::DATABASE_URL_ENV).unwrap_or_else(|_| db::DEFAULT_DATABASE_URL.to_owned());

    let db = db::connect(&database_url).await?;

    // 既定は 127.0.0.1:3000。HOST と PORT で変更できる。
    topcoat::start(web::router(db)).await?;

    Ok(())
}
