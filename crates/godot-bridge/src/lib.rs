//! The bridge between the Godot project and a match server (GDD §19.3, §19.6): the library that
//! Godot loads through godot-rust. Godot finds it through the file
//! `godot/undermine_time.gdextension` and calls the entry function that `#[gdextension]`
//! defines. The classes `MatchBridge` and `MatchView` (N-BRIDGE.001) are built by task PP1-14.

use godot::prelude::*;

/// The extension library that Godot loads.
struct UndermineTime;

#[gdextension]
unsafe impl ExtensionLibrary for UndermineTime {}
