use algebraeon_rings::{polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn reduced_ring_factorization_preserves_nonmonic_input() {
    let k = Polynomial::<Rational>::from_coeffs(vec![1, 0, 1])
        .algebraic_number_field()
        .unwrap();
    let ring = k.polynomials();
    for lc in [k.from_int(2), k.generator()] {
        let f = Polynomial::from_coeffs(vec![k.one(), lc]);
        let factors = ring.factor_primitive_sqfree_by_reduced_ring(&f);
        assert!(ring.equal(&ring.factorizations().expand(&factors), &f));
    }
}
