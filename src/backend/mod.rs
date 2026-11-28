//! The platform layer. Windows does the real work. Other systems get stubs that
//! fail with a clear message, so the library still compiles and its tests run.

#[cfg(windows)]
mod windows;
#[cfg(windows)]
pub use windows::*;

#[cfg(not(windows))]
mod other;
#[cfg(not(windows))]
pub use other::*;
