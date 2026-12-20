//! The sandbox renderer.
//!
//! The renderer reads simulation state and never writes it, so nothing drawn
//! here can change a state hash. Three parts, one per visual system in the
//! implementation plan:
//!
//! - the 3D world pass (phase 2),
//! - [`assembly`]: parts animating into place in build order (phase 2),
//! - [`pixel`]: the pixel-art pass for the chemistry bench (version 1).
//!
//! [`scenes`] holds the saved frames the glass HUD is tested against.

pub mod assembly;
pub mod demo;
pub mod flight;
pub mod gpu;
pub mod interp;
pub mod pixel;
pub mod scenes;
pub mod world;
