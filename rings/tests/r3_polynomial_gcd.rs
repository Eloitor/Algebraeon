use algebraeon_rings::{polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn integer_polynomial_gcd_has_positive_leading_coefficient() {
    let r = Integer::structure().polynomials();
    let p = Polynomial::from_coeffs(vec![2, 4]);
    let neg = r.neg(&p);
    for other in [r.zero(), neg.clone(), r.mul(&neg, &r.var())] {
        assert_eq!(r.gcd(&neg, &other), p);
        assert_eq!(r.gcd(&other, &neg), p);
    }
}
