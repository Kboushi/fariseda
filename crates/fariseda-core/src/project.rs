//! FarisEDA project file (.fedproj) load/save.

use std::fmt;
use std::fs;
use std::path::Path;

use serde::{Deserialize, Serialize};

use crate::model::Board;

pub const PROJECT_FORMAT: &str = "fariseda-project";
pub const PROJECT_VERSION: u32 = 1;
pub const PROJECT_EXT: &str = "fedproj";

#[derive(Debug)]
pub struct ProjectError(pub String);

impl fmt::Display for ProjectError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl std::error::Error for ProjectError {}

#[derive(Serialize, Deserialize)]
struct ProjectFile {
    format: String,
    version: u32,
    board: Option<serde_json::Value>,
}

pub fn save_project(board: &Board, path: &Path) -> Result<(), ProjectError> {
    let value = serde_json::to_value(board).map_err(|e| ProjectError(e.to_string()))?;
    let data = serde_json::json!({
        "format": PROJECT_FORMAT,
        "version": PROJECT_VERSION,
        "board": value,
    });
    let text = serde_json::to_string_pretty(&data).map_err(|e| ProjectError(e.to_string()))?;
    fs::write(path, text).map_err(|e| ProjectError(format!("Cannot write project: {e}")))
}

pub fn load_project(path: &Path) -> Result<Board, ProjectError> {
    let text =
        fs::read_to_string(path).map_err(|e| ProjectError(format!("Cannot read project: {e}")))?;
    let data: serde_json::Value =
        serde_json::from_str(&text).map_err(|e| ProjectError(format!("Cannot read project: {e}")))?;
    let pf: ProjectFile = serde_json::from_value(data)
        .map_err(|_| ProjectError("Not a FarisEDA project file".to_string()))?;
    if pf.format != PROJECT_FORMAT {
        return Err(ProjectError("Not a FarisEDA project file".to_string()));
    }
    let _ = pf.version;
    let board_value = pf
        .board
        .ok_or_else(|| ProjectError("Project file has no board data".to_string()))?;
    serde_json::from_value(board_value)
        .map_err(|e| ProjectError(format!("Invalid board data: {e}")))
}
