extern crate clipboard;
extern crate colored;
extern crate textwrap;

use clipboard::{ClipboardContext, ClipboardProvider};
use colored::*;
use textwrap::fill;

mod lib;

use lib::translate;
use std::error::Error;

const TEXT_WIDTH: usize = 80;

fn main() {
    let mut clipboard: ClipboardContext =
        ClipboardProvider::new().expect("failed to access system clipboard");
    if let Ok(content) = clipboard.get_contents() {
        if content.trim().is_empty() {
            std::process::exit(0);
        }

        let sentences = translate(content).expect("failed to translate text");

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
    println!("{}", "\u{2500}".repeat(80).bright_black());
}
