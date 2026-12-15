//! Supported language catalog with full Indonesian (`id`) and global language support.

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LanguageSpec {
    pub code: String,
    pub bcp47: String,
    pub name: String,
    pub native_name: String,
}

#[derive(Debug, Clone, Copy)]
struct StaticLanguage {
    code: &'static str,
    bcp47: &'static str,
    name: &'static str,
    native_name: &'static str,
}

const CATALOG: &[StaticLanguage] = &[
    StaticLanguage {
        code: "id",
        bcp47: "id-ID",
        name: "Indonesian",
        native_name: "Bahasa Indonesia",
    },
    StaticLanguage {
        code: "en",
        bcp47: "en-US",
        name: "English",
        native_name: "English",
    },
    StaticLanguage {
        code: "ja",
        bcp47: "ja-JP",
        name: "Japanese",
        native_name: "日本語",
    },
    StaticLanguage {
        code: "ko",
        bcp47: "ko-KR",
        name: "Korean",
        native_name: "한국어",
    },
    StaticLanguage {
        code: "zh",
        bcp47: "zh-Hans",
        name: "Chinese (Simplified)",
        native_name: "简体中文",
    },
    StaticLanguage {
        code: "yue",
        bcp47: "yue-Hant-HK",
        name: "Cantonese",
        native_name: "粵語",
    },
    StaticLanguage {
        code: "es",
        bcp47: "es-ES",
        name: "Spanish",
        native_name: "Español",
    },
    StaticLanguage {
        code: "fr",
        bcp47: "fr-FR",
        name: "French",
        native_name: "Français",
    },
    StaticLanguage {
        code: "de",
        bcp47: "de-DE",
        name: "German",
        native_name: "Deutsch",
    },
    StaticLanguage {
        code: "ar",
        bcp47: "ar-SA",
        name: "Arabic",
        native_name: "العربية",
    },
    StaticLanguage {
        code: "pt",
        bcp47: "pt-BR",
        name: "Portuguese",
        native_name: "Português",
    },
    StaticLanguage {
        code: "ru",
        bcp47: "ru-RU",
        name: "Russian",
        native_name: "Русский",
    },
    StaticLanguage {
        code: "vi",
        bcp47: "vi-VN",
        name: "Vietnamese",
        native_name: "Tiếng Việt",
    },
    StaticLanguage {
        code: "th",
        bcp47: "th-TH",
        name: "Thai",
        native_name: "ไทย",
    },
    StaticLanguage {
        code: "ms",
        bcp47: "ms-MY",
        name: "Malay",
        native_name: "Bahasa Melayu",
    },
];

pub fn supported_languages() -> Vec<LanguageSpec> {
    CATALOG
        .iter()
        .map(|l| LanguageSpec {
            code: l.code.to_string(),
            bcp47: l.bcp47.to_string(),
            name: l.name.to_string(),
            native_name: l.native_name.to_string(),
        })
        .collect()
}
