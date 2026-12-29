use algebraeon_sets::sets::*;
use algebraeon_structures::*;

#[test]
fn relabel_support() {
    let s = i32::structure().finitely_supported_permutations();
    let p = s.new_cycle(vec![1, 2, 3]).unwrap();
    let q = s.map(p, |x| -x);
    assert!(s.is_element(&q));
    for (x, y) in [(-1, -2), (-2, -3), (-3, -1), (0, 0)] {
        assert_eq!(s.image(&q, &x), y);
        assert_eq!(s.preimage(&q, &y), x);
    }
}
