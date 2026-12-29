use algebraeon_rings::{
    finite_fields::quaternary_field::QuaternaryField, polynomial::*, structure::*,
};
use algebraeon_structures::*;

#[test]
fn repeated_roots_over_f4_use_inverse_frobenius() {
    use QuaternaryField::{Alpha, Beta, One, Zero};
    let ring = Polynomial::<QuaternaryField>::structure();
    let f = Polynomial::from_coeffs(vec![Alpha, Zero, One]);
    let squarefree = ring.factorize_monic(&f).unwrap().factorize_squarefree();
    assert_eq!(squarefree.into_monic_factored().into_polynomial(), f);
    let factors = ring.factor(&f);
    assert_eq!(
        factors.powers().unwrap(),
        &vec![(Polynomial::from_coeffs(vec![Beta, One]), Natural::TWO)]
    );
}
