#[macro_use]
extern crate clap;

use clap::{App, Arg};

use translate::{client::GoogleTranslateClient, clipboard, print::Printer};

fn main() {
    let app = App::new(crate_name!())
        .version(crate_version!())
        .author(crate_authors!())
        .about(crate_description!())
        .arg(Arg::from_usage("-f --from <lang> 'language translated from'").default_value("auto"))
        .arg(Arg::from_usage("-t --to <lang> 'language translated to'").default_value("ja"))
        .arg(Arg::from_usage("-l --list 'list available languages"));

    let matches = app.get_matches();
    if let Some(o) = matches.value_of("from") {
        println!("{}", o);
    }
    if let Some(o) = matches.value_of("to") {
        println!("{}", o);
    }

    //    App::new("translate")
    //        .version()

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
