//! Google Translate client

use core::fmt;
use log::{debug, error, info, trace, warn};
use reqwest::{
    header::{HeaderValue, USER_AGENT},
    Client, Error,
};
use serde_derive::Deserialize;
use std::str::FromStr;
use strum::EnumProperty;
use strum::IntoEnumIterator;

pub struct GoogleTranslateClient {
    pub from_lang: Language,
    pub to_lang: Language,
}

impl GoogleTranslateClient {
    pub fn new() -> Result<GoogleTranslateClient, &'static str> {
        Ok(GoogleTranslateClient {
            from_lang: Language::from_str("auto").unwrap(),
            to_lang: Language::from_str("ja").unwrap(),
        })
    }

    pub fn new_with_params(
        from_lang: &str,
        to_lang: &str,
    ) -> Result<GoogleTranslateClient, &'static str> {
        trace!("enter GoogleTranslateClient::new_with_params");
        debug!("from_lang: {}", from_lang);
        debug!("to_lang: {}", to_lang);
        if let (Ok(from), Ok(to)) = (Language::from_str(from_lang), Language::from_str(to_lang)) {
            Ok(GoogleTranslateClient {
                from_lang: from,
                to_lang: to,
            })
        } else {
            error!("from_lang: {}", from_lang);
            error!("to_lang: {}", to_lang);
            Err("found unsupported language. see '-l' option")
        }
    }

    pub fn translate(&self, text: String) -> Result<GoogleTranslateResult, Error> {
        trace!("enter GoogleTranslateClient::translate");
        debug!("text to translate:\n----------\n{}\n----------", text);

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
            .form(&[("sl", self.from_lang.get_str("code").unwrap()), ("tl", self.to_lang.get_str("code").unwrap()), ("q", &text)]);
        debug!("request:\n----------\n{:?}\n----------", request);

        let response = request.send();
        debug!(
            "reqwest raw response:\n----------\n{:?}\n----------",
            response
        );

        match response {
            Ok(mut r) => match r.json::<GoogleTranslateResponse>() {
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
                    debug!(
                        "collected sentences:\n----------\n{:?}\n----------",
                        sentences
                    );

                    Ok(GoogleTranslateResult {
                        from_lang: Language::from_str(&j.src).unwrap(),
                        to_lang: Language::from_str(self.to_lang.get_str("code").unwrap()).unwrap(),
                        sentences,
                    })
                }
                Err(err) => Err(err),
            },
            Err(err) => Err(err),
        }
    }
}

pub fn supported_languages() -> Vec<String> {
    let mut langs: Vec<_> = Language::iter().map(|x| format!("{}", x)).collect();
    langs.sort();
    langs
}

#[derive(Debug)]
pub struct GoogleTranslateResult {
    pub from_lang: Language,
    pub to_lang: Language,
    pub sentences: Vec<Sentence>,
}

#[derive(Debug)]
pub struct Sentence {
    pub original: Option<String>,
    pub translated: Option<String>,
}

#[derive(Default, Debug, Deserialize)]
struct GoogleTranslateSentence {
    #[serde(rename = "orig")]
    pub original: Option<String>,
    #[serde(rename = "trans")]
    pub translated: Option<String>,
    backend: Option<i64>,
    translation_engine_debug_info: Option<Vec<TranslationEngineDebugInfo>>,
    translit: Option<String>,
}

#[derive(Default, Debug, Deserialize)]
struct GoogleTranslateResponse {
    sentences: Vec<GoogleTranslateSentence>,
    src: String,
    confidence: f64,
    ld_result: LdResult,
}

#[derive(Default, Debug, Deserialize)]
struct TranslationEngineDebugInfo {
    model_tracking: ModelTracking,
}

#[derive(Default, Debug, Deserialize)]
struct ModelTracking {
    checkpoint_md5: String,
    launch_doc: String,
}

#[derive(Default, Debug, Deserialize)]
struct LdResult {
    srclangs: Vec<String>,
    srclangs_confidences: Vec<f64>,
    extended_srclangs: Vec<String>,
}

// https://cloud.google.com/translate/docs/languages
#[derive(Debug, EnumIter, EnumString, EnumProperty)]
pub enum Language {
    #[strum(serialize = "auto", props(code = "auto", lang = "Auto detection"))]
    Auto,
    #[strum(serialize = "af", props(code = "af", lang = "Afrikaans"))]
    Af,
    #[strum(serialize = "sq", props(code = "sq", lang = "Albanian"))]
    Sq,
    #[strum(serialize = "am", props(code = "am", lang = "Amharic"))]
    Am,
    #[strum(serialize = "ar", props(code = "ar", lang = "Arabic"))]
    Ar,
    #[strum(serialize = "hy", props(code = "hy", lang = "Armenian"))]
    Hy,
    #[strum(serialize = "az", props(code = "az", lang = "Azerbaijani"))]
    Az,
    #[strum(serialize = "eu", props(code = "eu", lang = "Basque"))]
    Eu,
    #[strum(serialize = "be", props(code = "be", lang = "Belarusian"))]
    Be,
    #[strum(serialize = "bn", props(code = "bn", lang = "Bengali"))]
    Bn,
    #[strum(serialize = "bs", props(code = "bs", lang = "Bosnian"))]
    Bs,
    #[strum(serialize = "bg", props(code = "bg", lang = "Bulgarian"))]
    Bg,
    #[strum(serialize = "ca", props(code = "ca", lang = "Catalan"))]
    Ca,
    #[strum(serialize = "ceb", props(code = "ceb", lang = "Cebuano"))]
    Ceb,
    #[strum(
        serialize = "zhcn",
        props(code = "zhcn", lang = "Chinese (Simplified)")
    )]
    ZhCn,
    #[strum(serialize = "zh", props(code = "zh", lang = "Chinese (Simplified)"))]
    Zh,
    #[strum(
        serialize = "zhtw",
        props(code = "zhtw", lang = "Chinese (Traditional)")
    )]
    ZhTw,
    #[strum(serialize = "co", props(code = "co", lang = "Corsican"))]
    Co,
    #[strum(serialize = "hr", props(code = "hr", lang = "Croatian"))]
    Hr,
    #[strum(serialize = "cs", props(code = "cs", lang = "Czech"))]
    Cs,
    #[strum(serialize = "da", props(code = "da", lang = "Danish"))]
    Da,
    #[strum(serialize = "nl", props(code = "nl", lang = "Dutch"))]
    Nl,
    #[strum(serialize = "en", props(code = "en", lang = "English"))]
    En,
    #[strum(serialize = "eo", props(code = "eo", lang = "Esperanto"))]
    Eo,
    #[strum(serialize = "et", props(code = "et", lang = "Estonian"))]
    Et,
    #[strum(serialize = "fi", props(code = "fi", lang = "Finnish"))]
    Fi,
    #[strum(serialize = "fr", props(code = "fr", lang = "French"))]
    Fr,
    #[strum(serialize = "fy", props(code = "fy", lang = "Frisian"))]
    Fy,
    #[strum(serialize = "gl", props(code = "gl", lang = "Galician"))]
    Gl,
    #[strum(serialize = "ka", props(code = "ka", lang = "Georgian"))]
    Ka,
    #[strum(serialize = "de", props(code = "de", lang = "German"))]
    De,
    #[strum(serialize = "el", props(code = "el", lang = "Greek"))]
    El,
    #[strum(serialize = "gu", props(code = "gu", lang = "Gujarati"))]
    Gu,
    #[strum(serialize = "ht", props(code = "ht", lang = "Haitian Creole"))]
    Ht,
    #[strum(serialize = "ha", props(code = "ha", lang = "Hausa"))]
    Ha,
    #[strum(serialize = "haw", props(code = "haw", lang = "Hawaiian"))]
    Haw,
    #[strum(serialize = "he", props(code = "he", lang = "Hebrew"))]
    He,
    #[strum(serialize = "iw", props(code = "iw", lang = "Hebrew"))]
    Iw,
    #[strum(serialize = "hi", props(code = "hi", lang = "Hindi"))]
    Hi,
    #[strum(serialize = "hmn", props(code = "hmn", lang = "Hmong"))]
    Hmn,
    #[strum(serialize = "hu", props(code = "hu", lang = "Hungarian"))]
    Hu,
    #[strum(serialize = "is", props(code = "is", lang = "Icelandic"))]
    Is,
    #[strum(serialize = "ig", props(code = "ig", lang = "Igbo"))]
    Ig,
    #[strum(serialize = "id", props(code = "id", lang = "Indonesian"))]
    Id,
    #[strum(serialize = "ga", props(code = "ga", lang = "Irish"))]
    Ga,
    #[strum(serialize = "it", props(code = "it", lang = "Italian"))]
    It,
    #[strum(serialize = "ja", props(code = "ja", lang = "Japanese"))]
    Ja,
    #[strum(serialize = "jw", props(code = "jw", lang = "Javanese"))]
    Jw,
    #[strum(serialize = "kn", props(code = "kn", lang = "Kannada"))]
    Kn,
    #[strum(serialize = "kk", props(code = "kk", lang = "Kazakh"))]
    Kk,
    #[strum(serialize = "km", props(code = "km", lang = "Khmer"))]
    Km,
    #[strum(serialize = "ko", props(code = "ko", lang = "Korean"))]
    Ko,
    #[strum(serialize = "ku", props(code = "ku", lang = "Kurdish"))]
    Ku,
    #[strum(serialize = "ky", props(code = "ky", lang = "Kyrgyz"))]
    Ky,
    #[strum(serialize = "lo", props(code = "lo", lang = "Lao"))]
    Lo,
    #[strum(serialize = "la", props(code = "la", lang = "Latin"))]
    La,
    #[strum(serialize = "lv", props(code = "lv", lang = "Latvian"))]
    Lv,
    #[strum(serialize = "lt", props(code = "lt", lang = "Lithuanian"))]
    Lt,
    #[strum(serialize = "lb", props(code = "lb", lang = "Luxembourgish"))]
    Lb,
    #[strum(serialize = "mk", props(code = "mk", lang = "Macedonian"))]
    Mk,
    #[strum(serialize = "mg", props(code = "mg", lang = "Malagasy"))]
    Mg,
    #[strum(serialize = "ms", props(code = "ms", lang = "Malay"))]
    Ms,
    #[strum(serialize = "ml", props(code = "ml", lang = "Malayalam"))]
    Ml,
    #[strum(serialize = "mt", props(code = "mt", lang = "Maltese"))]
    Mt,
    #[strum(serialize = "mi", props(code = "mi", lang = "Maori"))]
    Mi,
    #[strum(serialize = "mr", props(code = "mr", lang = "Marathi"))]
    Mr,
    #[strum(serialize = "mn", props(code = "mn", lang = "Mongolian"))]
    Mn,
    #[strum(serialize = "my", props(code = "my", lang = "Myanmar (Burmese)"))]
    My,
    #[strum(serialize = "ne", props(code = "ne", lang = "Nepali"))]
    Ne,
    #[strum(serialize = "no", props(code = "no", lang = "Norwegian"))]
    No,
    #[strum(serialize = "ny", props(code = "ny", lang = "Nyanja (Chichewa)"))]
    Ny,
    #[strum(serialize = "ps", props(code = "ps", lang = "Pashto"))]
    Ps,
    #[strum(serialize = "fa", props(code = "fa", lang = "Persian"))]
    Fa,
    #[strum(serialize = "pl", props(code = "pl", lang = "Polish"))]
    Pl,
    #[strum(
        serialize = "pt",
        props(code = "pt", lang = "Portuguese (Portugal, Brazil)")
    )]
    Pt,
    #[strum(serialize = "pa", props(code = "pa", lang = "Punjabi"))]
    Pa,
    #[strum(serialize = "ro", props(code = "ro", lang = "Romanian"))]
    Ro,
    #[strum(serialize = "ru", props(code = "ru", lang = "Russian"))]
    Ru,
    #[strum(serialize = "sm", props(code = "sm", lang = "Samoan"))]
    Sm,
    #[strum(serialize = "gd", props(code = "gd", lang = "Scots Gaelic"))]
    Gd,
    #[strum(serialize = "sr", props(code = "sr", lang = "Serbian"))]
    Sr,
    #[strum(serialize = "st", props(code = "st", lang = "Sesotho"))]
    St,
    #[strum(serialize = "sn", props(code = "sn", lang = "Shona"))]
    Sn,
    #[strum(serialize = "sd", props(code = "sd", lang = "Sindhi"))]
    Sd,
    #[strum(serialize = "si", props(code = "si", lang = "Sinhala (Sinhalese)"))]
    Si,
    #[strum(serialize = "sk", props(code = "sk", lang = "Slovak"))]
    Sk,
    #[strum(serialize = "sl", props(code = "sl", lang = "Slovenian"))]
    Sl,
    #[strum(serialize = "so", props(code = "so", lang = "Somali"))]
    So,
    #[strum(serialize = "es", props(code = "es", lang = "Spanish"))]
    Es,
    #[strum(serialize = "su", props(code = "su", lang = "Sundanese"))]
    Su,
    #[strum(serialize = "sw", props(code = "sw", lang = "Swahili"))]
    Sw,
    #[strum(serialize = "sv", props(code = "sv", lang = "Swedish"))]
    Sv,
    #[strum(serialize = "tl", props(code = "tl", lang = "Tagalog (Filipino)"))]
    Tl,
    #[strum(serialize = "tg", props(code = "tg", lang = "Tajik"))]
    Tg,
    #[strum(serialize = "ta", props(code = "ta", lang = "Tamil"))]
    Ta,
    #[strum(serialize = "te", props(code = "te", lang = "Telugu"))]
    Te,
    #[strum(serialize = "th", props(code = "th", lang = "Thai"))]
    Th,
    #[strum(serialize = "tr", props(code = "tr", lang = "Turkish"))]
    Tr,
    #[strum(serialize = "uk", props(code = "uk", lang = "Ukrainian"))]
    Uk,
    #[strum(serialize = "ur", props(code = "ur", lang = "Urdu"))]
    Ur,
    #[strum(serialize = "uz", props(code = "uz", lang = "Uzbek"))]
    Uz,
    #[strum(serialize = "vi", props(code = "vi", lang = "Vietnamese"))]
    Vi,
    #[strum(serialize = "cy", props(code = "cy", lang = "Welsh"))]
    Cy,
    #[strum(serialize = "xh", props(code = "xh", lang = "Xhosa"))]
    Xh,
    #[strum(serialize = "yi", props(code = "yi", lang = "Yiddish"))]
    Yi,
    #[strum(serialize = "yo", props(code = "yo", lang = "Yoruba"))]
    Yo,
    #[strum(serialize = "zu", props(code = "zu", lang = "Zulu"))]
    Zu,
}

impl fmt::Display for Language {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> Result<(), fmt::Error> {
        write!(
            f,
            "{} - {}",
            self.get_str("code").unwrap(),
            self.get_str("lang").unwrap()
        )
    }
}
