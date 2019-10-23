#[macro_use]
extern crate clap;

use clap::{App, Arg};

use translate::{
    client::{supported_languages, GoogleTranslateClient},
    clipboard,
    print::Printer,
};

fn main() {
    let args = App::new(crate_name!())
        .version(crate_version!())
        .author(crate_authors!())
        .about(crate_description!())
        .arg(
            Arg::from_usage("-f --from <lang> 'language code translated from'")
                .default_value("auto"),
        )
        .arg(Arg::from_usage("-t --to <lang> 'language code translated to'").default_value("ja"))
        .arg(Arg::from_usage(
            "-l --list 'Lists available language codes and exit",
        ))
        .get_matches();

    if args.is_present("list") {
        for lang in supported_languages() {
            println!("{}", lang);
        }
        std::process::exit(0);
    }

    // do nothing including error reporting when failed to get clipboard
    if let Ok(t) = clipboard::get_contents() {
        match GoogleTranslateClient::new_with_params(
            args.value_of("from").unwrap(),
            args.value_of("to").unwrap(),
        ) {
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
