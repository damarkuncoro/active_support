# active_support

A Rust port of Ruby on Rails' ActiveSupport core extensions.

ActiveSupport adds convenience methods to core classes. Rust cannot monkey-patch core types, so this crate provides **extension traits** instead. Bring them into scope with the prelude:

```rust
use active_support::prelude::*;
```

## Features

- **Blank/Present**: `is_blank`, `is_present`, `presence` for primitives, strings, slices, `Vec`, `HashMap`, `HashSet`, `Option`.
- **Strings**: `StrExt` (squish, truncate, indent, at/from/to/first/last, strip_heredoc) and `Inflector` (pluralize, singularize, camelize, underscore, dasherize, titleize, demodulize, deconstantize, parameterize, classify, humanize, foreign_key, ordinalize, tableize).
- **Arrays**: `ArrayExt` (second..fifth, forty_two, from/to, many, sole, without, split, in_groups, in_groups_of, to_sentence).
- **Hashes**: `HashExt` (reverse_merge, slice, except, assert_valid_keys, stringify_keys, merge), plus `deep_merge`, `deep_transform_keys`, `deep_transform_values` for `serde_json::Value`, and `HashOptionExt::compact`.
- **Numeric**: `NumericExt` (bytes..exabytes, seconds..years, ago/since/until) for integers and floats; `DurationExt` for chrono durations.
- **Time/Date**: `TimeExt` for `DateTime<Utc>` and `DateExt` for `NaiveDate`.
- **Enumerable**: `EnumerableExt` (sum, index_by, group_by, pluck, exclude, tally, minimum, maximum).
- **Object**: `ObjectExt` (is_in, presence_cloned).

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

## Documentation

See `DOCUMENTATION.md` for a full 5W1H reference of every function and usage examples.

## License

MIT
