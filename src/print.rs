use crate::client::{GoogleTranslateResult, Language, Sentence};
use colored::*;
use log::{debug, error, trace, warn};
use strum::EnumProperty;
use textwrap::fill;

pub struct Printer {
    text_width: usize,
    sep_char: String,
}

impl Printer {
    pub fn new() -> Printer {
        Printer {
            text_width: 80,
            sep_char: "\u{2500}".to_owned(),
        }
    }

    pub fn new_with_param(text_width: usize, sep_char: String) -> Printer {
        trace!("enter Printer::new_with_params");
        debug!("text_width: {}", text_width);
        debug!("sep_char: {}", sep_char);
        Printer {
            text_width,
            sep_char,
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
            .color("bright black"),
            width = self.text_width
        );
    }

    fn print_sentence(&self, sentence: Sentence) {
        if let (Some(o), Some(t)) = (sentence.original, sentence.translated) {
            self.print_separator();
            self.print_text(o, "bright black");
            self.print_text(t, "bright white");
        }
    }

    fn print_separator(&self) {
        self.print_text(self.sep_char.repeat(self.text_width), "bright black");
    }

    fn print_text(&self, text: String, color: &str) {
        println!("{}", fill(text.trim(), self.text_width).color(color));
    }
}
