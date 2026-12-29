use algebraeon_structures::*;

#[test]
fn zero_residue() {
    for a in [Natural::ZERO, Natural::from(6u32)] {
        assert_eq!((&a).mod_inv(Natural::TWO), None);
        assert_eq!(a.mod_inv(Natural::TWO), None);
    }
    assert_eq!(Natural::ZERO.mod_inv(Natural::ONE), Some(Natural::ZERO));
    assert_eq!(
        Natural::from(3u32).mod_inv(Natural::TWO),
        Some(Natural::ONE)
    );
}
