use crate::language::Language;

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
