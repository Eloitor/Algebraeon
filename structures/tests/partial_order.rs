use algebraeon_macros::CanonicalStructure;
use algebraeon_structures::*;

#[test]
fn partial_order() {
    #[derive(Debug, Clone, PartialEq, Eq, CanonicalStructure)]
    #[canonical_structure(eq, partial_ord)]
    struct Point(u8);

    impl PartialOrd for Point {
        fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
            (self == other).then_some(std::cmp::Ordering::Equal)
        }
    }

    let s = Point::structure();
    assert_eq!(s.partial_cmp(&Point(0), &Point(1)), None);
    assert_eq!(
        s.partial_cmp(&Point(1), &Point(1)),
        Some(std::cmp::Ordering::Equal)
    );
}
