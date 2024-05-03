use clap::Parser;

use crate::{language::Language, printer::Printer, theme::Theme};

pub trait State {}
impl State for Uninitialized {}
impl State for Initialized {}

#[derive(Parser)]
#[clap(version, author, about)]
pub struct Uninitialized {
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

pub struct Initialized {
    pub from_lang: Language,
    pub to_lang: Language,
    pub text: String,
    pub printer: Printer,
}
