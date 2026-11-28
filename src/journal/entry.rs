//! One recorded change, and what it takes to undo it.

use crate::catalog::Hive;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct Entry {
    pub id: String,
    pub kind: Kind,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum Kind {
    /// `previous` is None when the value didn't exist before, so undo deletes it.
    /// Journals written before `hive` existed are all current-user values.
    Dword {
        #[serde(default)]
        hive: Hive,
        key: String,
        name: String,
        previous: Option<u32>,
    },
    Removed {
        package: String,
    },
}
