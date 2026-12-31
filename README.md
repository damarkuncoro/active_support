# active_support_rs

A Rust port of Ruby on Rails' ActiveSupport core extensions.

ActiveSupport adds convenience methods to core classes. Rust cannot monkey-patch core types, so this crate provides **extension traits** instead. Bring them into scope with the prelude:

```rust
use active_support_rs::prelude::*;
```

## Features

- **Blank/Present**: `is_blank`, `is_present`, `presence` for primitives, strings, slices, `Vec`, `HashMap`, `HashSet`, `Option`, `Path`/`PathBuf`.
- **Strings**: `StrExt` (squish, truncate, truncate_bytes, truncate_words, remove, exclude, indent, at/from/to/first/last, strip_heredoc, inquiry) and `Inflector` (pluralize, singularize, camelize, underscore, dasherize, titleize, demodulize, deconstantize, parameterize, classify, humanize, foreign_key, ordinalize, tableize, upcase_first, downcase_first).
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
active_support_rs = "0.1"
```

Or use a local path:

```toml
[dependencies]
active_support_rs = { path = "../active_support" }
```

## Features

The `crypto` feature is enabled by default and provides `MessageVerifier` and `MessageEncryptor`.

To use only the core helpers and skip crypto dependencies:

```toml
[dependencies]
active_support_rs = { version = "0.1", default-features = false }
```

## Quick Example

```rust
use active_support_rs::prelude::*;

fn main() {
    println!("{}", "post".pluralize());          // posts
    println!("{}", "foo_bar".camelize());       // FooBar
    println!("{}", "hello world".truncate(8)); // hello...
    let v = [1, 2, 3, 4];
    println!("{:?}", v.to_sentence());          // 1, 2, 3 and 4
}
```

## Examples

Run any of the included examples with Cargo:

```sh
cargo run --example basic
cargo run --example time_and_duration
cargo run --example cache
cargo run --example bug_hunt
cargo run --example bug_hunt --no-default-features
```

- `examples/basic.rs`: Strings, inflection, arrays, and number formatting.
- `examples/blank.rs`: `Blank` & `Present` traits (`is_blank`, `is_present`, `presence`).
- `examples/strings.rs`: String extensions & inflections (`squish`, `truncate`, `remove`, etc.).
- `examples/arrays.rs`: Array extensions (`second`, `sole`, `without`, `to_sentence`, etc.).
- `examples/hashes.rs`: Hash extensions (`reverse_merge`, `slice`, `except`, `stringify_keys`, etc.).
- `examples/numbers.rs`: Numeric extensions (`megabytes`, `ordinalize`, `seconds`, etc.).
- `examples/time_and_duration.rs`: Time & Date extensions (`TimeExt`, `DateExt`, `DurationExt`, `beginning_of_day`, etc.).
- `examples/enumerable.rs`: Enumerable extensions (`sum`, `index_by`, `group_by`, `pluck`, `tally`, `minimum`, `maximum`).
- `examples/object_ext.rs`: Object extensions (`is_in`, `presence_cloned`, `presence_in`).
- `examples/cache.rs`: In-memory caching with `MemoryStore` & `CacheStore` (`read`, `write`, `fetch`, `write_with_ttl`).
- `examples/notifications.rs`: ActiveSupport Notifications & Instrumentation (`subscribe`, `instrument`).
- `examples/callbacks.rs`: `CallbackChain` for `before` & `after` lifecycle hooks.
- `examples/ranges.rs`: `RangeExt` (`overlaps`, `covers_range`, `to_fs`).
- `examples/inquirers.rs`: `StringInquirer`, `EnvironmentInquirer`, and `ArrayInquirer`.
- `examples/parameter_filter.rs`: Sensitive parameter filtering (`ParameterFilter`).
- `examples/deprecation.rs`: Deprecation warning tracking & silencing (`Deprecation`).
- `examples/erb_util.rs`: ERB utilities (`html_escape`, `json_escape`).
- `examples/crypto.rs`: `MessageVerifier` and `MessageEncryptor`.
- `examples/benchmark.rs`: Monotonic benchmarking (`measure`, `realtime`, `realtime_ms`).
- `examples/number_helper.rs`: Comprehensive number helper formatting (`number_to_currency`, `number_to_phone`, etc.).
- `examples/indifferent_access.rs`: String-keyed map `HashWithIndifferentAccess`.
- `examples/ordered_options.rs`: Insertion-ordered options map `OrderedOptions`.
- `examples/backtrace_cleaner.rs`: Backtrace line filter & silencer `BacktraceCleaner`.
- `examples/error_reporter.rs`: Thread-safe error reporting bus `ErrorReporter`.
- `examples/lazy_load_hooks.rs`: Component lazy load hook registry `LazyLoadHooks`.
- `examples/security_utils.rs`: Constant-time string comparison `secure_compare`.
- `examples/bug_hunt.rs`: Edge-case and deterministic parser probes for numeric, date, range, escaping, crypto, and notification behavior.


## Fuzzing

Install nightly Rust and `cargo-fuzz`, then run:

```sh
cargo +nightly fuzz list
cargo +nightly fuzz run <target>
```

Each target runs until stopped. For a bounded run, add `-max_total_time=60`.

Targets cover the ISO 8601 parser, `ActiveDuration` arithmetic/serialization,
date shifts, range operations, HTML/JSON escaping, cache TTLs, message signing,
message encryption, and number helpers. For example:

```sh
cargo +nightly fuzz run active_duration -- -max_total_time=60
cargo +nightly fuzz run time_ext -- -max_total_time=60
cargo +nightly fuzz run escaping -- -max_total_time=60
```

## Documentation

See `DOCUMENTATION.md` for a full 5W1H reference of every function and usage examples.

## License

MIT
