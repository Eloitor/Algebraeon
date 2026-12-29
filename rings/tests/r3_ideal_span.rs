use algebraeon_rings::{algebraic_number_field::*, structure::*};
use algebraeon_structures::*;

#[test]
fn rank_zero_spans_give_the_zero_ideal() {
    let r = Rational::structure().order(vec![Rational::ONE]).unwrap();
    let ideals = r.ideals();
    for span in [vec![], vec![r.zero()]] {
        let ideal = ideals.from_integer_span(span);
        assert!(ideals.is_zero(&ideal));
        assert_eq!(ideals.norm(&ideal), Natural::ZERO);
    }
    let ideal = ideals.from_integer_span(vec![r.one()]);
    assert!(ideals.equal(&ideal, &ideals.one()));
}
