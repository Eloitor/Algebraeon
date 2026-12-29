use algebraeon_rings::linear::ordered_set_free_module::FreeModuleOverOrderedSetStructure as Sparse;
use algebraeon_sets::sets::EnumeratedFiniteSetStructure as Basis;
use algebraeon_structures::*;

#[test]
fn sparse_index() {
    let m = Sparse::new(Basis::new(2), Integer::structure());
    assert!(!m.is_element(&vec![(2, Integer::ONE)]));
    assert!(m.is_element(&vec![(1, Integer::ONE)]));
    assert!(!m.is_element(&vec![(1, Integer::ZERO)]));
    assert!(m.is_element(&vec![]));
}
