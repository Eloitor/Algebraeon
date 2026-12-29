use algebraeon_rings::parsing::*;
use algebraeon_rings::quaternion_algebra::QuaternionAlgebraStructure;
use algebraeon_structures::*;

#[test]
fn unary_minus() {
    for (input, value) in [("-x^2", -4), ("(-x)^2", 4), ("2*-x^2", -8)] {
        let p = parse_integer_polynomial(input, "x").unwrap();
        assert_eq!(p.evaluate(&Integer::TWO), Integer::from(value));
    }
    let h = QuaternionAlgebraStructure::new(Rational::structure(), -Rational::ONE, -Rational::ONE);
    let q = parse_quaternion("-2i", &h).unwrap();
    assert!(h.equal(&q, &parse_quaternion("0-2i", &h).unwrap()));
    assert!(parse_integer_polynomial("-2x", "x").is_err());
}
