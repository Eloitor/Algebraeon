use algebraeon_rings::matrix::Matrix;
use algebraeon_structures::{Integer, MetaType};
use std::panic::catch_unwind;

#[test]
fn joined_height() {
    let a = Matrix::<Integer>::zero(usize::MAX, 0);
    let b = Matrix::<Integer>::zero(1, 0);
    assert!(catch_unwind(|| Matrix::join_rows(0, vec![&a, &b])).is_err());
    assert!(
        catch_unwind(|| Matrix::join_cols(0, vec![a.transpose_ref(), b.transpose_ref()])).is_err()
    );
    assert!(catch_unwind(|| Matrix::<Integer>::structure().join_diag(vec![&a, &b])).is_err());
    assert_eq!(Matrix::join_rows(0, vec![a]).rows(), usize::MAX);
}
