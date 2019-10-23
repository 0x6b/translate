use translate::{client::GoogleTranslateClient, clipboard, print::Printer};

fn main() {
    if let Ok(content) = clipboard::get_contents() {
        let c = GoogleTranslateClient::new();
        match c {
            Ok(c) => {
                let p = Printer::new();

                for sentence in c.translate(content).expect("failed to translate text") {
                    p.print(sentence);
                }
                p.separator()
            }
            Err(err) => {
                println!("Error: {}", err);
            }
        }
    }
}
