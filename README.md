# active_support

A Rust port of Ruby on Rails' ActiveSupport core extensions.

ActiveSupport adds convenience methods to core classes. Rust cannot monkey-patch core types, so this crate provides **extension traits** instead. Bring them into scope with the prelude:

```rust
use active_support::prelude::*;
```

## Features

- **Blank/Present**: `is_blank`, `is_present`, `presence` for primitives, strings, slices, `Vec`, `HashMap`, `HashSet`, `Option`, `Path`/`PathBuf`.
- **Strings**: `StrExt` (squish, truncate, truncate_bytes, truncate_words, remove, exclude, indent, at/from/to/first/last, strip_heredoc, inquiry) and `Inflector` (pluralize, singularize, camelize, underscore, dasherize, titleize, demodulize, deconstantize, parameterize, classify, humanize, foreign_key, ordinalize, tableize).
- **Arrays**: `ArrayExt` (second..fifth, forty_two, second_to_last, third_to_last, from/to, many, sole, including, without/excluding, compact_blank, split, in_groups, in_groups_of, to_sentence, inquiry), plus `array_ext::wrap` and `array_ext::extract`.
- **Hashes**: `HashExt` (reverse_merge/with_defaults, slice, except, assert_valid_keys, stringify_keys, merge, compact_blank, transform_keys, transform_values), plus `deep_merge`, `deep_merge_with`, `deep_transform_keys`, `deep_transform_values` for `serde_json::Value`, and `HashOptionExt::compact`.
- **Numeric**: `NumericExt` (bytes..exabytes, seconds..years, ago/since/until) for integers and floats; `IntegerExt` (is_multiple_of, ordinal, ordinalize); `DurationExt` for chrono durations.
- **Time/Date & Duration**: `TimeExt` for `DateTime<Utc>`, `DateExt` for `NaiveDate`, and `ActiveDuration` (calendar parts, `parse` / `iso8601`).
- **Range & Pathname**: `RangeExt` (overlaps/overlap, covers_range, sole_item, to_fs) and `PathnameExt` (existence).
- **Enumerable & Object**: `EnumerableExt` (sum, index_by, index_with, group_by, pluck, pick, exclude, tally, minimum, maximum, many_with, in_order_of) and `ObjectExt` (is_in, presence_cloned), plus `to_query` / `to_query_with_namespace`.
- **Inquirers, Options & Formatting**: `StringInquirer`, `EnvironmentInquirer`, `ArrayInquirer`, `HashWithIndifferentAccess`, `OrderedOptions`, and `number_helper` (`number_to_delimited`, `number_to_rounded`, `number_to_percentage`, `number_to_currency`, `number_to_human_size`, `number_to_human`, `number_to_phone`).
- **Utilities & Runtime**: `security_utils` (`secure_compare`, `fixed_length_secure_compare`), `ParameterFilter`, `BacktraceCleaner`, `Notifications`, `EventReporter`, `CacheStore` / `MemoryStore`, `atomic_write`, `FileUpdateChecker`, `ErrorReporter`, `ExecutionContext`, `Deprecation`, `LazyLoadHooks`, `CallbackChain`, `TagStack`, `MessageVerifier`, `MessageEncryptor`, and `benchmark` (`measure`, `realtime`, `realtime_ms`).

## Installation

Add to your `Cargo.toml`:

```toml
[dependencies]
active_support = "0.1"
```

Or use a local path:

```toml
[dependencies]
active_support = { path = "../active_support" }
```

## Features

The `crypto` feature is enabled by default and provides `MessageVerifier` and `MessageEncryptor`.

To use only the core helpers and skip crypto dependencies:

```toml
[dependencies]
active_support = { version = "0.1", default-features = false }
```

## Quick Example

```rust
use active_support::prelude::*;

fn main() {
    println!("{}", "post".pluralize());          // posts
    println!("{}", "foo_bar".camelize());       // FooBar
    println!("{}", "hello world".truncate(8)); // hello...
    let v = [1, 2, 3, 4];
    println!("{:?}", v.to_sentence());          // 1, 2, 3 and 4
}
```

## Examples

Run the included examples with Cargo:

```sh
cargo run --example basic
cargo run --example crypto
```

- `examples/basic.rs`: strings, inflection, arrays, and number formatting.
- `examples/crypto.rs`: `MessageVerifier` and `MessageEncryptor`.


## Fuzzing

Install nightly Rust and `cargo-fuzz`, then run:

```sh
cargo +nightly fuzz run iso8601
cargo +nightly fuzz run number_helpers
cargo +nightly fuzz run message_verifier
cargo +nightly fuzz run message_encryptor
```

Each target runs until stopped. For a bounded run, add `-max_total_time=60`.

## Documentation

See `DOCUMENTATION.md` for a full 5W1H reference of every function and usage examples.

## License

MIT
