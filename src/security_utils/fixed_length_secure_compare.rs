/// Constant-time comparison for fixed-length strings.
///
/// Mirrors `ActiveSupport::SecurityUtils.fixed_length_secure_compare`.
/// Returns an `Err` if the byte lengths do not match.
pub fn fixed_length_secure_compare(a: &str, b: &str) -> Result<bool, String> {
    let ab = a.as_bytes();
    let bb = b.as_bytes();
    if ab.len() != bb.len() {
        return Err("string length mismatch.".to_string());
    }
    let mut res: u8 = 0;
    for (x, y) in ab.iter().zip(bb.iter()) {
        res |= x ^ y;
    }
    Ok(res == 0)
}
