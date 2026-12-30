/// Integer-specific extensions from ActiveSupport (`core_ext/integer`).
pub trait IntegerExt: Copy {
    /// Return `true` if `self` is evenly divisible by `other`.
    ///
    /// Following ActiveSupport's `Integer#multiple_of?`, `0.is_multiple_of(0)` is `true`.
    fn is_multiple_of(&self, other: Self) -> bool;

    /// Return the English ordinal suffix (`"st"`, `"nd"`, `"rd"`, or `"th"`).
    fn ordinal(&self) -> &'static str;

    /// Return the number formatted with its ordinal suffix (e.g. `"1st"`, `"-11th"`).
    fn ordinalize(&self) -> String;
}
