use std::process::exit;

use anyhow::Result;
use clap::Parser;
use log::{error, trace, warn};
use translate::{
    client::{supported_languages, GoogleTranslateClient},
    clipboard,
    print::{Printer, Theme},
};

#[derive(Parser)]
#[clap(version, author)]
pub struct Args {
    /// language code translated from
    #[clap(short, long, default_value = "auto")]
    pub from: String,

    /// language code translated to
    #[clap(short, long, default_value = "ja")]
    pub to: String,

    /// Lists available language codes and exit
    #[clap(short, long)]
    pub list: bool,

    /// color scheme to display result
    #[clap(long, default_value = "dark")]
    pub theme: Theme,

    /// separate character
    #[clap(long, default_value = "\u{2500}")]
    pub separator: char,
}

#[tokio::main]
async fn main() -> Result<()> {
    tracing_subscriber::fmt::init();

    let args = Args::parse();

    if args.list {
        println!("List of supported languages:");
        for lang in supported_languages() {
            println!("    {}", lang);
        }
        exit(0);
    }

    trace!("get clipboard contents");
    if let Ok(t) = clipboard::get_contents() {
        match GoogleTranslateClient::new_with_params(args.from.as_str(), args.to.as_str()) {
            Ok(c) => {
                let p = Printer::new_with_params(args.separator.to_string(), &args.theme);
                let result = c.translate(t).await.expect("failed to translate text");
                p.print(result);
            }
            Err(e) => {
                error!("{}", e);
            }
        }
    } else {
        warn!("no clipboard contents ready for translation");
    }

    Ok(())
}
