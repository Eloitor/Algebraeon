use algebraeon_macros::signature_meta_trait;
use algebraeon_structures::*;
use std::sync::Arc;

#[signature_meta_trait]
pub trait Scale<'a, T: 'a = i32>: SetSignature {
    fn factor(self: &Arc<Self>, x: &'a T) -> &'a T {
        x
    }
}
impl<'a> Scale<'a> for PrimitiveI32CanonicalStructure {}
#[test]
fn forwards_lifetime_and_default_type() {
    assert_eq!(*i32::factor(&7), 7);
}
