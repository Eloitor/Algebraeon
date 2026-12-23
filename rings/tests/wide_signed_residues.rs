use algebraeon_rings::num_theory::modulo::const_naive::Modulo;
use algebraeon_rings::structure::*;

#[test]
fn modulus_above_isize_max() {
    type R = Modulo<{ usize::MAX }>;
    assert_eq!(R::from(1isize), R::from(1usize));
    assert_eq!(R::from(-1i32), R::from(usize::MAX - 1));
    assert_eq!(R::from(isize::MIN), R::from(usize::MAX / 2));
    assert_eq!(
        R::from(2usize).try_reciprocal(),
        Some(R::from(usize::MAX / 2 + 1))
    );
}
