use algebraeon_rings::parsing::*;
use algebraeon_structures::*;

#[test]
fn integer_fractions() {
    for input in ["1/2", "1/2*x", "x*3/2", "(1/2*x+1)^2"] {
        assert!(parse_integer_polynomial(input, "x").is_err(), "{input}");
    }
    let p = parse_integer_polynomial("1/2*x + x*1/2 + 6/3", "x").unwrap();
    assert_eq!(p.evaluate(&Integer::ONE), Integer::from(3));
}
