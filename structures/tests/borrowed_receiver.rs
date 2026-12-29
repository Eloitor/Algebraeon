use algebraeon_macros::signature_meta_trait;
use algebraeon_structures::*;

#[signature_meta_trait]
pub trait MySignature: SetSignature {
    fn special_element(&self) -> Self::Elem;
}

impl MySignature for PrimitiveI32CanonicalStructure {
    fn special_element(&self) -> i32 {
        7
    }
}

#[test]
fn borrowed_receiver() {
    assert_eq!(i32::special_element(), 7);
}
