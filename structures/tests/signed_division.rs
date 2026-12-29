use algebraeon_structures::*;

#[test]
fn quotient_and_remainder_reconstruct_dividend() {
    for a in -8..=8 {
        for b in [-3, -2, -1, 1, 2, 3] {
            let (a, b) = (Integer::from(a), Integer::from(b));
            let (q, r) = (&a).div_mod(&b);
            assert_eq!(&a / &b, q);
            assert_eq!(&a / b.clone(), q);
            assert_eq!(a.clone() / &b, q);
            assert_eq!(a.clone() / b.clone(), q);
            assert_eq!(&a % &b, r);
            assert_eq!((&a / &b) * &b + (&a % &b), a);
        }
    }
}
