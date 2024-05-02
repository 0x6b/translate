use anyhow::{bail, Result};
use arboard::Clipboard;

pub fn get_contents() -> Result<String> {
    let mut clipboard = Clipboard::new().expect("failed to access system clipboard");

    match clipboard.get_text() {
        Ok(content) => {
            let result = content.trim().to_string();
            if result.is_empty() {
                bail!("empty clipboard");
            }
            Ok(result)
        }
        Err(err) => Err(err.into()),
    }
}
