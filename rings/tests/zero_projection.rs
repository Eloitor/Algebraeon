use algebraeon_rings::matrix::*;
use algebraeon_structures::*;

#[test]
fn zero_projection() {
    let a = Matrix::<Rational>::from_col(vec![0, 1]);
    let dot = StandardInnerProduct::new(Rational::structure());
    assert!(a.clone().gram_schmidt_row_orthogonalization(&dot) == a);
    let a = Matrix::<Rational>::from_rows(vec![vec![1, 2, 1], vec![0, 0, 1]]);
    let q = a.gram_schmidt_col_orthogonalization(&dot);
    assert_eq!(q, Matrix::from_rows(vec![vec![1, 0, 0], vec![0, 0, 1]]));
}
