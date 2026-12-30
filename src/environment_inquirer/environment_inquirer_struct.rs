use std::fmt;
use std::ops::Deref;

use crate::string_inquirer::StringInquirer;

/// Environment wrapper extending `StringInquirer` with `development`/`test`/`production`/`local`
/// helpers, mirroring `ActiveSupport::EnvironmentInquirer`.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct EnvironmentInquirer {
    inner: StringInquirer,
    development: bool,
    test: bool,
    production: bool,
    local: bool,
}

impl EnvironmentInquirer {
    /// Create a new `EnvironmentInquirer`.
    ///
    /// Returns `Err` if `env == "local"` because `"local"` is reserved in ActiveSupport.
    pub fn new(env: impl Into<String>) -> Result<Self, String> {
        let s = env.into();
        if s == "local" {
            return Err("'local' is a reserved environment name".to_string());
        }
        let development = s == "development";
        let test = s == "test";
        let production = s == "production";
        let local = development || test;
        Ok(Self {
            inner: StringInquirer::new(s),
            development,
            test,
            production,
            local,
        })
    }

    /// Return `true` if the environment is `"development"`.
    pub fn is_development(&self) -> bool {
        self.development
    }

    /// Return `true` if the environment is `"test"`.
    pub fn is_test(&self) -> bool {
        self.test
    }

    /// Return `true` if the environment is `"production"`.
    pub fn is_production(&self) -> bool {
        self.production
    }

    /// Return `true` if the environment is `"development"` or `"test"`.
    pub fn is_local(&self) -> bool {
        self.local
    }

    /// Return `true` if the environment equals `expected`.
    pub fn is(&self, expected: &str) -> bool {
        self.inner.is(expected)
    }

    /// Borrow the underlying string slice.
    pub fn as_str(&self) -> &str {
        self.inner.as_str()
    }
}

impl Deref for EnvironmentInquirer {
    type Target = str;

    fn deref(&self) -> &Self::Target {
        &self.inner
    }
}

impl fmt::Display for EnvironmentInquirer {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        self.inner.fmt(f)
    }
}
