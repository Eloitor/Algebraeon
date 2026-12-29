use algebraeon_structures::*;

use algebraeon_graphs::{examples::CompleteDirectedGraph, structure::*};
use algebraeon_sets::sets::EnumeratedFiniteSetStructure;

#[test]
fn edge_set_matches_adjacency() {
    type G = CompleteDirectedGraph<EnumeratedFiniteSetStructure>;
    let v = EnumeratedFiniteSetStructure::new(3);
    let g = G::new(v.clone());
    let edges = <G as GraphWithEdgesSignature>::Edges::new(v);
    for a in 0..=3 {
        for b in 0..=3 {
            let adjacent = g.has_directed_edge(&a, &b).is_ok();
            assert_eq!(edges.is_element(&(a, b)), adjacent);
            assert_eq!(edges.new_pair(a, b).is_ok(), adjacent);
            if adjacent {
                let _ = g.endpoints(&(a, b));
            }
        }
    }
    assert!(!edges.equal(&(0, 1), &(1, 0)));
}
