use algebraeon_rings::matrix::*;
use algebraeon_sets::sets::EnumeratedFiniteSetStructure as Basis;
use algebraeon_structures::*;

#[test]
fn matrix_entries() {
    let matrices = MatrixStructure::new(Basis::new(2));
    let a = Matrix::<usize>::from_row(vec![0usize, 2]);
    assert!(!matrices.is_element(&a));
    assert!(matrices.is_element(&Matrix::from_row(vec![0usize, 1])));
    assert!(!matrices.is_element(&a.transpose()));
    assert!(matrices.is_element(&Matrix::full(3, 0, &5)));
}
