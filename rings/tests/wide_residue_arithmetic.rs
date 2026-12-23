use algebraeon_rings::num_theory::modulo::const_naive::Modulo;
use algebraeon_rings::structure::*;

#[test]
fn full_width_sum_and_product() {
    type R = Modulo<{ usize::MAX }>;
    let x = R::from(usize::MAX - 1);
    assert_eq!(R::add(&x, &R::from(2usize)), R::from(1usize));
    assert_eq!(R::mul(&x, &x), R::from(1usize));
    assert_eq!(R::add(&x, &x), R::from(usize::MAX - 2));
}
