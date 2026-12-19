//! Build-order assembly animation (animate-3d-construction skill). Built in phase 2.
//!
//! Rules this module will follow:
//!
//! - Stage order comes from the craft's attachment tree: the part that holds
//!   up the next one arrives first (a rocket from the engine upwards).
//! - Each part settles in its own local frame. Its saved transform is the
//!   source of truth; the animation only adds an offset that reaches zero.
//! - One normalised build clock, 0 to 1, drives every stage. Seeking to a
//!   time gives exactly the picture that playing to it gives.
//! - Placement sounds fire only when the clock crosses a mark going forwards.
//!   Scaffolding and dust are removed when the build ends or is cancelled.
//! - On a part swap, the old part stays until the new one is seated.
//! - Reduced motion jumps to the final frame.
//! - The final frame must match a normally loaded craft, including shadows
//!   and picking. This is a CI test from phase 2.
