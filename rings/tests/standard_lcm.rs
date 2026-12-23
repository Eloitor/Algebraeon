use algebraeon_rings::structure::*;
use algebraeon_structures::*;

#[test]
fn integer_lcm_is_nonnegative() {
    for x in [-6, 6] {
        for y in [-4, 4] {
            let (a, b) = (Integer::from(x), Integer::from(y));
            assert_eq!(Integer::structure().lcm(&a, &b), Integer::from(12));
            assert_eq!(Integer::lcm_by_factor(&a, &b), Some(Integer::from(12)));
        }
    }
}
