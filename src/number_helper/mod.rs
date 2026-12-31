//! Number formatting helpers from `ActiveSupport::NumberHelper`.

mod number_to_currency;
mod number_to_delimited;
mod number_to_human;
mod number_to_human_size;
mod number_to_percentage;
mod number_to_phone;
mod number_to_rounded;
mod strip_insignificant_zeros;

pub use number_to_currency::number_to_currency;
pub use number_to_delimited::number_to_delimited;
pub use number_to_human::number_to_human;
pub use number_to_human_size::number_to_human_size;
pub use number_to_percentage::number_to_percentage;
pub use number_to_phone::number_to_phone;
pub use number_to_rounded::number_to_rounded;
