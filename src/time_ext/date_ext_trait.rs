/// Date core extensions from ActiveSupport.
pub trait DateExt: Sized {
    /// Beginning of month.
    fn beginning_of_month(&self) -> Self;
    /// End of month.
    fn end_of_month(&self) -> Self;
    /// Beginning of quarter.
    fn beginning_of_quarter(&self) -> Self;
    /// End of quarter.
    fn end_of_quarter(&self) -> Self;
    /// Beginning of year.
    fn beginning_of_year(&self) -> Self;
    /// End of year.
    fn end_of_year(&self) -> Self;
    /// Beginning of week.
    fn beginning_of_week(&self) -> Self;
    /// End of week.
    fn end_of_week(&self) -> Self;
    /// Next month.
    fn next_month(&self, n: u32) -> Self;
    /// Prev month.
    fn prev_month(&self, n: u32) -> Self;
    /// Next year.
    fn next_year(&self, n: i32) -> Self;
    /// Prev year.
    fn prev_year(&self, n: i32) -> Self;
    /// Next day.
    fn next_day(&self, n: i64) -> Self;
    /// Prev day.
    fn prev_day(&self, n: i64) -> Self;
    /// Monday.
    fn monday(&self) -> Self;
    /// Sunday.
    fn sunday(&self) -> Self;
}
