# Changelog

## Unreleased

- The crate package is named `active_support_rs` because `active_support` is
  already in use on crates.io. Add `active_support_rs` as the dependency and
  import it as `active_support_rs` in Rust code.
- Restore coverage for cache expiration and cleanup, notifications, duration
  helpers, file updates, and string and object extensions.
- CI now checks Rust 1.85, tests builds with and without default features, and
  checks formatting and Clippy on stable Rust.

## 0.1.1

- Add runnable examples and CI build step.
- Add package metadata and changelog.
- Add fuzz targets for ISO8601 and number helpers.
- Resolve branch divergence with origin.

## 0.1.0

- Initial release.
- Core ActiveSupport helpers for strings, inflection, arrays, hashes, numbers, dates, and ranges.
- Optional crypto feature with `MessageVerifier` and `MessageEncryptor`.
- Parity tests against Rails 8.1 reference behavior.
