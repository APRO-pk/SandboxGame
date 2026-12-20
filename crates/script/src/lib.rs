//! Text scripting and plug-ins, both sandboxed.
//!
//! - [`lang`]: a small Python-like language for flight computers. A script
//!   can only call the functions this crate gives it: there is no way to
//!   name a file, a socket or the clock. Each tick has a step budget and the
//!   whole script a memory budget.
//! - [`plugin`]: WebAssembly modules run in the `wasmi` interpreter with no
//!   imports at all, a fuel budget per call and a memory cap.

pub mod lang;
pub mod plugin;
