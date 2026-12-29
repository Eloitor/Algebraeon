use algebraeon_rings::{num_theory::modulo::const_naive::Modulo, polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn only_constant_moduli_collapse_the_coefficient_field() {
    let r = Modulo::<5>::structure().polynomials();
    let q = r.euclidean_quotient_ring(r.one()).unwrap();
    assert!(q.is_zero(&q.one()));
    assert_eq!(q.characteristic(), Natural::ONE);
    let r2 = r.euclidean_quotient_ring(r.var()).unwrap();
    assert_eq!(r2.characteristic(), Natural::from(5u32));
}
