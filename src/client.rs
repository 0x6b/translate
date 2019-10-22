use reqwest::{
    header::{HeaderValue, USER_AGENT},
    Client, Error,
};
use serde_derive::Deserialize;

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

pub fn translate(text: String) -> Result<Vec<GoogleTranslateSentence>, Error> {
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
        .form(&[("sl", "auto"), ("tl", "ja"), ("q", &text)])
        .send();
    match response {
        Ok(mut r) => match r.json::<GoogleTranslateResponse>() {
            Ok(j) => Ok(j.sentences),
            Err(err) => Err(err),
        },
        Err(err) => Err(err),
    }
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
