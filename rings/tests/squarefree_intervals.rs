use algebraeon_rings::{isolated_algebraic::RealAlgebraic, polynomial::Polynomial};
use algebraeon_structures::{Integer, Rational};
#[test]
fn convert_squarefree_intervals_of_a_reducible_quadratic() {
    let p = Polynomial::<Integer>::from_coeffs(vec![-1, 0, 1]);
    let roots = p.all_real_roots_squarefree().to_real_roots();
    assert_eq!(
        roots,
        vec![
            RealAlgebraic::Rational(-Rational::ONE),
            RealAlgebraic::Rational(Rational::ONE)
        ]
    );
}
