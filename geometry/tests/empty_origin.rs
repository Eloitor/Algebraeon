use algebraeon_geometry::ambient_space::AffineSpace;
use algebraeon_structures::*;

#[test]
fn origin_requires_a_point() {
    assert!(
        AffineSpace::new_empty(Rational::structure())
            .origin()
            .is_none()
    );
    assert!(
        AffineSpace::new_linear(Rational::structure(), 0)
            .origin()
            .is_some()
    );
}
