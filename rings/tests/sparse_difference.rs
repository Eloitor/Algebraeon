use algebraeon_rings::linear::ordered_set_free_module::FreeModuleOverOrderedSetStructure as Sparse;
use algebraeon_rings::structure::*;
use algebraeon_structures::*;

#[test]
fn sparse_difference() {
    let m = Sparse::new(Natural::structure(), Natural::structure());
    let a = vec![(Natural::ONE, Natural::TWO)];
    let b = vec![(Natural::ONE, Natural::ONE)];
    assert!(m.try_sub(&a, &b) == Some(b.clone()));
    assert_eq!(m.try_sub(&b, &a), None);
    assert_eq!(m.try_sub(&a, &a), Some(vec![]));
    assert_eq!(m.try_sub(&vec![], &b), None);
    let m = Sparse::new(Natural::structure(), Integer::structure());
    let a = vec![(Natural::ONE, Integer::ONE)];
    let b = vec![(Natural::ZERO, Integer::ONE)];
    assert_eq!(
        m.try_sub(&a, &b),
        Some(vec![
            (Natural::ZERO, -Integer::ONE),
            (Natural::ONE, Integer::ONE)
        ])
    );
}
