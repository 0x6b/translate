//! Google Translate client

use std::{ops::Deref, process::exit, str::FromStr};

use anyhow::Result;
use clap::Parser;
use log::{debug, trace};
use reqwest::{
    header::{HeaderValue, USER_AGENT},
    Client,
};
use strum::{EnumProperty, IntoEnumIterator};

use crate::{
    clipboard,
    google_translate_response::GoogleTranslateResponse,
    google_translate_result::{GoogleTranslateResult, Sentence},
    language::Language,
    print::Printer,
    state::{Initialized, State, Uninitialized},
};

pub struct GoogleTranslateClient<S>
where
    S: State,
{
    state: S,
}

impl<S> Deref for GoogleTranslateClient<S>
where
    S: State,
{
    type Target = S;

    fn deref(&self) -> &Self::Target {
        &self.state
    }
}

impl GoogleTranslateClient<Uninitialized> {
    pub async fn try_new() -> Result<GoogleTranslateClient<Initialized>> {
        let Uninitialized { from, to, list, theme, separator } = Uninitialized::parse();
        trace!("from: {}", from);
        trace!("to: {}", to);
        trace!("list: {}", list);
        trace!("theme: {:?}", theme);
        trace!("separator: {}", separator);

        if list {
            println!("Supported languages:");
            for lang in supported_languages() {
                println!("  {lang}");
            }
            exit(0);
        }

        let from_lang = Language::from_str(&from)?;
        let to_lang = Language::from_str(&to)?;
        let text = clipboard::get_contents()?;
        let printer = Printer::new_with_params(separator.to_string(), &theme);

        Ok(GoogleTranslateClient {
            state: Initialized { from_lang, to_lang, text, printer },
        })
    }
}

impl GoogleTranslateClient<Initialized> {
    pub async fn execute(&self) -> Result<()> {
        self.printer.print(self.translate().await?);
        Ok(())
    }

    pub async fn translate(&self) -> Result<GoogleTranslateResult> {
        trace!("enter GoogleTranslateClient::translate");
        debug!("text to translate:\n----------\n{}\n----------", &self.text);

        let request = Client::new()
            .post("https://translate.google.com/translate_a/single")
            .header(
                USER_AGENT,
                HeaderValue::from_static(
                    "AndroidTranslate/5.3.0.RC02.130475354-53000263 5.1 phone TRANSLATE_OPM5_TEST_1",
                ),
            )
            .query(&[
                ("client", "at"),
                ("dt", "t"),
                ("dt", "ld"),
                ("dt", "qca"),
                ("dt", "rm"),
                ("dt", "bd"),
                ("dj", "1"),
                ("hl", "fr-FR"),
                ("ie", "UTF-8"),
                ("oe", "UTF-8"),
                ("inputm", "2"),
                ("otf", "2"),
                ("iid", "1dd3b944-fa62-4b55-b330-74909a99969e"),
            ])
            .form(&[("sl", self.from_lang.get_str("code").unwrap()), ("tl", self.to_lang.get_str("code").unwrap()), ("q", &self.text)]);
        debug!("request:\n----------\n{:?}\n----------", request);

        let response = request.send();

        match response.await {
            Ok(r) => match r.json::<GoogleTranslateResponse>().await {
                Ok(j) => {
                    debug!("response from Google:\n----------\n{:?}\n----------", j);

                    let sentences = j
                        .sentences
                        .iter()
                        .map(|s| Sentence {
                            original: s.original.clone(),
                            translated: s.translated.clone(),
                        })
                        .collect();
                    debug!("collected sentences:\n----------\n{:?}\n----------", sentences);

                    Ok(GoogleTranslateResult {
                        from_lang: Language::from_str(&j.src).unwrap(),
                        to_lang: Language::from_str(self.to_lang.get_str("code").unwrap()).unwrap(),
                        sentences,
                    })
                }
                Err(err) => Err(err.into()),
            },
            Err(err) => Err(err.into()),
        }
    }
}

pub fn supported_languages() -> Vec<String> {
    let mut langs: Vec<_> = Language::iter().map(|x| format!("{}", x)).collect();
    langs.sort();
    langs
}
