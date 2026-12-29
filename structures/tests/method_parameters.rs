use algebraeon_macros::signature_meta_trait;
use algebraeon_structures::*;
use std::sync::Arc;

#[signature_meta_trait]
pub trait Layout: SetSignature {
    fn width<T, const N: usize>(self: &Arc<Self>) -> usize {
        std::mem::size_of::<[T; N]>()
    }
    fn count<const N: usize>(self: Arc<Self>) -> usize {
        N
    }
}
impl Layout for PrimitiveI32CanonicalStructure {}
#[test]
fn forwards_non_inferable_parameters() {
    assert_eq!(i32::width::<u16, 3>(), 6);
    assert_eq!(i32::count::<4>(), 4);
}
