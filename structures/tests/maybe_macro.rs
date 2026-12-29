use algebraeon_structures::*;

trait LabelSignature: SetSignature {}
make_maybe_trait!(Label);
impl LabelSignature for PrimitiveI32CanonicalStructure {}
impl MaybeLabelSignature for PrimitiveI32CanonicalStructure {
    type LabelStructure = Self;
    fn label_structure(&self) -> Result<Self, ()> {
        Ok(self.clone())
    }
}
#[test]
fn no_caller_import_of_paste() {
    assert!(i32::structure().label_structure().is_ok());
}
