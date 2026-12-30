use super::{
    camelize, classify, dasherize, deconstantize, demodulize, downcase_first, foreign_key,
    humanize, ordinal, ordinalize, parameterize, pluralize, singularize, tableize, titleize,
    transliterate, underscore, upcase_first,
};

/// Inflection helpers ported from ActiveSupport.
pub trait Inflector {
    /// Return the plural form of a word.
    fn pluralize(&self) -> String;
    /// Return the singular form of a word.
    fn singularize(&self) -> String;
    /// Convert to CamelCase (first letter upper).
    fn camelize(&self) -> String {
        self.camelize_with_first(true)
    }
    /// Convert to camelCase (first letter lower).
    fn camelize_lower(&self) -> String {
        self.camelize_with_first(false)
    }
    /// Camelize with control over first letter case.
    fn camelize_with_first(&self, first_upper: bool) -> String;
    /// Convert CamelCase to snake_case.
    fn underscore(&self) -> String;
    /// Replace underscores with dashes.
    fn dasherize(&self) -> String;
    /// Title-case each word.
    fn titleize(&self) -> String;
    /// Strip module namespace, keep last segment.
    fn demodulize(&self) -> String;
    /// Remove the last namespace segment.
    fn deconstantize(&self) -> String;
    /// Create a URL-safe slug with a separator.
    fn parameterize(&self, separator: &str) -> String;
    /// Create a URL-safe slug with `-`.
    fn parameterize_default(&self) -> String {
        self.parameterize("-")
    }
    /// Convert a class name to a table name.
    fn tableize(&self) -> String;
    /// Convert a table name to a class name.
    fn classify(&self) -> String;
    /// Humanize an underscored string.
    fn humanize(&self) -> String;
    /// Build a foreign key name.
    fn foreign_key(&self, separate: bool) -> String;
    /// Return the ordinal suffix (`"st"`, `"nd"`, `"rd"`, `"th"`) for a number string.
    fn ordinal(&self) -> &'static str;
    /// Add an ordinal suffix to a number string.
    fn ordinalize(&self) -> String;
    /// Uppercase only the first character, leaving the rest unchanged.
    fn upcase_first(&self) -> String;
    /// Lowercase only the first character, leaving the rest unchanged.
    fn downcase_first(&self) -> String;
    /// Replace non-ASCII Latin characters with ASCII approximations.
    fn transliterate(&self, replacement: &str) -> String;
}

impl Inflector for str {
    fn pluralize(&self) -> String {
        pluralize(self)
    }
    fn singularize(&self) -> String {
        singularize(self)
    }
    fn camelize_with_first(&self, first_upper: bool) -> String {
        camelize(self, first_upper)
    }
    fn underscore(&self) -> String {
        underscore(self)
    }
    fn dasherize(&self) -> String {
        dasherize(self)
    }
    fn titleize(&self) -> String {
        titleize(self)
    }
    fn demodulize(&self) -> String {
        demodulize(self)
    }
    fn deconstantize(&self) -> String {
        deconstantize(self)
    }
    fn parameterize(&self, separator: &str) -> String {
        parameterize(self, separator)
    }
    fn tableize(&self) -> String {
        tableize(self)
    }
    fn classify(&self) -> String {
        classify(self)
    }
    fn humanize(&self) -> String {
        humanize(self)
    }
    fn foreign_key(&self, separate: bool) -> String {
        foreign_key(self, separate)
    }
    fn ordinal(&self) -> &'static str {
        ordinal(self)
    }
    fn ordinalize(&self) -> String {
        ordinalize(self)
    }
    fn upcase_first(&self) -> String {
        upcase_first(self)
    }
    fn downcase_first(&self) -> String {
        downcase_first(self)
    }
    fn transliterate(&self, replacement: &str) -> String {
        transliterate(self, replacement)
    }
}
