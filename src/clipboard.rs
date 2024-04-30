// use rust_clipboard::{ClipboardContext, ClipboardProvider};
use std::error::Error;

use arboard::Clipboard;

pub fn get_contents() -> Result<String, Box<dyn Error>> {
    let mut clipboard = Clipboard::new().expect("failed to access system clipboard");

    // let mut clipboard: ClipboardContext =
    //     ClipboardProvider::new().expect("failed to access system clipboard");
    match clipboard.get_text() {
        Ok(content) => {
            let result = content.trim().to_string();
            if result.is_empty() {
                return Err(Box::from("empty clipboard"));
            }
            Ok(result)
        }
        Err(err) => Err(err.into()),
    }
}
