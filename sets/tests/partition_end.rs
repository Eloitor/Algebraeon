use algebraeon_sets::combinatorics::*;

#[test]
fn partition_end() {
    let mut it = num_partitions_sized(usize::MAX, 1);
    assert_eq!(it.next(), Some(vec![usize::MAX]));
    assert_eq!(it.next(), None);
    assert_eq!(num_partitions_sized(0, 1).next(), None);
}
