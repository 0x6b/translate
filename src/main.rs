#[macro_use]
extern crate clap;

use clap::{App, AppSettings, Arg};
use log::{error, trace, warn};

use translate::{
    client::{supported_languages, GoogleTranslateClient},
    clipboard,
    print::Printer,
};

fn main() {
    let args = App::new(crate_name!())
        .setting(AppSettings::DeriveDisplayOrder)
        .version(crate_version!())
        .about(crate_description!())
        .arg(
            Arg::from_usage("-f --from <lang> 'language code translated from'")
                .default_value("auto"),
        )
        .arg(Arg::from_usage("-t --to <lang> 'language code translated to'").default_value("ja"))
        .arg(Arg::from_usage(
            "-l --list 'Lists available language codes and exit'",
        ))
        .arg(
            Arg::from_usage("--theme <dark|light> 'color scheme to display result'")
                .possible_values(&["dark", "light"])
                .required(false)
                .default_value("dark"),
        )
        .arg(
            Arg::from_usage("--width <num> 'output width'")
                .default_value("80")
                .required(false)
                .validator(is_valid_usize),
        )
        .arg(
            Arg::from_usage("--separator <char> 'separate character'")
                .default_value("\u{2500}")
                .required(false)
                .validator(has_single_char),
        )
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

    stderrlog::new()
        .module(module_path!())
        .verbosity(args.occurrences_of("verbosity") as usize)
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
                let p = Printer::new_with_param(
                    value_t!(args, "width", usize).unwrap(),
                    args.value_of("separator").unwrap().to_string(),
                    args.value_of("theme").unwrap(),
                );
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

fn has_single_char(v: String) -> Result<(), String> {
    if v.chars().count() > 1 {
        return Err(String::from("separator should be one character"));
    }
    Ok(())
}

fn is_valid_usize(v: String) -> Result<(), String> {
    let s = v.parse::<usize>();
    match s {
        Ok(_) => Ok(()),
        Err(_) => Err(String::from("width should be usize")),
    }
}
