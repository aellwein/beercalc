use serde::{Deserialize, Serialize};
use unic_langid::{LanguageIdentifier, langid};

#[derive(Clone, Copy, PartialEq, Serialize, Deserialize, Debug)]
pub enum Language {
    English,
    German,
    Russian,
    Italian,
    French,
    Spanish,
    Romanian,
    Croatian,
    Serbian,
    Greek,
    Japanese,
    Chinese,
    Kazakh,
    Ukrainian,
    Finnish,
    Norwegian,
    Swedish,
    Danish,
}

pub const ALL_LANGUAGES: [Language; 18] = [
    Language::English,
    Language::German,
    Language::Russian,
    Language::Italian,
    Language::French,
    Language::Spanish,
    Language::Romanian,
    Language::Croatian,
    Language::Serbian,
    Language::Greek,
    Language::Japanese,
    Language::Chinese,
    Language::Kazakh,
    Language::Ukrainian,
    Language::Finnish,
    Language::Norwegian,
    Language::Swedish,
    Language::Danish,
];

#[derive(Clone, PartialEq)]
pub struct LanguageIndicator(pub String);

#[derive(Clone, PartialEq)]
pub struct LanguageShort(pub String);

/// Short codes follow ISO 3166-1 alpha-2 (country codes).
impl From<&Language> for LanguageShort {
    fn from(lang: &Language) -> Self {
        match *lang {
            Language::English => LanguageShort("GB".into()),
            Language::German => LanguageShort("DE".into()),
            Language::Russian => LanguageShort("RU".into()),
            Language::Italian => LanguageShort("IT".into()),
            Language::French => LanguageShort("FR".into()),
            Language::Spanish => LanguageShort("ES".into()),
            Language::Romanian => LanguageShort("RO".into()),
            Language::Croatian => LanguageShort("HR".into()),
            Language::Serbian => LanguageShort("RS".into()),
            Language::Greek => LanguageShort("GR".into()),
            Language::Japanese => LanguageShort("JP".into()),
            Language::Chinese => LanguageShort("CN".into()),
            Language::Kazakh => LanguageShort("KZ".into()),
            Language::Ukrainian => LanguageShort("UA".into()),
            Language::Finnish => LanguageShort("FI".into()),
            Language::Norwegian => LanguageShort("NO".into()),
            Language::Swedish => LanguageShort("SE".into()),
            Language::Danish => LanguageShort("DK".into()),
        }
    }
}

impl From<&str> for Language {
    fn from(short: &str) -> Self {
        match short.to_lowercase().as_str() {
            "gb" => Language::English,
            "de" => Language::German,
            "ru" => Language::Russian,
            "it" => Language::Italian,
            "fr" => Language::French,
            "es" => Language::Spanish,
            "ro" => Language::Romanian,
            "hr" => Language::Croatian,
            "rs" => Language::Serbian,
            "gr" => Language::Greek,
            "jp" => Language::Japanese,
            "cn" => Language::Chinese,
            "kz" => Language::Kazakh,
            "ua" => Language::Ukrainian,
            "fi" => Language::Finnish,
            "no" => Language::Norwegian,
            "se" => Language::Swedish,
            "dk" => Language::Danish,
            _ => Language::English,
        }
    }
}

impl From<&Language> for LanguageIndicator {
    fn from(lang: &Language) -> Self {
        match *lang {
            Language::English => LanguageIndicator("🇬🇧".into()),
            Language::German => LanguageIndicator("🇩🇪".into()),
            Language::Russian => LanguageIndicator("🇷🇺".into()),
            Language::Italian => LanguageIndicator("🇮🇹".into()),
            Language::French => LanguageIndicator("🇫🇷".into()),
            Language::Spanish => LanguageIndicator("🇪🇸".into()),
            Language::Romanian => LanguageIndicator("🇷🇴".into()),
            Language::Croatian => LanguageIndicator("🇭🇷".into()),
            Language::Serbian => LanguageIndicator("🇷🇸".into()),
            Language::Greek => LanguageIndicator("🇬🇷".into()),
            Language::Japanese => LanguageIndicator("🇯🇵".into()),
            Language::Chinese => LanguageIndicator("🇨🇳".into()),
            Language::Kazakh => LanguageIndicator("🇰🇿".into()),
            Language::Ukrainian => LanguageIndicator("🇺🇦".into()),
            Language::Finnish => LanguageIndicator("🇫🇮".into()),
            Language::Norwegian => LanguageIndicator("🇳🇴".into()),
            Language::Swedish => LanguageIndicator("🇸🇪".into()),
            Language::Danish => LanguageIndicator("🇩🇰".into()),
        }
    }
}

impl From<Language> for LanguageIdentifier {
    fn from(lang: Language) -> Self {
        match lang {
            Language::English => langid!("en"),
            Language::German => langid!("de"),
            Language::Russian => langid!("ru"),
            Language::Italian => langid!("it"),
            Language::French => langid!("fr"),
            Language::Spanish => langid!("es"),
            Language::Romanian => langid!("ro"),
            Language::Croatian => langid!("hr"),
            Language::Serbian => langid!("sr"),
            Language::Greek => langid!("el"),
            Language::Japanese => langid!("ja"),
            Language::Chinese => langid!("zh"),
            Language::Kazakh => langid!("kk"),
            Language::Ukrainian => langid!("uk"),
            Language::Finnish => langid!("fi"),
            Language::Norwegian => langid!("nb"),
            Language::Swedish => langid!("sv"),
            Language::Danish => langid!("da"),
        }
    }
}

/// Parses browser language tags (ISO 639-1), as reported by `navigator.languages`.
impl TryInto<Language> for String {
    type Error = Box<dyn std::error::Error>;

    fn try_into(self) -> std::result::Result<Language, Self::Error> {
        match self.to_lowercase().as_str() {
            "en" => Ok(Language::English),
            "de" => Ok(Language::German),
            "ru" => Ok(Language::Russian),
            "it" => Ok(Language::Italian),
            "fr" => Ok(Language::French),
            "es" => Ok(Language::Spanish),
            "ro" => Ok(Language::Romanian),
            "hr" => Ok(Language::Croatian),
            "sr" => Ok(Language::Serbian),
            "el" => Ok(Language::Greek),
            "ja" => Ok(Language::Japanese),
            "zh" => Ok(Language::Chinese),
            "kk" => Ok(Language::Kazakh),
            "uk" => Ok(Language::Ukrainian),
            "fi" => Ok(Language::Finnish),
            "no" | "nb" => Ok(Language::Norwegian),
            "sv" => Ok(Language::Swedish),
            "da" => Ok(Language::Danish),
            _ => Err("Unknown language".into()),
        }
    }
}

/// The languages of the drop-down, sorted alphabetically by the code that the drop-down shows
/// (`CN`, `DE`, `DK`, ...), with the selected language marked. The order does not depend on the
/// order of [`ALL_LANGUAGES`], so a new language can be added anywhere.
pub fn get_lang_list(selected_lang: Language) -> Vec<(LanguageIndicator, LanguageShort, bool)> {
    let mut list: Vec<_> = ALL_LANGUAGES
        .iter()
        .map(|lang| {
            let indicator: LanguageIndicator = lang.into();
            let short: LanguageShort = lang.into();
            (indicator, short, *lang == selected_lang)
        })
        .collect();
    list.sort_by(|(_, a, _), (_, b, _)| a.0.cmp(&b.0));
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn short_codes_map_to_languages() {
        assert_eq!(Language::from("gb"), Language::English);
        assert_eq!(Language::from("DE"), Language::German);
        assert_eq!(Language::from("ru"), Language::Russian);
        assert_eq!(Language::from("cn"), Language::Chinese);
        assert_eq!(Language::from("kz"), Language::Kazakh);
        assert_eq!(Language::from("UA"), Language::Ukrainian);
        assert_eq!(Language::from("fi"), Language::Finnish);
        assert_eq!(Language::from("no"), Language::Norwegian);
        assert_eq!(Language::from("SE"), Language::Swedish);
        assert_eq!(Language::from("dk"), Language::Danish);
    }

    #[test]
    fn unknown_code_falls_back_to_english() {
        assert_eq!(Language::from("xx"), Language::English);
        assert_eq!(Language::from(""), Language::English);
    }

    #[test]
    fn browser_tags_map_to_languages() {
        let parse = |s: &str| -> Language { s.to_string().try_into().unwrap() };
        assert_eq!(parse("de"), Language::German);
        assert_eq!(parse("el"), Language::Greek);
        assert_eq!(parse("kk"), Language::Kazakh);
        assert_eq!(parse("uk"), Language::Ukrainian);
        assert_eq!(parse("nb"), Language::Norwegian);
        assert_eq!(parse("sv"), Language::Swedish);
        let rejected: std::result::Result<Language, _> = "xx".to_string().try_into();
        assert!(rejected.is_err());
    }

    #[test]
    fn short_name_is_upper_case() {
        let short: LanguageShort = (&Language::German).into();
        assert_eq!(short.0, "DE");
    }

    #[test]
    fn short_codes_are_unique() {
        let mut codes: Vec<String> = ALL_LANGUAGES
            .iter()
            .map(|l| LanguageShort::from(l).0)
            .collect();
        codes.sort();
        codes.dedup();
        assert_eq!(codes.len(), ALL_LANGUAGES.len());
    }

    #[test]
    fn language_list_is_sorted_by_the_code_that_is_shown() {
        let shorts: Vec<String> = get_lang_list(Language::English)
            .into_iter()
            .map(|(_, short, _)| short.0)
            .collect();
        assert_eq!(
            shorts,
            vec![
                "CN", "DE", "DK", "ES", "FI", "FR", "GB", "GR", "HR", "IT", "JP", "KZ", "NO", "RO",
                "RS", "RU", "SE", "UA"
            ]
        );
    }

    #[test]
    fn language_list_order_does_not_depend_on_the_selection() {
        let order = |selected| -> Vec<String> {
            get_lang_list(selected)
                .into_iter()
                .map(|(_, short, _)| short.0)
                .collect()
        };
        let mut sorted = order(Language::English);
        sorted.sort();
        for lang in ALL_LANGUAGES {
            assert_eq!(order(lang), sorted, "selected {lang:?}");
        }
    }

    #[test]
    fn language_list_marks_only_the_selected_one() {
        let list = get_lang_list(Language::Russian);
        assert_eq!(list.len(), ALL_LANGUAGES.len());
        let selected: Vec<_> = list.iter().filter(|(_, _, s)| *s).collect();
        assert_eq!(selected.len(), 1);
        assert_eq!(selected[0].1.0, "RU");
    }
}

#[cfg(test)]
mod mapping_tests {
    use super::*;

    #[test]
    fn every_language_round_trips_through_its_short_code() {
        for lang in ALL_LANGUAGES {
            let short = LanguageShort::from(&lang);
            assert_eq!(Language::from(short.0.as_str()), lang);
        }
    }

    #[test]
    fn every_language_has_an_indicator_and_a_locale() {
        for lang in ALL_LANGUAGES {
            let indicator: LanguageIndicator = (&lang).into();
            assert!(!indicator.0.is_empty());
            let _locale: LanguageIdentifier = lang.into();
        }
    }

    #[test]
    fn browser_tags_map_for_every_language() {
        let table = [
            ("en", Language::English),
            ("de", Language::German),
            ("ru", Language::Russian),
            ("it", Language::Italian),
            ("fr", Language::French),
            ("es", Language::Spanish),
            ("ro", Language::Romanian),
            ("hr", Language::Croatian),
            ("sr", Language::Serbian),
            ("el", Language::Greek),
            ("ja", Language::Japanese),
            ("zh", Language::Chinese),
            ("kk", Language::Kazakh),
            ("uk", Language::Ukrainian),
            ("fi", Language::Finnish),
            ("no", Language::Norwegian),
            ("nb", Language::Norwegian),
            ("sv", Language::Swedish),
            ("da", Language::Danish),
        ];
        for (tag, lang) in table {
            let parsed: Language = tag.to_string().try_into().unwrap();
            assert_eq!(parsed, lang, "tag {tag}");
        }
    }
}
