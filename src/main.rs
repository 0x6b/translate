use google_translate::{client, clipboard, print::Printer};

fn main() {
    let p = Printer::new();
    if let Ok(content) = clipboard::get_content() {
        if content.trim().is_empty() {
            std::process::exit(0);
        }

        let sentences = client::translate(content).expect("failed to translate text");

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
