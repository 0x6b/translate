extern crate colored;
extern crate textwrap;

use colored::*;
use textwrap::fill;

use google_translate::{client, clipboard};

const TEXT_WIDTH: usize = 80;

fn main() {
    if let Ok(content) = clipboard::get_content() {
        if content.trim().is_empty() {
            std::process::exit(0);
        }

        let sentences = client::translate(content).expect("failed to translate text");

        for sentence in sentences {
            if let (Some(orig), Some(trans)) = (sentence.orig, sentence.trans) {
                print_sep();
                println!("{}", fill(orig.trim(), TEXT_WIDTH).dimmed());
                println!("{}", fill(trans.trim(), TEXT_WIDTH).bold());
            }
        }
        print_sep()
    }
}

fn print_sep() {
    println!("{}", "\u{2500}".repeat(TEXT_WIDTH).bright_black());
}
