#[test]
fn part_pool_prefix() {
    use algebraeon_sets::combinatorics::num_partitions_part_pool;
    let mut it = num_partitions_part_pool(64, vec![1, 1]);
    assert_eq!(it.next(), Some(vec![0; 64]));
    let mut second = vec![0; 64];
    second[63] = 1;
    assert_eq!(it.next(), Some(second));
    assert_eq!(
        num_partitions_part_pool(8, vec![2, 3, 3]).collect::<Vec<_>>(),
        vec![
            vec![0, 1, 1],
            vec![0, 1, 2],
            vec![0, 2, 1],
            vec![0, 2, 2],
            vec![0, 0, 0, 0]
        ]
    );
}
