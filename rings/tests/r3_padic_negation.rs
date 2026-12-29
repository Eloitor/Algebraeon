use algebraeon_rings::{
    isolated_algebraic::PAdicAlgebraicStructure, polynomial::Polynomial, structure::*,
};
use algebraeon_structures::*;

#[test]
fn negated_cubic_root_matches_the_opposite_root() {
    let k = PAdicAlgebraicStructure::new(5u32.into());
    let f = Polynomial::<Integer>::from_coeffs(vec![-2, 0, 0, 1]);
    let g = Polynomial::<Integer>::from_coeffs(vec![2, 0, 0, 1]);
    let a = f.all_padic_roots(k.p()).pop().unwrap();
    let b = g.all_padic_roots(k.p()).pop().unwrap();
    assert!(k.equal(&k.neg(&a), &b));
    assert!(k.equal(&k.neg(&b), &a));
}
