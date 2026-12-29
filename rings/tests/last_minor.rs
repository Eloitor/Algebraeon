#![cfg(debug_assertions)]

use algebraeon_rings::matrix::*;
use algebraeon_structures::*;

#[test]
fn last_minor() {
    let gram = SymmetricMatrix::construct(2, |i, j| Integer::from(if i == j { 1 } else { 2 }));
    assert!(
        std::panic::catch_unwind(|| RealSymmetricInnerProduct::new(Integer::structure(), gram))
            .is_err()
    );
    let gram = SymmetricMatrix::construct(2, |i, j| Integer::from(if i == j { 2 } else { 1 }));
    RealSymmetricInnerProduct::new(Integer::structure(), gram);
}
