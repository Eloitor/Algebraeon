use algebraeon_structures::{MetaType, SetToConstSizeFiniteSubsetByOrdSignature};
#[test]
fn no_wildcard_imports() {
    let set = i32::structure().const_size_finite_subset([1, 2]);
    algebraeon_structures::assert_enumerated_ord_finite_set!(set, 2);
}
