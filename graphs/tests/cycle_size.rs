use algebraeon_graphs::examples::{DirectedCycleGraph, UndirectedCycleGraph};
use algebraeon_sets::sets::EnumeratedFiniteSetStructure;

#[test]
fn cycle_size() {
    for size in [3, 4, 5] {
        let v = EnumeratedFiniteSetStructure::new(size);
        assert_eq!(DirectedCycleGraph::new(v.clone(), 4).is_ok(), size == 4);
        assert_eq!(UndirectedCycleGraph::new(v, 4).is_ok(), size == 4);
    }
}
