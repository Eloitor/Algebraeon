use algebraeon_rings::{polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn non_monic_repeated_factors_keep_their_full_unit() {
    let ring = Rational::structure().polynomials();
    let p = Polynomial::from_coeffs(vec![1, 2]);
    for power in [2u32, 3] {
        let f = ring.nat_pow(&p, &power.into());
        let factors = ring.factor(&f);
        assert!(ring.equal(&ring.factorizations().expand(&factors), &f));
        assert_eq!(
            factors.unit(),
            Some(&Polynomial::constant(Rational::from(2u32.pow(power))))
        );
    }
}
