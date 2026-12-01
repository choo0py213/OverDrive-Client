//! Instances: each one is its own Minecraft setup with a name, picture, version,
//! loader (Vanilla / Fabric) and its own folder for mods, worlds and settings.

use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Clone, Serialize, Deserialize)]
pub struct Instance {
    pub id: String,
    pub name: String,
    pub version: String,
    #[serde(default)]
    pub fabric: bool,
    /// picture file inside the instance folder (e.g. "icon.png")
    #[serde(default)]
    pub icon: Option<String>,
}

fn list_path() -> PathBuf {
    crate::game::data_dir().join("instances.json")
}

/// The instance's folder (mods, saves, options...).
pub fn dir(id: &str) -> PathBuf {
    crate::game::data_dir().join("instances").join(id)
}

pub fn icon_path(inst: &Instance) -> Option<PathBuf> {
    inst.icon.as_ref().map(|file| dir(&inst.id).join(file))
}

pub fn load() -> Vec<Instance> {
    fs::read_to_string(list_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
}

pub fn save(list: &[Instance]) {
    let _ = fs::create_dir_all(crate::game::data_dir());
    if let Ok(text) = serde_json::to_string_pretty(list) {
        let _ = fs::write(list_path(), text);
    }
}

/// A folder-safe id from the name, not used by any other instance.
pub fn make_id(name: &str, list: &[Instance]) -> String {
    let mut base: String = name
        .to_lowercase()
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    while base.contains("--") {
        base = base.replace("--", "-");
    }
    let base = base.trim_matches('-').to_string();
    let base = if base.is_empty() { "instance".to_string() } else { base };
    let mut id = base.clone();
    let mut n = 2;
    while list.iter().any(|i| i.id == id) || dir(&id).exists() {
        id = format!("{base}-{n}");
        n += 1;
    }
    id
}

/// Copies a picture into the instance folder and uses it as the instance's image.
pub fn set_icon(inst: &mut Instance, src: &Path) -> Result<(), String> {
    let ext = src
        .extension()
        .and_then(|e| e.to_str())
        .unwrap_or("png")
        .to_lowercase();
    let folder = dir(&inst.id);
    fs::create_dir_all(&folder).map_err(|e| e.to_string())?;
    let file = format!("icon.{ext}");
    fs::copy(src, folder.join(&file)).map_err(|e| format!("Couldn't copy the picture: {e}"))?;
    inst.icon = Some(file);
    Ok(())
}
