use algebraeon_rings::{polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn lifting_rational_factors_keeps_multiplicities() {
    let k = Polynomial::<Rational>::from_coeffs(vec![1, 0, 1])
        .algebraic_number_field()
        .unwrap();
    let ring = k.polynomials();
    let f = ring.var_pow(2);
    let factors = ring.factorize_rational_factorize_first(&f, &|g| ring.factor(g));
    assert_eq!(factors.powers().unwrap()[0].1, Natural::TWO);
    assert!(ring.equal(&ring.factorizations().expand(&factors), &f));
}
