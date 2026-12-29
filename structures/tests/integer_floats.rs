use algebraeon_structures::*;

#[test]
fn integer_floats() {
    let big = Integer::from(Natural::power_of_2(1023));
    assert_eq!(Into::<f64>::into(&big), 2f64.powi(1023));
    assert_eq!(Into::<f64>::into(-big), -2f64.powi(1023));

    // Just above halfway between consecutive floats.
    let a = (1u128 << 118) + (1u128 << 65) + 1;
    let b = (1u64 << 54) + (1u64 << 30) + 1;
    assert_eq!(Into::<f64>::into(Integer::from(a)), a as f64);
    assert_eq!(Into::<f32>::into(Integer::from(b)), b as f32);
}
