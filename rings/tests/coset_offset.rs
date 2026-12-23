use algebraeon_rings::structure::*;
use algebraeon_structures::*;

use algebraeon_rings::{
    linear::finitely_free_module::RingToFinitelyFreeModuleSignature, matrix::Matrix,
};
use algebraeon_sets::sets::EnumeratedFiniteSetStructure;
#[test]
fn distinguish_residue_classes() {
    let m = Integer::structure().free_module(EnumeratedFiniteSetStructure::new(1));
    let s = Matrix::<Integer>::from_row(vec![2]).row_span();
    let class = |n: i32| m.submodules().coset(&s, &vec![Integer::from(n)]);
    let c = m.cosets();
    assert!(!c.equal(&class(0), &class(1)));
    assert!(c.equal(&class(1), &class(3)));
    assert_eq!(
        c.equal(&class(0), &class(1)),
        c.equal_slow(&class(0), &class(1))
    );
}
