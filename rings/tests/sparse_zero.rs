use algebraeon_rings::linear::ordered_set_free_module::FreeModuleOverOrderedSetStructure as Sparse;
use algebraeon_rings::structure::*;
use algebraeon_structures::*;

#[test]
fn sparse_zero() {
    let m = Sparse::new(Natural::structure(), Integer::structure());
    let z = m.zero();
    assert!(m.add(&z, &z) == z);
    assert_eq!(m.collapse_terms(vec![]), z);
    let v = vec![(Natural::ONE, Integer::ONE)];
    assert_eq!(m.add(&v, &z), v);
    assert_eq!(m.add(&v, &m.neg(&v)), z);
}
