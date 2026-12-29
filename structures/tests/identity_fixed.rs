use algebraeon_structures::*;

use std::sync::Arc;
#[test]
fn identity_fixes_every_point() {
    let id = Arc::new(IdentityMorphism::new(i32::structure()));
    for x in [-1, 0, 1] {
        assert!(id.is_fixed_point(x));
    }
}
