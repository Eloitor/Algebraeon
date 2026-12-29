use algebraeon_rings::matrix::Matrix;
use std::panic::catch_unwind;

#[test]
fn matrix_capacity() {
    let rows = usize::MAX / 2 + 1;
    assert!(catch_unwind(|| Matrix::full(rows, 2, &7u8)).is_err());
    assert!(catch_unwind(|| Matrix::construct(rows, 2, |_, _| 7u8)).is_err());
    assert_eq!(Matrix::full(rows, 0, &7u8).rows(), rows);
}
