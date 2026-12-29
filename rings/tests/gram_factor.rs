use algebraeon_rings::matrix::*;
use algebraeon_structures::*;

#[test]
fn gram_factor() {
    let a = Matrix::<Rational>::from_rows(vec![vec![1, 0], vec![2, 1]]);
    let dot = StandardInnerProduct::new(Rational::structure());
    let (l, q) = a.clone().gram_schmidt_row_orthogonalization_algorithm(&dot);
    assert!(Matrix::mul(&l, &q).unwrap() == a);
    assert_eq!(q, Matrix::ident(2));
    let a = Matrix::<Rational>::from_rows(vec![vec![1, 3, 4], vec![0, 2, 1], vec![0, 0, 1]]);
    let (q, r) = a.clone().gram_schmidt_col_orthogonalization_algorithm(&dot);
    assert_eq!(Matrix::mul(&q, &r).unwrap(), a);
    assert_eq!(q, Matrix::diag(&[1, 2, 1]));
}
