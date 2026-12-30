//! Inflections ported from ActiveSupport.

mod camelize;
mod classify;
mod dasherize;
mod deconstantize;
mod demodulize;
mod find_irregular_plural;
mod find_irregular_singular;
mod foreign_key;
mod humanize;
mod inflector_trait;
mod irregular_rules;
mod match_case;
mod ordinalize;
mod parameterize;
mod pluralize;
mod pluralize_rules;
mod singularize;
mod singularize_rules;
mod tableize;
mod titleize;
mod uncountables;
mod underscore;

pub(crate) use find_irregular_plural::find_irregular_plural;
pub(crate) use find_irregular_singular::find_irregular_singular;
pub(crate) use match_case::match_case;
pub(crate) use uncountables::is_uncountable;

pub use camelize::camelize;
pub use classify::classify;
pub use dasherize::dasherize;
pub use deconstantize::deconstantize;
pub use demodulize::demodulize;
pub use foreign_key::foreign_key;
pub use humanize::humanize;
pub use inflector_trait::Inflector;
pub use ordinalize::ordinalize;
pub use parameterize::parameterize;
pub use pluralize::pluralize;
pub use singularize::singularize;
pub use tableize::tableize;
pub use titleize::titleize;
pub use underscore::underscore;
