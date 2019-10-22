//! Google Translate client

extern crate reqwest;
extern crate serde_derive;

use reqwest::{
    header::{HeaderValue, USER_AGENT},
    Client, Error,
};
use serde_derive::Deserialize;

pub struct GoogleTranslateClient {
    from_lang: String,
    to_lang: String,
}

impl GoogleTranslateClient {
    pub fn new() -> Result<GoogleTranslateClient, &'static str> {
        Ok(GoogleTranslateClient {
            from_lang: "auto".to_string(),
            to_lang: "ja".to_string(),
        })
    }

    pub fn new_with_params(
        from_lang: String,
        to_lang: String,
    ) -> Result<GoogleTranslateClient, &'static str> {
        if is_supported(&from_lang) && is_supported(&to_lang) {
            Ok(GoogleTranslateClient { from_lang, to_lang })
        } else {
            Err("unsupported language")
        }
    }

    pub fn translate(&self, text: String) -> Result<Vec<GoogleTranslateSentence>, Error> {
        let client = Client::new();
        let response = client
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
            .form(&[("sl", &self.from_lang), ("tl", &self.to_lang), ("q", &text)])
            .send();
        match response {
            Ok(mut r) => match r.json::<GoogleTranslateResponse>() {
                Ok(j) => Ok(j.sentences),
                Err(err) => Err(err),
            },
            Err(err) => Err(err),
        }
    }
}

// https://cloud.google.com/translate/docs/languages
fn is_supported(lang: &str) -> bool {
    match lang {
        "auto" => true,
        "af" => true,    // Afrikaans
        "sq" => true,    // Albanian
        "am" => true,    // Amharic
        "ar" => true,    // Arabic
        "hy" => true,    // Armenian
        "az" => true,    // Azerbaijani
        "eu" => true,    // Basque
        "be" => true,    // Belarusian
        "bn" => true,    // Bengali
        "bs" => true,    // Bosnian
        "bg" => true,    // Bulgarian
        "ca" => true,    // Catalan
        "ceb" => true,   // Cebuano
        "zh-CN" => true, // Chinese (Simplified)
        "zh" => true,    // Chinese (Simplified)
        "zh-TW" => true, // Chinese (Traditional)
        "co" => true,    // Corsican
        "hr" => true,    // Croatian
        "cs" => true,    // Czech
        "da" => true,    // Danish
        "nl" => true,    // Dutch
        "en" => true,    // English
        "eo" => true,    // Esperanto
        "et" => true,    // Estonian
        "fi" => true,    // Finnish
        "fr" => true,    // French
        "fy" => true,    // Frisian
        "gl" => true,    // Galician
        "ka" => true,    // Georgian
        "de" => true,    // German
        "el" => true,    // Greek
        "gu" => true,    // Gujarati
        "ht" => true,    // Haitian Creole
        "ha" => true,    // Hausa
        "haw" => true,   // Hawaiian
        "he" => true,    // Hebrew
        "iw" => true,    // Hebrew
        "hi" => true,    // Hindi
        "hmn" => true,   // Hmong
        "hu" => true,    // Hungarian
        "is" => true,    // Icelandic
        "ig" => true,    // Igbo
        "id" => true,    // Indonesian
        "ga" => true,    // Irish
        "it" => true,    // Italian
        "ja" => true,    // Japanese
        "jw" => true,    // Javanese
        "kn" => true,    // Kannada
        "kk" => true,    // Kazakh
        "km" => true,    // Khmer
        "ko" => true,    // Korean
        "ku" => true,    // Kurdish
        "ky" => true,    // Kyrgyz
        "lo" => true,    // Lao
        "la" => true,    // Latin
        "lv" => true,    // Latvian
        "lt" => true,    // Lithuanian
        "lb" => true,    // Luxembourgish
        "mk" => true,    // Macedonian
        "mg" => true,    // Malagasy
        "ms" => true,    // Malay
        "ml" => true,    // Malayalam
        "mt" => true,    // Maltese
        "mi" => true,    // Maori
        "mr" => true,    // Marathi
        "mn" => true,    // Mongolian
        "my" => true,    // Myanmar (Burmese)
        "ne" => true,    // Nepali
        "no" => true,    // Norwegian
        "ny" => true,    // Nyanja (Chichewa)
        "ps" => true,    // Pashto
        "fa" => true,    // Persian
        "pl" => true,    // Polish
        "pt" => true,    // Portuguese (Portugal, Brazil)
        "pa" => true,    // Punjabi
        "ro" => true,    // Romanian
        "ru" => true,    // Russian
        "sm" => true,    // Samoan
        "gd" => true,    // Scots Gaelic
        "sr" => true,    // Serbian
        "st" => true,    // Sesotho
        "sn" => true,    // Shona
        "sd" => true,    // Sindhi
        "si" => true,    // Sinhala (Sinhalese)
        "sk" => true,    // Slovak
        "sl" => true,    // Slovenian
        "so" => true,    // Somali
        "es" => true,    // Spanish
        "su" => true,    // Sundanese
        "sw" => true,    // Swahili
        "sv" => true,    // Swedish
        "tl" => true,    // Tagalog (Filipino)
        "tg" => true,    // Tajik
        "ta" => true,    // Tamil
        "te" => true,    // Telugu
        "th" => true,    // Thai
        "tr" => true,    // Turkish
        "uk" => true,    // Ukrainian
        "ur" => true,    // Urdu
        "uz" => true,    // Uzbek
        "vi" => true,    // Vietnamese
        "cy" => true,    // Welsh
        "xh" => true,    // Xhosa
        "yi" => true,    // Yiddish
        "yo" => true,    // Yoruba
        "zu" => true,    // Zulu
        _ => false,
    }
}

#[derive(Default, Debug, Deserialize)]
pub struct GoogleTranslateSentence {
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
