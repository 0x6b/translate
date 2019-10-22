extern crate clipboard;
extern crate textwrap;

use clipboard::{ClipboardProvider, ClipboardContext};
use textwrap::{fill, indent};

mod request;

use request::translate;

const TEXT_WIDTH: usize = 80;

fn main() {
    let mut ctx: ClipboardContext = ClipboardProvider::new().expect("failed to access system clipboard");
    let text = ctx.get_contents().expect("failed to get clipboard contents");
    let sentences = translate(text).expect("failed to translate text");

    for sentence in sentences {
        if let Some(orig) = sentence.orig {
            if let Some(trans) = sentence.trans {
                print_sep();
                println!("{}", fill(orig.trim(), TEXT_WIDTH));
                println!("{}", indent(fill(trans.trim(), TEXT_WIDTH).as_str(), "  "));
            }
        }
    }
    print_sep()
}

fn print_sep() {
    println!("{}", "-".repeat(TEXT_WIDTH));
}
