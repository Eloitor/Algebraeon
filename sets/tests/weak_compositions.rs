use algebraeon_sets::combinatorics::*;

#[test]
fn weak_compositions() {
    let mut it = compositions_sized_zero(usize::MAX, 2);
    assert_eq!(it.next(), Some(vec![0, usize::MAX]));
    assert_eq!(it.next(), Some(vec![1, usize::MAX - 1]));
    for n in 0..6 {
        for k in 0..6 {
            let shifted = compositions_sized(n + k, k)
                .map(|v| v.into_iter().map(|x| x - 1).collect::<Vec<_>>());
            assert!(compositions_sized_zero(n, k).eq(shifted));
        }
    }
}
