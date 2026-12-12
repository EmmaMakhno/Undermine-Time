//! Tests of the hexagonal cells of the map that `crates/sim` implements (system `W-TERRAIN` of
//! `spec/W1-terrain.md`): the neighbouring positions and the neighbouring cells of a cell
//! (W-TERRAIN.020, W-TERRAIN.021), the cells outside the map (W-TERRAIN.019) and the map whose
//! odd rows are one cell shorter (W-TERRAIN.005, W-TERRAIN.024), in cases 27, 28 and 30. Each test
//! reads its expected numbers from the rule file and names its case. The rules of the terrain
//! that have no code yet (the prisms, the axial coordinates, the squared centre distance, the
//! radius, and the rule W-TERRAIN.024 itself) and the parts of the cases that read them are left
//! out. The walk of the cells of a map with shorter odd rows (F-STATE.009) is tested with the
//! tests of the state store, in `tests/state/walks.rs`. Task HX-26.

mod geometry;
mod support;
