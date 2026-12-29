use algebraeon_structures::*;

#[test]
#[should_panic(expected = "expected size must fit in usize")]
fn oversized_cardinality_does_not_match_an_empty_set() {
    let empty = i32::structure().const_size_finite_subset([]);
    assert_enumerated_ord_finite_set!(empty, usize::MAX as u128 + 1);
}
