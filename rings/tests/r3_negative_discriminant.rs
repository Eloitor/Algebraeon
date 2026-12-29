use algebraeon_rings::{algebraic_number_field::*, structure::*};

#[test]
fn reject_nonmaximal_imaginary_quadratic_order() {
    let k = QuadraticNumberFieldStructure::new((-1).into()).unwrap();
    let i = k.generator();
    let basis = vec![k.one(), k.add(&i, &i)];
    assert!(k.order(basis.clone()).is_ok());
    assert!(OrderWithBasis::new_maximal(k.clone(), basis).is_err());
    assert!(OrderWithBasis::new_maximal(k.clone(), vec![k.one(), i]).is_ok());
}
