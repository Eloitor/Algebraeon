use algebraeon_rings::structure::*;
use algebraeon_structures::*;

#[test]
fn the_zero_ideal_contains_only_zero() {
    let i = Integer::structure().ideals();
    assert!(i.contains_ideal(&i.zero(), &i.zero()));
    assert!(!i.contains_ideal(&i.zero(), &i.one()));
    assert!(i.contains_element(&i.zero(), &Integer::ZERO));
    assert!(!i.contains_element(&i.zero(), &Integer::ONE));
    assert!(i.contains_ideal(&i.one(), &i.zero()));
}
