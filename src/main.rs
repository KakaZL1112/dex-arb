mod config;
mod dex;
mod infra;
use anyhow::Result;

#[tokio::main]
async fn main() -> Result<()>{
    tracing_subscriber::fmt::init();
    let config = config::Config::load();

    println!("{}",config.ws_url.to_string());
    println!("{}",config.http_url.to_string());

    let provider = infra::provider::init(&config.ws_url).await?;

    infra::mempool::start(provider.clone()).await?;

    println!("connected!");
    Ok(())
}