use crate::client::{GoogleTranslateResult, Language, Sentence};
use colored::*;
use log::{debug, trace};
use std::str::FromStr;
use strum::EnumProperty;
use textwrap::fill;

pub struct Printer {
    text_width: usize,
    sep_char: String,
    theme: Theme,
}

impl Printer {
    pub fn new() -> Printer {
        Printer {
            text_width: 80,
            sep_char: "\u{2500}".to_owned(),
            theme: Theme::Dark,
        }
    }

    pub fn new_with_param(sep_char: String, theme: &str) -> Printer {
        trace!("enter Printer::new_with_params");

        let size = termsize::get();
        let text_width: usize = match size {
            None => 80,
            Some(s) => s.cols as usize - 1,
        };

        debug!("text_width: {}", text_width);
        debug!("sep_char: {}", sep_char);
        Printer {
            text_width,
            sep_char,
            theme: Theme::from_str(theme).unwrap(),
        }
    }

    pub fn print(&self, result: GoogleTranslateResult) {
        for s in result.sentences {
            self.print_sentence(s);
        }
        self.print_separator();
        self.print_languages(&result.from_lang, &result.to_lang);
    }

    fn print_languages(&self, from: &Language, to: &Language) {
        println!(
            "{:>width$}",
            format!(
                "{} → {}",
                from.get_str("lang").unwrap(),
                to.get_str("lang").unwrap()
            )
            .color(self.theme.get_str("default").unwrap()),
            width = self.text_width
        );
    }

    fn print_sentence(&self, sentence: Sentence) {
        if let (Some(o), Some(t)) = (sentence.original, sentence.translated) {
            self.print_separator();
            self.print_text(o, self.theme.get_str("default").unwrap());
            self.print_text(t, self.theme.get_str("highlight").unwrap());
        }
    }

    fn print_separator(&self) {
        self.print_text(
            self.sep_char.repeat(self.text_width),
            self.theme.get_str("default").unwrap(),
        );
    }

    fn print_text(&self, text: String, color: &str) {
        println!("{}", fill(text.trim(), self.text_width).color(color));
    }
}

#[derive(Debug, EnumIter, EnumString, EnumProperty)]
pub enum Theme {
    #[strum(
        serialize = "dark",
        props(highlight = "bright white", default = "bright black")
    )]
    Dark,
    #[strum(
        serialize = "light",
        props(highlight = "black", default = "bright black")
    )]
    Light,
}
