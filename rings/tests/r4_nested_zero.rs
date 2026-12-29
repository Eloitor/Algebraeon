use algebraeon_rings::{polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn zero_over_multivariate_coefficients_has_no_unit() {
    let ring = Integer::structure()
        .multivariable_polynomials()
        .polynomials();
    for f in [
        ring.zero(),
        Polynomial::constant(MultiPolynomial::constant(Integer::ZERO)),
    ] {
        assert!(
            ring.factor_by_yuns_and_kroneckers_inductively(
                Polynomial::factor,
                MultiPolynomial::factor,
                &f
            )
            .is_zero()
        );
    }
}
