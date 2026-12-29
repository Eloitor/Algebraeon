use algebraeon_rings::parsing::*;
use algebraeon_structures::*;

use algebraeon_rings::polynomial::{MultiPolynomial, Variable};
use std::collections::HashMap;
#[test]
fn integral_after_collecting_like_terms() {
    let x = Variable::new("x");
    let y = Variable::new("y");
    let vars = HashMap::from([("x", x), ("y", y)]);
    let parse = |s| parse_multivariate_integer_polynomial(s, vars.clone());
    let ring = MultiPolynomial::<Integer>::structure();
    for s in ["4/2*x*y", "1/2*x*y + 3/2*y*x", "1/2*(4*x*y)"] {
        assert!(ring.equal(&parse(s).unwrap(), &parse("2*x*y").unwrap()));
    }
    assert!(parse("x+1/2*y").is_err());
}
