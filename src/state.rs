use clap::Parser;

use crate::{language::Language, printer::Printer, theme::Theme};

pub trait State {}
impl State for Uninitialized {}
impl State for Initialized {}

#[derive(Parser)]
#[clap(version, author, about)]
pub struct Uninitialized {
    /// language code translated from
    #[arg(short, long, default_value = "auto")]
    pub from: String,

    /// language code translated to
    #[arg(short, long, default_value = "ja")]
    pub to: String,

    /// Lists available language codes and exit
    #[arg(short, long)]
    pub list: bool,

    /// color scheme to display result
    #[arg(long, default_value = "auto")]
    pub theme: Theme,

    /// separate character
    #[arg(long, default_value = "\u{2500}")]
    pub separator: char,
}

pub struct Initialized {
    pub from_lang: Language,
    pub to_lang: Language,
    pub text: String,
    pub printer: Printer,
}
