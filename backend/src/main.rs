mod shutdown;

use backend::{config::Config, create_app, db};
use std::net::SocketAddr;

#[tokio::main]
async fn main() {
    let cfg = Config::load();
    let pool = db::init_pool(&cfg.database_url).await;
    let app = create_app(pool);

    let addr = SocketAddr::new(cfg.host, cfg.port);
    let listener = tokio::net::TcpListener::bind(addr).await.unwrap();
    axum::serve(listener, app)
        .with_graceful_shutdown(shutdown::signal())
        .await
        .unwrap();
}