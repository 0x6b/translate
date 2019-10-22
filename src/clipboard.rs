extern crate clipboard;

use clipboard::{ClipboardContext, ClipboardProvider};
use std::error::Error;

pub fn get_contents() -> Result<String, Box<dyn Error>> {
    let mut clipboard: ClipboardContext =
        ClipboardProvider::new().expect("failed to access system clipboard");
    match clipboard.get_contents() {
        Ok(content) => {
            let result = content.trim();
            if result.is_empty() {
                return Err(Box::from("empty clipboard"));
            }
            Ok(result.to_string())
        }
        Err(err) => Err(err),
    }
}
