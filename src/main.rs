use translate::{client::GoogleTranslateClient, clipboard, print::Printer};

fn main() {
    // do nothing including error reporting when failed to get clipboard
    if let Ok(t) = clipboard::get_contents() {
        match GoogleTranslateClient::new() {
            Ok(c) => {
                let p = Printer::new();
                for s in c.translate(t).expect("failed to translate text") {
                    p.print(s);
                }
                p.separator()
            }
            Err(e) => {
                println!("Error: {}", e);
            }
        }
    }
}
