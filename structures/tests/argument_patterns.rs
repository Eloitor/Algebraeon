use algebraeon_macros::signature_meta_trait;
use algebraeon_structures::*;
use std::sync::Arc;

#[signature_meta_trait]
trait PairSum: SetSignature {
    fn sum_pair(self: &Arc<Self>, (a, b): (i32, i32), _: u8) -> i32 {
        a + b
    }
    fn ignored(self: &Arc<Self>, _: &Self::Elem) -> bool {
        true
    }
}
impl PairSum for PrimitiveI32CanonicalStructure {}
#[test]
fn forwards_patterns() {
    assert_eq!(i32::sum_pair((2, 5), 0), 7);
    assert!(7i32.ignored());
}
