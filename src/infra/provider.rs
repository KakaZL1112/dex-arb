use anyhow::Result;
use ethers::providers::{Provider, Ws};

pub async fn init(ws_url: &str) -> Result<Provider<Ws>> {
    let provider = Provider::<Ws>::connect(ws_url).await?;
    Ok(provider)
}
