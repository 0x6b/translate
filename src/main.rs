use translate::{client::GoogleTranslateClient, clipboard, print::Printer};

fn main() {
    //    let c = GoogleTranslateClient::new();
    let c = GoogleTranslateClient::new_with_params(String::from("auto"), String::from("mi"));
    match c {
        Ok(c) => {
            let p = Printer::new();
            if let Ok(content) = clipboard::get_contents() {
                let sentences = c.translate(content).expect("failed to translate text");

                for sentence in sentences {
                    if let (Some(o), Some(t)) = (sentence.original, sentence.translated) {
                        p.separator();
                        p.text(o, "bright black");
                        p.text(t, "bright white");
                    }
                }
                p.separator()
            }
        }
        Err(err) => {
            println!("Error: {}", err);
        }
    }
}
