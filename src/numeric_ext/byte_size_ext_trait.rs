/// Byte size unit conversions (binary 1024-based).
pub trait ByteSizeExt {
    /// Bytes.
    fn bytes(&self) -> i64;
    /// Kilobytes.
    fn kilobytes(&self) -> i64;
    /// Megabytes.
    fn megabytes(&self) -> i64;
    /// Gigabytes.
    fn gigabytes(&self) -> i64;
    /// Terabytes.
    fn terabytes(&self) -> i64;
    /// Petabytes.
    fn petabytes(&self) -> i64;
    /// Exabytes.
    fn exabytes(&self) -> i64;
}
