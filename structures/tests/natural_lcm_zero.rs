use algebraeon_structures::*;

#[test]
fn zero_absorbs_lcm() {
    for x in [Natural::ZERO, Natural::TWO] {
        assert_eq!(lcm(x.clone(), Natural::ZERO), Natural::ZERO);
        assert_eq!(lcm(Natural::ZERO, x), Natural::ZERO);
    }
}
