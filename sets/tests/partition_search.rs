use algebraeon_sets::combinatorics::*;

#[test]
fn partition_search() {
    let mut it = num_partitions_sized_predicated(100_000, 2, |x| x == 50_000);
    assert_eq!(it.next(), Some(vec![50_000, 50_000]));
    assert_eq!(it.next(), None);
    assert_eq!(num_partitions_sized(100_000, 2).count(), 50_000);
}
