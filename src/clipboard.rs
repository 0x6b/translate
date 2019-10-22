extern crate clipboard;

use clipboard::{ClipboardContext, ClipboardProvider};
use std::error::Error;

pub fn get_content() -> Result<String, Box<dyn Error>> {
    let mut clipboard: ClipboardContext =
        ClipboardProvider::new().expect("failed to access system clipboard");
    clipboard.get_contents()
}
