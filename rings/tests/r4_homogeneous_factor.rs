use algebraeon_rings::{polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn dehomogenization_keeps_common_variable_factors() {
    let ring = Integer::structure().multivariable_polynomials();
    let x = ring.var(Variable::new("x"));
    let y = ring.var(Variable::new("y"));
    let cube = ring.nat_pow(&x, &3u32.into());
    assert_eq!(
        ring.factor(&cube).powers().unwrap(),
        &vec![(x.clone(), 3u32.into())]
    );
    let f = ring.mul(&cube, &y);
    let factors = ring.factor(&f);
    assert_eq!(factors.powers().unwrap().len(), 2);
    assert!(ring.equal(&ring.factorizations().expand(&factors), &f));
}
