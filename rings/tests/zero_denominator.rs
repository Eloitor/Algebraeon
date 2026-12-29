use algebraeon_rings::parsing::*;

#[test]
fn zero_denominator() {
    assert!(parse_rational_polynomial("1/0 + x", "x").is_err());
    assert!(parse_integer_polynomial("0/00", "x").is_err());
    for input in ["٣", "1/٣", "٣/2", "x^٣"] {
        assert!(parse_rational_polynomial(input, "x").is_err(), "{input}");
    }
    assert!(parse_rational_polynomial("1/2 + x", "x").is_ok());
}
