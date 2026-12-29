use algebraeon_rings::structure::*;
use algebraeon_structures::*;

#[test]
fn factored_equality_agrees_with_expansion() {
    let fs = Integer::structure().factorizations();
    let values: Vec<Factored<Integer, Natural>> =
        (-6..=6).map(|i| Integer::from(i).factor()).collect();
    for a in &values {
        for b in &values {
            assert_eq!(fs.equal(a, b), fs.expand(a) == fs.expand(b));
        }
    }
    let a = fs.mul(&Integer::from(2).factor(), &Integer::from(3).factor());
    let b = fs.mul(&Integer::from(3).factor(), &Integer::from(2).factor());
    assert!(fs.equal(&a, &b));
}
