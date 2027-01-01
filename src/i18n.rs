//! Bundled gettext localization.
//!
//! Catalogs are compiled from `assets/i18n/*.po` into Rust modules at build
//! time, so there is no libintl, no runtime PO parsing, and no network access.
//! English is both the source language and the fallback for any untranslated
//! message. Only languages with a catalog are offered.

use serde::{Deserialize, Serialize};
use std::borrow::Cow;

include!(concat!(env!("OUT_DIR"), "/catalogs.rs"));

/// Translates `source`, naming the app ZapDark.
pub fn gettext(locale: Locale, source: &'static str) -> Cow<'static, str> {
    named(fastframe_i18n::gettext(locale, source))
}

/// Translates `source` as used in `context`, naming the app ZapDark.
pub fn pgettext(locale: Locale, context: &'static str, source: &'static str) -> Cow<'static, str> {
    named(fastframe_i18n::pgettext(locale, context, source))
}

/// Chooses the phrase for `count`, naming the app ZapDark.
pub fn ngettext(
    locale: Locale,
    singular: &'static str,
    plural: &'static str,
    count: u32,
) -> Cow<'static, str> {
    named(fastframe_i18n::ngettext(locale, singular, plural, count))
}

/// The messages and their translations keep upstream's name, so catalogs
/// merge without conflicts; what is shown says ZapDark. Upstream's tests
/// compare against the messages, so they see them unchanged.
fn named(text: Cow<'static, str>) -> Cow<'static, str> {
    if cfg!(test) { text } else { renamed(text) }
}

fn renamed(text: Cow<'static, str>) -> Cow<'static, str> {
    // The command's name too, in "Run zapfast reload-themes".
    if text.contains("ZapFast") || text.contains("zapfast") {
        Cow::Owned(
            text.replace("ZapFast", "ZapDark")
                .replace("zapfast", "zapdark"),
        )
    } else {
        text
    }
}

/// The interface languages ZapFast knows about.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub enum Locale {
    #[default]
    #[serde(rename = "en")]
    English,
    #[serde(rename = "pt-BR")]
    PortugueseBrazil,
    #[serde(rename = "pt-PT")]
    PortuguesePortugal,
    #[serde(rename = "de")]
    German,
    #[serde(rename = "es")]
    Spanish,
    #[serde(rename = "it")]
    Italian,
    #[serde(rename = "fr")]
    French,
    #[serde(rename = "ru")]
    Russian,
    #[serde(rename = "uk")]
    Ukrainian,
    #[serde(rename = "zh-Hans")]
    ChineseSimplified,
    #[serde(rename = "zh-Hant")]
    ChineseTraditional,
    #[serde(rename = "tr")]
    Turkish,
    #[serde(rename = "id")]
    Indonesian,
    #[serde(rename = "jv")]
    Javanese,
    #[serde(rename = "su")]
    Sundanese,
    #[serde(rename = "nl")]
    Dutch,
    #[serde(rename = "pl")]
    Polish,
    #[serde(rename = "cs")]
    Czech,
    #[serde(rename = "ar")]
    Arabic,
    #[serde(rename = "he")]
    Hebrew,
}

impl Locale {
    /// The languages ZapDark comes in. The other locales keep their names, so
    /// upstream's code about them merges, but they have no translations, are
    /// never detected and are not offered.
    pub const ALL: [Locale; 2] = [Self::English, Self::Spanish];

    /// Whether the language reads right to left, so the interface is laid
    /// out mirrored: what sits on the left for English sits on the right.
    pub fn rtl(self) -> bool {
        matches!(self, Self::Arabic | Self::Hebrew)
    }

    /// The language's own name, for the picker.
    pub fn label(self) -> &'static str {
        match self {
            Self::English => "English",
            Self::PortugueseBrazil => "Português (Brasil)",
            Self::PortuguesePortugal => "Português (Portugal)",
            Self::German => "Deutsch",
            Self::Spanish => "Español",
            Self::Italian => "Italiano",
            Self::French => "Français",
            Self::Russian => "Русский",
            Self::Ukrainian => "Українська",
            Self::ChineseSimplified => "简体中文",
            Self::ChineseTraditional => "繁體中文",
            Self::Turkish => "Türkçe",
            Self::Indonesian => "Bahasa Indonesia",
            Self::Javanese => "Basa Jawa",
            Self::Sundanese => "Basa Sunda",
            Self::Dutch => "Nederlands",
            Self::Polish => "Polski",
            Self::Czech => "Čeština",
            Self::Arabic => "العربية",
            Self::Hebrew => "עברית",
        }
    }

    /// Maps a system language tag (BCP 47 or POSIX) to a supported locale by
    /// its language subtag.
    pub fn from_system(identifier: &str) -> Option<Locale> {
        fastframe_i18n::LanguageTag::parse(identifier).and_then(|tag| Self::from_tag(&tag))
    }

    /// Maps a parsed language tag to a supported locale, or `None` when the
    /// language has no catalog.
    fn from_tag(tag: &fastframe_i18n::LanguageTag) -> Option<Locale> {
        match tag.language.as_str() {
            "en" => Some(Self::English),
            "es" => Some(Self::Spanish),
            _ => None,
        }
    }
}

impl fastframe_i18n::Locale for Locale {
    /// The compiled message catalog for this locale. English has none: the
    /// source strings are already English.
    fn catalog(self) -> Option<&'static dyn fastframe_i18n::Translator> {
        match self {
            Self::Spanish => Some(&es::Translator),
            _ => None,
        }
    }
}

/// Uses the general translation until a locale has translated the new context.
pub(crate) fn pgettext_with_fallback(
    locale: Locale,
    context: &'static str,
    source: &'static str,
) -> Cow<'static, str> {
    let Some(catalog) = fastframe_i18n::Locale::catalog(locale) else {
        return Cow::Borrowed(source);
    };
    let translated = catalog.translate(source, Some(context));
    if translated == source {
        catalog.translate(source, None)
    } else {
        translated
    }
}

/// Puts the values in place of the `{key}`s of a translated text, all at
/// once: a name that itself holds `{group}` is not filled in again.
pub(crate) fn fill(text: &str, values: &[(&str, &str)]) -> String {
    let mut out = String::with_capacity(text.len());
    let mut rest = text;
    while let Some(open) = rest.find('{') {
        out.push_str(&rest[..open]);
        rest = &rest[open..];
        let known = values.iter().find_map(|(key, value)| {
            let after = rest[1..].strip_prefix(*key)?.strip_prefix('}')?;
            Some((*value, after))
        });
        match known {
            Some((value, after)) => {
                out.push_str(value);
                rest = after;
            }
            None => {
                out.push('{');
                rest = &rest[1..];
            }
        }
    }
    out.push_str(rest);
    out
}

/// The first supported language the operating system prefers, falling back
/// to English.
///
/// Unit tests assert the English source strings, so the machine the suite runs
/// on must not decide their outcome: a developer with a Portuguese Brazil
/// system would otherwise see failures that the continuous integration, running
/// in English, does not.
pub fn detect() -> Locale {
    if cfg!(test) {
        return Locale::English;
    }
    fastframe_i18n::detect(Locale::from_tag).unwrap_or_default()
}

/// Resolves a stored preference: an explicit choice wins, otherwise detect.
pub fn resolve(interface_language: Option<Locale>) -> Locale {
    interface_language.unwrap_or_else(detect)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_app_is_called_zapdark() {
        assert_eq!(renamed("Lock ZapFast".into()), "Lock ZapDark");
        assert_eq!(renamed("Run zapfast x".into()), "Run zapdark x");
        assert!(matches!(renamed("Chats".into()), Cow::Borrowed("Chats")));
    }

    #[test]
    fn a_filled_in_value_is_not_filled_in_again() {
        assert_eq!(
            fill(
                "{name} left {group}, {other} {",
                &[("name", "{group}"), ("group", "{name}")]
            ),
            "{group} left {name}, {other} {"
        );
    }

    #[test]
    fn english_and_spanish_are_the_only_languages() {
        assert_eq!(Locale::ALL, [Locale::English, Locale::Spanish]);
        for tag in ["es", "es-ES", "es_UY.UTF-8", "es-419"] {
            assert_eq!(Locale::from_system(tag), Some(Locale::Spanish), "{tag}");
        }
        assert_eq!(Locale::from_system("en-GB"), Some(Locale::English));
        for tag in ["de-DE", "pt-BR", "zh-Hant", "ar", "he"] {
            assert_eq!(Locale::from_system(tag), None, "{tag}");
        }
        assert_eq!(resolve(Some(Locale::Spanish)), Locale::Spanish);
        assert_eq!(resolve(None), Locale::English);
    }

    #[test]
    fn spanish_translates_plain_contextual_and_plural_messages() {
        let es = Locale::Spanish;
        assert_eq!(gettext(es, "Download"), "Descargar");
        assert_eq!(
            gettext(es, "Source code on GitHub"),
            "Código fuente en GitHub"
        );
        let plural = |count| ngettext(es, "{} member", "{} members", count);
        assert_ne!(plural(1), plural(2));
        assert_ne!(plural(2), "{} members");
    }

    #[test]
    fn unknown_messages_and_languages_without_a_catalog_stay_english() {
        let missing = "A message no catalog holds";
        assert_eq!(gettext(Locale::Spanish, missing), missing);
        assert_eq!(gettext(Locale::German, "Download"), "Download");
    }
}
