use algebraeon_rings::parsing::*;
use algebraeon_structures::*;

#[test]
fn power_products() {
    for input in ["x*(x+1)^2", "(x+1)^2*x"] {
        let p = parse_integer_polynomial(input, "x").unwrap();
        assert_eq!(p.evaluate(&Integer::TWO), Integer::from(18));
        let q = parse_rational_polynomial(input, "x").unwrap();
        assert_eq!(q.evaluate(&Rational::TWO), Rational::from(18));
    }
}
