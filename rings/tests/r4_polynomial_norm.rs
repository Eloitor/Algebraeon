use algebraeon_rings::{polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn norms_are_invariant_under_rescaling_the_modulus() {
    for coeffs in [vec![-3, 0, 2], vec![3, 0, -2]] {
        let k = Polynomial::<Rational>::from_coeffs(coeffs)
            .algebraic_number_field()
            .unwrap();
        let ring = k.polynomials();
        let a = k.generator();
        let norm = ring.polynomial_norm_by_symmetric_polynomials(&Polynomial::constant(a.clone()));
        assert_eq!(norm.as_constant(), Some(k.norm(&a)));
        let f = ring.var();
        let factors = ring.factor_monic_sqfree_by_polynomial_norm(&f);
        assert!(ring.equal(&ring.factorizations().expand(&factors), &f));
    }
}
