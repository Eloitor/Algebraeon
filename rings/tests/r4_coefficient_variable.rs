use algebraeon_rings::{polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn norm_factorization_distinguishes_x_from_theta() {
    let k = Polynomial::<Rational>::from_coeffs(vec![-2, 0, 1])
        .algebraic_number_field()
        .unwrap();
    let ring = k.polynomials();
    let f = ring.add(&ring.var(), &Polynomial::constant(k.generator()));
    let factors = ring.factor_monic_sqfree_by_polynomial_norm(&f);
    assert!(ring.equal(&ring.factorizations().expand(&factors), &f));
    let g = ring.mul(&f, &ring.var());
    let factors = ring.factor_monic_sqfree_by_polynomial_norm(&g);
    assert_eq!(factors.powers().unwrap().len(), 2);
    assert!(ring.equal(&ring.factorizations().expand(&factors), &g));
}
