//! Windows implementation: registry values through the registry API, and
//! Store apps through PowerShell.

mod appx;
mod registry;

pub use appx::{app_installed, installed_packages, remove_app};
pub use registry::{delete_value, read_dword, write_dword};
