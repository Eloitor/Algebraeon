use algebraeon_macros::signature_meta_trait;
use algebraeon_structures::*;
use std::sync::Arc;

#[signature_meta_trait]
pub trait Tagged: SetSignature {
    #[algebraeon_macros::skip_meta]
    fn tag(self: &Arc<Self>) -> &Self {
        self
    }
    fn value(self: &Arc<Self>) -> usize {
        42
    }
}
impl Tagged for PrimitiveI32CanonicalStructure {}
#[test]
fn skips_a_borrow_from_the_signature() {
    assert_eq!(i32::value(), 42);
    assert_eq!(i32::structure().tag(), i32::structure().as_ref());
}
