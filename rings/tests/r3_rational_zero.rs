use algebraeon_rings::{polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn zero_has_the_zero_factorization_over_the_rationals() {
    for zero in [
        Polynomial::<Rational>::zero(),
        Polynomial::constant(Rational::ZERO),
    ] {
        assert!(zero.factor().is_zero());
    }
    assert!(!Polynomial::constant(Rational::ONE).factor().is_zero());
}
