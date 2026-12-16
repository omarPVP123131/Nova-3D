//! Localization / internationalization (roadmap M9-132): a string table with
//! locale lookup and a default-locale fallback.

use std::collections::HashMap;

#[derive(Clone, Debug, Default)]
pub struct I18n {
    default: String,
    /// (locale, key) -> text
    table: HashMap<(String, String), String>,
}

impl I18n {
    pub fn new(default_locale: &str) -> Self {
        Self {
            default: default_locale.to_string(),
            table: HashMap::new(),
        }
    }

    pub fn set(&mut self, locale: &str, key: &str, text: &str) {
        self.table
            .insert((locale.to_string(), key.to_string()), text.to_string());
    }

    /// Look up `key` for `locale`, falling back to the default locale, then the key.
    pub fn t<'a>(&'a self, locale: &str, key: &'a str) -> &'a str {
        if let Some(s) = self.table.get(&(locale.to_string(), key.to_string())) {
            return s;
        }
        if locale != self.default {
            if let Some(s) = self.table.get(&(self.default.clone(), key.to_string())) {
                return s;
            }
        }
        key
    }

    pub fn default_locale(&self) -> &str {
        &self.default
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookup_with_fallback() {
        let mut t = I18n::new("en");
        t.set("en", "start", "Start");
        t.set("es", "start", "Comenzar");
        assert_eq!(t.t("es", "start"), "Comenzar");
        assert_eq!(t.t("fr", "start"), "Start"); // fallback to default
        assert_eq!(t.t("en", "missing"), "missing"); // key fallback
    }
}
