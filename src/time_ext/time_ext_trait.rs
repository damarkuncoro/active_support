/// Time core extensions from ActiveSupport.
pub trait TimeExt: Sized {
    /// Beginning of day.
    fn beginning_of_day(&self) -> Self;
    /// End of day.
    fn end_of_day(&self) -> Self;
    /// Middle of day.
    fn middle_of_day(&self) -> Self;
    /// Beginning of week.
    fn beginning_of_week(&self) -> Self;
    /// End of week.
    fn end_of_week(&self) -> Self;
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
    /// Monday.
    fn monday(&self) -> Self;
    /// Sunday.
    fn sunday(&self) -> Self;
    /// Next day.
    fn next_day(&self, n: i64) -> Self;
    /// Prev day.
    fn prev_day(&self, n: i64) -> Self;
    /// Next week.
    fn next_week(&self, n: i64) -> Self;
    /// Prev week.
    fn prev_week(&self, n: i64) -> Self;
    /// Next month.
    fn next_month(&self, n: u32) -> Self;
    /// Prev month.
    fn prev_month(&self, n: u32) -> Self;
    /// Next year.
    fn next_year(&self, n: i32) -> Self;
    /// Prev year.
    fn prev_year(&self, n: i32) -> Self;
    /// Next quarter.
    fn next_quarter(&self, n: u32) -> Self;
    /// Prev quarter.
    fn prev_quarter(&self, n: u32) -> Self;
    /// Seconds since midnight.
    fn seconds_since_midnight(&self) -> i64;
    /// Seconds until end of day.
    fn seconds_until_end_of_day(&self) -> i64;
    /// All day.
    fn all_day(&self) -> (Self, Self);
    /// All week.
    fn all_week(&self) -> (Self, Self);
    /// All month.
    fn all_month(&self) -> (Self, Self);
    /// All quarter.
    fn all_quarter(&self) -> (Self, Self);
    /// All year.
    fn all_year(&self) -> (Self, Self);
    /// Advance.
    fn advance(
        &self,
        days: i64,
        months: i32,
        years: i32,
        hours: i64,
        minutes: i64,
        seconds: i64,
    ) -> Self;
    /// To fs.
    fn to_fs(&self, format: &str) -> String;
}
