use algebraeon_structures::*;

#[test]
fn round_subnormals_once() {
    let u = Rational::try_from(f64::from_bits(1)).unwrap();
    let v = Rational::try_from(f32::from_bits(1)).unwrap();
    for (n, bits) in [(1, 0), (2, 0), (3, 1), (4, 1), (6, 2), (7, 2)] {
        let k = Rational::from(n) / Rational::from(4);
        assert_eq!(f64::from(&u * &k).to_bits(), bits);
        assert_eq!(f32::from(&v * &k).to_bits(), bits as u32);
        assert_eq!(
            f64::from(-(&u * &k)).to_bits(),
            (-f64::from_bits(bits)).to_bits()
        );
    }
}
