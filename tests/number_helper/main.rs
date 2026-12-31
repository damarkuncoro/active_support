use active_support_rs::number_helper::{
    number_to_currency, number_to_delimited, number_to_human, number_to_human_size,
    number_to_percentage, number_to_phone, number_to_rounded,
};

#[test]
fn number_helper_validation() {
    assert_eq!(number_to_delimited(1234567.89, ",", "."), "1,234,567.89");
    assert_eq!(number_to_delimited(-9876.5, ".", ","), "-9.876,5");
    assert_eq!(number_to_rounded(123.4567, 2), "123.46");
    assert_eq!(number_to_percentage(99.567, 1), "99.6%");
    assert_eq!(number_to_currency(1234.5, "$", 2, ",", "."), "$1,234.50");
    assert_eq!(number_to_currency(-1234.5, "$", 2, ",", "."), "-$1,234.50");
    assert_eq!(number_to_human_size(1.0, 2), "1 Byte");
    assert_eq!(number_to_human_size(512.0, 2), "512 Bytes");
    assert_eq!(number_to_human_size(1024.0, 2), "1 KB");
    assert_eq!(number_to_human_size(1536.0, 2), "1.5 KB");
    assert_eq!(number_to_human(123.0, 2), "123");
    assert_eq!(number_to_human(1234.0, 2), "1.23 Thousand");
    assert_eq!(number_to_human(2_500_000.0, 2), "2.5 Million");
    assert_eq!(
        number_to_phone("1235551234", false, "-", None, None),
        "123-555-1234"
    );
    assert_eq!(
        number_to_phone("1235551234", true, "-", Some("135"), Some("1")),
        "+1-(123) 555-1234 x 135"
    );
}

#[test]
fn number_helper_nan_inf() {
    assert_eq!(number_to_delimited(f64::NAN, ",", "."), "NaN");
    assert_eq!(number_to_delimited(f64::INFINITY, ",", "."), "inf");
    assert_eq!(number_to_rounded(f64::NAN, 2), "NaN");
    assert_eq!(number_to_percentage(f64::INFINITY, 1), "inf%");
    assert_eq!(number_to_currency(f64::NAN, "$", 2, ",", "."), "$NaN");
    assert_eq!(number_to_human_size(f64::INFINITY, 2), "inf");
    assert_eq!(number_to_human(f64::NEG_INFINITY, 2), "-inf");
}
