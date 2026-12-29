use algebraeon_rings::{algebraic_number_field::*, structure::*};
use algebraeon_structures::*;

#[test]
fn quadratic_reciprocals_multiply_to_one() {
    for d in [-3, -1, 2, 5] {
        let k = QuadraticNumberFieldStructure::new(d.into()).unwrap();
        assert!(k.try_reciprocal(&k.zero()).is_none());
        for a in [k.generator(), k.add(&k.one(), &k.generator())] {
            let inverse = k.try_reciprocal(&a).unwrap();
            assert!(k.equal(&k.mul(&a, &inverse), &k.one()));
            assert!(k.equal(&k.try_divide(&a, &a).unwrap(), &k.one()));
        }
    }
    let k = QuadraticNumberFieldStructure::new(2.into()).unwrap();
    assert!(k.roi().is_unit(&k.add(&k.one(), &k.generator())));
}
