use algebraeon_geometry::ambient_space::AffineSpace;
use algebraeon_structures::*;

#[test]
fn reject_foreign_vertices() {
    let a = AffineSpace::new_linear(Rational::structure(), 1);
    let b = AffineSpace::new_linear(Rational::structure(), 1);
    assert!(a.simplex(vec![b.vector([0])]).is_err());
    assert!(a.simplex(vec![a.vector([0]), a.vector([1])]).is_ok());
}
