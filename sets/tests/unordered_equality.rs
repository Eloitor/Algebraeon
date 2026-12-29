use algebraeon_sets::sets::*;
use algebraeon_structures::*;

#[test]
fn unordered_equality() {
    let pairs = UnorderedPairs::new(EnumeratedFiniteSetStructure::new(3));
    let a = pairs.new_pair(&0, &1).unwrap();
    let b = pairs.new_pair(&1, &0).unwrap();
    assert!(pairs.equal(&a, &b));
    assert_eq!(a, b);
    let c = pairs.new_pair(&0, &2).unwrap();
    assert_eq!(std::collections::HashSet::from([a, b, c]).len(), 2);
}
