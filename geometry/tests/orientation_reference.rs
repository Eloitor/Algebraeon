use algebraeon_geometry::ambient_space::AffineSpace;
use algebraeon_structures::{MetaType, Rational};

use algebraeon_geometry::oriented_simplex::OrientedSimplex;

#[test]
fn reject_invalid_orientation_data_without_panicking() {
    let a = AffineSpace::new_linear(Rational::structure(), 1);
    let b = AffineSpace::new_linear(Rational::structure(), 1);
    assert!(
        OrientedSimplex::new_with_positive_point(&a, vec![a.vector([0])], &b.vector([1])).is_err()
    );
    assert!(
        OrientedSimplex::new_with_negative_point(&a, vec![b.vector([0])], &a.vector([1])).is_err()
    );
    assert!(
        OrientedSimplex::new_with_positive_point(&a, vec![a.vector([0])], &a.vector([1])).is_ok()
    );
}
