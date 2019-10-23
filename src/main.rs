#[macro_use]
extern crate clap;

use clap::{App, Arg};
use log::{debug, error, trace, warn};

use translate::{
    client::{supported_languages, GoogleTranslateClient},
    clipboard,
    print::Printer,
};

fn main() {
    let args = App::new(crate_name!())
        .version(crate_version!())
        .about(crate_description!())
        .arg(
            Arg::from_usage("-f --from <lang> 'language code translated from'")
                .default_value("auto"),
        )
        .arg(Arg::from_usage("-t --to <lang> 'language code translated to'").default_value("ja"))
        .arg(Arg::from_usage(
            "-l --list 'Lists available language codes and exit",
        ))
        .arg(
            Arg::with_name("verbosity").short("v").multiple(true).help(
                "Specifies message verbosity (-v: warn, -vv: info, -vvv: debug, -vvvv: trace)",
            ),
        )
        .get_matches();

    if args.is_present("list") {
        println!("List of supported languages:");
        for lang in supported_languages() {
            println!("    {}", lang);
        }
        std::process::exit(0);
    }

    let verbose = args.occurrences_of("verbosity") as usize;

    stderrlog::new()
        .module(module_path!())
        .verbosity(verbose)
        .timestamp(stderrlog::Timestamp::Millisecond)
        .init()
        .unwrap();

    trace!("get clipboard contents");
    if let Ok(t) = clipboard::get_contents() {
        match GoogleTranslateClient::new_with_params(
            args.value_of("from").unwrap(),
            args.value_of("to").unwrap(),
        ) {
            Ok(c) => {
                let p = Printer::new();
                let result = c.translate(t).expect("failed to translate text");
                p.print(result);
            }
            Err(e) => {
                error!("{}", e);
            }
        }
    } else {
        warn!("no clipboard contents ready for translation");
    }
}
