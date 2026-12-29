#[test]
fn weak_partition() {
    use algebraeon_sets::combinatorics::*;
    let mut it = num_partitions_sized_zero(usize::MAX, 3);
    assert_eq!(it.next(), Some(vec![0, 0, usize::MAX]));
    assert_eq!(it.next(), Some(vec![0, 1, usize::MAX - 1]));
    for n in 0..=10 {
        for k in 0..=6 {
            let reference = || {
                num_partitions_sized(n + k, k)
                    .map(|p| p.into_iter().map(|x| x - 1).collect::<Vec<_>>())
            };
            assert!(num_partitions_sized_zero(n, k).eq(reference()));
            assert!(
                num_partitions_sized_zero_predicated(n, k, |x| x % 2 == 1)
                    .eq(reference().filter(|p| p.iter().all(|x| x % 2 == 1)))
            );
        }
    }
}
