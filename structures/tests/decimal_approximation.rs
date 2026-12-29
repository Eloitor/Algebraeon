use algebraeon_structures::Rational;

#[test]
fn round_exactly_before_formatting_thousandths() {
    for (input, expected) in [
        ("49999999999999999/100000000000000000000", "0"),
        ("1/2000", "0.001"),
        ("-1/2000", "-0.001"),
        ("1999/2000", "1"),
        ("-1/10000", "0"),
        ("-11/10", "-1.1"),
        ("12/1000", "0.012"),
        ("0", "0"),
    ] {
        let q = input.parse::<Rational>().unwrap();
        assert_eq!(q.decimal_string_approx(), expected, "{input}");
    }
    let huge = format!("1{}", "0".repeat(306));
    assert_eq!(
        huge.parse::<Rational>().unwrap().decimal_string_approx(),
        huge
    );
}
