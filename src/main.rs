use std::process::exit;

use anyhow::Result;
use clap::Parser;
use log::{error, trace, warn};
use translate::{
    client::{supported_languages, GoogleTranslateClient},
    clipboard,
    print::{Printer, Theme},
    verbosity::Verbosity,
};

#[derive(Parser)]
#[clap(version, author)]
struct Args {
    /// language code translated from
    #[clap(short, long, default_value = "auto")]
    from: String,

    /// language code translated to
    #[clap(short, long, default_value = "ja")]
    to: String,

    /// Lists available language codes and exit
    #[clap(short, long)]
    list: bool,

    /// color scheme to display result
    #[clap(long, default_value = "dark")]
    theme: Theme,

    /// separate character
    #[clap(long, default_value = "\u{2500}")]
    separator: char,

    /// Specifies message verbosity (-v: warn, -vv: info, -vvv: debug, -vvvv: trace)
    #[clap(short, long, default_value = "0")]
    verbosity: Verbosity,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    if args.list {
        println!("List of supported languages:");
        for lang in supported_languages() {
            println!("    {}", lang);
        }
        exit(0);
    }

    stderrlog::new()
        .module(module_path!())
        .verbosity(args.verbosity)
        .timestamp(stderrlog::Timestamp::Millisecond)
        .init()
        .unwrap_or_default();

    trace!("get clipboard contents");
    if let Ok(t) = clipboard::get_contents() {
        match GoogleTranslateClient::new_with_params(args.from.as_str(), args.to.as_str()) {
            Ok(c) => {
                let p = Printer::new_with_param(args.separator.to_string(), &args.theme);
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
