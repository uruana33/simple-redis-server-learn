use anyhow::Result;
use lazy_static::lazy_static;
use simple_redis_server::{process::stream_handler, Backend};
use tokio::net::TcpListener;
use tracing::{error, info};

lazy_static! {
    static ref BACKEND: Backend = Backend::default();
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();
    let addr = "127.0.0.1:6379";
    let listener = TcpListener::bind(addr).await?;
    info!("Listening on {}", addr);
    loop {
        let (socket, addr) = listener.accept().await?;
        info!("Accepted connection from {}", addr);
        tokio::spawn(async move {
            let ret = stream_handler(socket, BACKEND.clone()).await;
            if let Err(e) = ret {
                error!("Error: {}", e);
            }
        });
    }
}
