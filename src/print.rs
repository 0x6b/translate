extern crate colored;
extern crate textwrap;

use crate::client::GoogleTranslateSentence;
use colored::*;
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
        Printer {
            text_width,
            sep_char,
        }
    }

    pub fn print(&self, sentence: GoogleTranslateSentence) {
        if let (Some(o), Some(t)) = (sentence.original, sentence.translated) {
            self.separator();
            self.text(o, "bright black");
            self.text(t, "bright white");
        }
    }

    pub fn separator(&self) {
        self.text(self.sep_char.repeat(self.text_width), "bright black");
    }

    pub fn text(&self, text: String, color: &str) {
        println!("{}", fill(text.trim(), self.text_width).color(color));
    }
}
