use algebraeon_structures::*;

use algebraeon_macros::CanonicalStructure;
#[derive(Clone, Debug, CanonicalStructure)]
struct r#Value;
#[test]
fn raw_identifier() {
    assert!(r#Value::structure().is_element(&r#Value));
}
