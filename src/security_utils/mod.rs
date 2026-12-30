//! Constant-time string comparison utilities from `ActiveSupport::SecurityUtils`.

mod fixed_length_secure_compare;
mod secure_compare;
mod secure_compare_rotator;

pub use fixed_length_secure_compare::fixed_length_secure_compare;
pub use secure_compare::secure_compare;
pub use secure_compare_rotator::{InvalidMatch, SecureCompareRotator};
