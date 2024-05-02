use anyhow::Result;
use translate::client::GoogleTranslateClient;

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    GoogleTranslateClient::try_new().await?.execute().await
}
