use algebraeon_rings::matrix::{SymmetricMatrix, SymmetricMatrixStructure};
use algebraeon_sets::sets::EnumeratedFiniteSetStructure;
use algebraeon_structures::SetSignature;

#[test]
fn symmetric_entries() {
    let s = SymmetricMatrixStructure::new(EnumeratedFiniteSetStructure::new(2));
    let mut a = SymmetricMatrix::construct(2, |i, j| i + j);
    assert!(!s.is_element(&a));
    a.set(1, 1, 0).unwrap();
    assert!(s.is_element(&a));
    a.set(0, 1, 2).unwrap();
    assert!(!s.is_element(&a));
}
