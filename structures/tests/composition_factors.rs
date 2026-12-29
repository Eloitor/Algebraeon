use algebraeon_structures::*;

use std::sync::Arc;
#[test]
fn factor_images() {
    let id = Arc::new(IdentityMorphism::new(i32::structure()));
    let pair = CompositionMorphism::new(id.clone(), id);
    assert_eq!(
        pair.b_to_c().image(&pair.a_to_b().image(&7)),
        pair.image(&7)
    );
}
