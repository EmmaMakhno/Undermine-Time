//! Values that the prototype reads from `spec/params.toml` (copied by `main.rs` at start, so
//! that the library needs no file access). Values the specification lacks are marked.
#[derive(Clone, Copy)]
pub struct Params {
    /// `unit.route.node_max`: the largest count of places one route search closes.
    pub node_max: u32,
    /// `unit.route.estimate_weight_percent`.
    pub estimate_weight_percent: u32,
    /// `sim.slow_update.interval`: ticks per water update.
    pub slow_update_interval: u32,
    /// `terrain.level.count` (15 levels, -7 to +7).
    pub levels: u32,
}
