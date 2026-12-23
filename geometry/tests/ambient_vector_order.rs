use algebraeon_geometry::ambient_space::AffineSpace;
use algebraeon_structures::*;

#[test]
fn order_respects_space_identity() {
    let a = AffineSpace::new_linear(Rational::structure(), 1);
    let b = AffineSpace::new_linear(Rational::structure(), 1);
    let x = a.vector([0]);
    let y = b.vector([0]);
    assert_ne!(x, y);
    assert!(!x.cmp(&y).is_eq());
    assert_eq!(x.cmp(&y), y.cmp(&x).reverse());
    assert!(x < a.vector([1]));
    assert_eq!(x.cmp(&a.clone().vector([0])), std::cmp::Ordering::Equal);
}
