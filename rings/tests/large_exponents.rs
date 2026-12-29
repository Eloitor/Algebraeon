use algebraeon_rings::parsing::*;
use algebraeon_rings::polynomial::Variable;

#[test]
fn large_exponents() {
    let input = format!("x^{}", usize::MAX as u128 + 1);
    assert!(parse_integer_polynomial(&input, "x").is_err());
    assert!(parse_rational_polynomial(&input, "x").is_err());
    for s in [
        format!("x^{}", usize::MAX),
        format!("x^{}*x^2", usize::MAX - 1),
    ] {
        assert!(parse_integer_polynomial(&s, "x").is_err());
        assert!(parse_rational_polynomial(&s, "x").is_err());
    }
    let vars = [("x", Variable::new("x"))].into();
    assert!(parse_multivariate_integer_polynomial(&input, vars).is_err());
}
