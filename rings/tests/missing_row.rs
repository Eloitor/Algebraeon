use algebraeon_rings::matrix::Matrix;
use std::panic::catch_unwind;

#[test]
fn missing_row() {
    let a = Matrix::full(1, 0, &0);
    assert!(catch_unwind(|| a.get_row_submatrix(1)).is_err());
    assert!(catch_unwind(|| a.transpose_ref().get_col_submatrix(1)).is_err());
    assert_eq!(a.get_row_submatrix(0).cols(), 0);
    assert_eq!(a.submatrix(vec![], vec![]).rows(), 0);
}
