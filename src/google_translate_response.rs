use serde::Deserialize;

#[derive(Default, Debug, Deserialize)]
pub struct GoogleTranslateResponse {
    pub sentences: Vec<GoogleTranslateSentence>,
    pub src: String,
}

#[derive(Default, Debug, Deserialize)]
pub struct GoogleTranslateSentence {
    #[serde(rename = "orig")]
    pub original: Option<String>,
    #[serde(rename = "trans")]
    pub translated: Option<String>,
}
