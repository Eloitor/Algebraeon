use algebraeon_structures::*;

#[test]
fn size_agrees_with_dynamic_subset() {
    let a = ConstSizeFiniteSubsetByOrd { elems: [2i32, 5] };
    assert_eq!(a.size(), FiniteSubsetByOrd::from(a).size());
    assert_eq!(ConstSizeFiniteSubsetByOrd::<0, i32> { elems: [] }.size(), 0);
}
