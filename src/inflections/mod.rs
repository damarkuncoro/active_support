//! Inflections ported from ActiveSupport.

mod irregulars;
mod uncountables;
mod match_case;
mod inflector_trait;
mod pluralize;
mod singularize;
mod camelize;
mod underscore;
mod titleize;
mod demodulize;
mod deconstantize;
mod parameterize;
mod classify;
mod humanize;
mod foreign_key;
mod ordinalize;

pub(crate) use irregulars::{find_irregular_plural, find_irregular_singular};
pub(crate) use uncountables::is_uncountable;
pub(crate) use match_case::match_case;

pub use inflector_trait::Inflector;
pub use pluralize::pluralize;
pub use singularize::singularize;
pub use camelize::camelize;
pub use underscore::underscore;
pub use titleize::titleize;
pub use demodulize::demodulize;
pub use deconstantize::deconstantize;
pub use parameterize::parameterize;
pub use classify::classify;
pub use humanize::humanize;
pub use foreign_key::foreign_key;
pub use ordinalize::ordinalize;
