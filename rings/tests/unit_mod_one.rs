use algebraeon_rings::structure::*;
use algebraeon_structures::*;

use algebraeon_rings::num_theory::modulo::const_naive::Modulo;
#[test]
fn one_is_its_own_inverse_even_modulo_one() {
    let r = Modulo::<1>::structure();
    assert_eq!(r.try_reciprocal(&r.one()), Some(r.one()));
    let q = Integer::structure()
        .euclidean_quotient_ring(Integer::ONE)
        .unwrap();
    assert!(q.equal(&q.try_reciprocal(&q.one()).unwrap(), &q.one()));
    let s = Modulo::<2>::structure();
    assert!(s.try_reciprocal(&s.zero()).is_none());
    let t = Integer::structure()
        .euclidean_quotient_ring(Integer::from(2))
        .unwrap();
    assert!(t.try_reciprocal(&t.zero()).is_none());
}
