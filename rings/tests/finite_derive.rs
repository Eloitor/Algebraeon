use algebraeon_macros::CanonicalStructure;
use algebraeon_structures::*;
use cantor::Finite;

#[test]
fn finite_derive() {
    #[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Finite, CanonicalStructure)]
    #[canonical_structure(finite)]
    enum Bit {
        Zero,
        One,
    }

    assert_eq!(
        Bit::structure().list_all_elements(),
        vec![Bit::Zero, Bit::One]
    );
}
