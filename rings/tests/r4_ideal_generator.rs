use algebraeon_rings::{algebraic_number_field::*, polynomial::*, structure::*};
use algebraeon_structures::*;

#[test]
fn second_generator_completes_the_ideal() {
    let order = Rational::structure().ring_of_integers();
    let ideals = order.ideals();
    let a = order.from_int(2);
    let b = ideals.ideal_other_generator(&a, &ideals.one());
    assert!(ideals.is_unit(&ideals.generated_ideal(vec![a, b])));
    let field = Polynomial::<Rational>::from_coeffs(vec![1, 0, 1])
        .algebraic_number_field()
        .unwrap();
    let order = field.ring_of_integers();
    let ideals = order.ideals();
    let a = order.from_int(30);
    let ideal = ideals.generated_ideal(vec![order.from_int(6), vec![3.into(), 3.into()]]);
    let b = ideals.ideal_other_generator(&a, &ideal);
    assert!(ideals.equal(&ideal, &ideals.generated_ideal(vec![a, b])));
}
