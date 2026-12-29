use algebraeon_structures::Integer;

#[test]
fn round_the_whole_integer_once_at_target_precision() {
    for exponent in 54..128 {
        for precision in [24, 53] {
            let midpoint = (1_u128 << exponent) + (1_u128 << (exponent - precision));
            for n in [midpoint - 1, midpoint, midpoint + 1] {
                let x = Integer::from(n);
                let double: f64 = (&x).into();
                let single: f32 = (&x).into();
                assert_eq!(double, n as f64);
                assert_eq!(single, n as f32);
                let neg_double: f64 = (-&x).into();
                let neg_single: f32 = (-x).into();
                assert_eq!(neg_double, -(n as f64));
                assert_eq!(neg_single, -(n as f32));
            }
        }
    }
    let power = (0..1023).fold(Integer::ONE, |x, _| &x + &x);
    let exact: f64 = (&power).into();
    assert_eq!(exact, 2.0_f64.powi(1023));
    let overflow: f64 = (&power + &power).into();
    assert_eq!(overflow, f64::INFINITY);
}
