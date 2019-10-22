extern crate clipboard;
extern crate textwrap;
extern crate colored;

use clipboard::{ClipboardProvider, ClipboardContext};
use textwrap::fill;
use colored::*;

mod request;

use request::translate;

const TEXT_WIDTH: usize = 80;

fn main() {
    let mut ctx: ClipboardContext = ClipboardProvider::new().expect("failed to access system clipboard");
    let text = ctx.get_contents().expect("failed to get clipboard contents");
    let sentences = translate(text).expect("failed to translate text");

    for sentence in sentences {
        if let (Some(orig), Some(trans)) = (sentence.orig, sentence.trans) {
            print_sep();
            println!("{}", fill(orig.trim(), TEXT_WIDTH).dimmed());
            println!("{}", fill(trans.trim(), TEXT_WIDTH).bold());
        }
    }
    print_sep()
}

fn print_sep() {
    println!("{}", "\u{2500}".repeat(80).bright_black());
}
