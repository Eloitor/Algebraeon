use algebraeon_rings::structure::*;
use algebraeon_structures::*;

#[test]
fn factored_gcd_agrees_with_euclidean_gcd() {
    let z = Integer::structure();
    for x in -15..=15 {
        for y in -15..=15 {
            let (a, b) = (Integer::from(x), Integer::from(y));
            assert_eq!(z.gcd_by_factor(&a, &b), z.gcd(&a, &b), "gcd({a}, {b})");
        }
    }
}
