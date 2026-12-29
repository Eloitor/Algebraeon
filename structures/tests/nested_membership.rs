use algebraeon_structures::*;

#[test]
fn nested_membership() {
    let outer = i32::structure().finite_subset(vec![1, 2]);
    let inner = outer.clone().finite_subset(vec![1]);
    let fixed = outer.const_size_finite_subset([1]);
    for x in [1, 2, 3] {
        assert_eq!(inner.is_element(&x), x == 1);
        assert_eq!(fixed.is_element(&x), x == 1);
    }
}
