use algebraeon_rings::parsing::*;
use algebraeon_structures::*;

#[test]
fn numeric_powers() {
    let p = parse_integer_polynomial("2^3 + 5^0 + x", "x").unwrap();
    assert_eq!(p.evaluate(&Integer::ONE), Integer::from(10));
    let q = parse_rational_polynomial("1/2^2", "x").unwrap();
    assert_eq!(q.evaluate(&Rational::ZERO), Rational::from_integers(1, 4));
}
