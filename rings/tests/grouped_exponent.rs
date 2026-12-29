use algebraeon_rings::parsing::*;
use algebraeon_structures::*;

use algebraeon_rings::{polynomial::Variable, quaternion_algebra::QuaternionAlgebraStructure};

#[test]
fn parenthesized_exponents() {
    let p = parse_integer_polynomial("x^((2))", "x").unwrap();
    assert_eq!(p.evaluate(&Integer::TWO), Integer::from(4));
    let vars = [("x", Variable::new("x"))].into();
    assert!(parse_multivariate_rational_polynomial("x^(2)", vars).is_ok());
    let h = QuaternionAlgebraStructure::new(Rational::structure(), -Rational::ONE, -Rational::ONE);
    assert!(h.equal(
        &parse_quaternion("2i^(2)", &h).unwrap(),
        &parse_quaternion("-2", &h).unwrap()
    ));
    for s in ["x^(1/2)", "x^(-2)", "x^(x)"] {
        assert!(parse_rational_polynomial(s, "x").is_err());
    }
}
