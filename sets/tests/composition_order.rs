use algebraeon_sets::sets::*;
use algebraeon_structures::*;

#[test]
fn compose_in_list_order() {
    type P = FinitelySupportedPermutation<i32>;
    let a = P::new_cycle(vec![0, 1]).unwrap();
    let b = P::new_cycle(vec![1, 2]).unwrap();
    let g = P::structure();
    assert_ne!(a.compose(&b), b.compose(&a));
    assert_eq!(g.compose_list(vec![&a, &b]), a.compose(&b));
    assert_eq!(g.compose_list(vec![&a, &b, &a]), a.compose(&b).compose(&a));
}
