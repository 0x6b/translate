use anyhow::Result;
use tracing_subscriber::fmt::init;
use translater::GoogleTranslateClient;

#[tokio::main]
async fn main() -> Result<()> {
    init();

    GoogleTranslateClient::try_new()?.execute().await
}
