use algebraeon_structures::*;

#[test]
fn signed_conversion() {
    let boundary = i128::from(i64::MIN);
    for n in [i128::MIN, boundary - 1, boundary, -1, 0, 1, i128::MAX] {
        let x = Integer::from(n);
        assert_eq!(TryInto::<i128>::try_into(&x), Ok(n));
        assert_eq!(TryInto::<i128>::try_into(x), Ok(n));
    }
    assert!(TryInto::<i128>::try_into(Integer::from(i128::MIN) - Integer::ONE).is_err());
    assert!(TryInto::<i128>::try_into(Integer::from(i128::MAX) + Integer::ONE).is_err());
}
