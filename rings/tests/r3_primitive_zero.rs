use algebraeon_rings::{polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn zero_does_not_require_a_primitive_factor() {
    let r = Integer::structure().polynomials();
    let factors = r.factorize_by_primitive_factorize(r.zero(), Integer::factor, &|_| {
        panic!("zero has no primitive part")
    });
    assert!(factors.is_zero());
}
