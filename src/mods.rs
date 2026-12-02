//! Content from Modrinth (modrinth.com): mods, texture packs, shaders and data packs.
//! Search, install (with what they need), upload your own files, remove.
//! Everything goes in the instance's own folder, e.g. %APPDATA%\.overdrive\instances\<id>\mods

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::fs;
use std::io::Read;
use std::path::{Path, PathBuf};
use ureq::Agent;

const API: &str = "https://api.modrinth.com/v2";
pub const PAGE_SIZE: u64 = 20;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Mod,
    ResourcePack,
    Shader,
    DataPack,
}

impl Kind {
    pub const ALL: [Kind; 4] = [Kind::Mod, Kind::ResourcePack, Kind::Shader, Kind::DataPack];

    pub fn label(self) -> &'static str {
        match self {
            Kind::Mod => "Mods",
            Kind::ResourcePack => "Texture packs",
            Kind::Shader => "Shaders",
            Kind::DataPack => "Data packs",
        }
    }

    pub fn one(self) -> &'static str {
        match self {
            Kind::Mod => "mod",
            Kind::ResourcePack => "texture pack",
            Kind::Shader => "shader",
            Kind::DataPack => "data pack",
        }
    }

    pub fn key(self) -> &'static str {
        match self {
            Kind::Mod => "mod",
            Kind::ResourcePack => "resourcepack",
            Kind::Shader => "shader",
            Kind::DataPack => "datapack",
        }
    }

    pub fn from_key(key: &str) -> Kind {
        match key {
            "resourcepack" => Kind::ResourcePack,
            "shader" => Kind::Shader,
            "datapack" => Kind::DataPack,
            _ => Kind::Mod,
        }
    }

    /// Mods and shaders only work with Fabric (shaders run through the Iris mod).
    pub fn needs_fabric(self) -> bool {
        matches!(self, Kind::Mod | Kind::Shader)
    }

    pub fn file_types(self) -> &'static [&'static str] {
        match self {
            Kind::Mod => &["jar"],
            _ => &["zip"],
        }
    }

    fn loaders(self) -> &'static str {
        match self {
            Kind::Mod => r#"["fabric"]"#,
            Kind::ResourcePack => r#"["minecraft"]"#,
            Kind::Shader => r#"["iris","optifine"]"#,
            Kind::DataPack => r#"["datapack"]"#,
        }
    }

    fn facets(self, v: &str) -> String {
        match self {
            Kind::Mod => format!(r#"[["categories:fabric"],["versions:{v}"],["project_type:mod"]]"#),
            Kind::ResourcePack => format!(r#"[["versions:{v}"],["project_type:resourcepack"]]"#),
            Kind::Shader => format!(r#"[["versions:{v}"],["project_type:shader"],["categories:iris"]]"#),
            Kind::DataPack => format!(r#"[["versions:{v}"],["project_type:datapack"]]"#),
        }
    }
}

/// Where mods come from.
#[derive(Clone, Copy, PartialEq, Eq, Debug, Default)]
pub enum Source {
    #[default]
    Modrinth,
    CurseForge,
}

impl Source {
    pub fn label(self) -> &'static str {
        match self {
            Source::Modrinth => "Modrinth",
            Source::CurseForge => "CurseForge",
        }
    }
}

#[derive(Clone, Default)]
pub struct Hit {
    pub id: String,
    pub title: String,
    pub description: String,
    pub downloads: u64,
    pub icon_url: Option<String>,
    pub author: String,
    /// main colour of the icon (Modrinth gives one), for the card banner
    pub color: Option<u32>,
    pub source: Source,
    pub page_url: Option<String>,
}

fn default_kind() -> String {
    "mod".to_string()
}

#[derive(Clone, Serialize, Deserialize)]
pub struct InstalledMod {
    pub project_id: String,
    pub title: String,
    pub filename: String,
    #[serde(default = "default_kind")]
    pub kind: String,
    #[serde(default)]
    pub icon_url: Option<String>,
    /// data packs only: which world it was added to
    #[serde(default)]
    pub world: Option<String>,
}

impl InstalledMod {
    pub fn kind(&self) -> Kind {
        Kind::from_key(&self.kind)
    }

    pub fn is_local(&self) -> bool {
        self.project_id.starts_with("local:")
    }
}

/// The folder a kind of content goes in.
pub fn folder(instance: &Path, kind: Kind, world: Option<&str>) -> PathBuf {
    match kind {
        Kind::Mod => instance.join("mods"),
        Kind::ResourcePack => instance.join("resourcepacks"),
        Kind::Shader => instance.join("shaderpacks"),
        Kind::DataPack => instance.join("saves").join(world.unwrap_or("")).join("datapacks"),
    }
}

fn item_path(instance: &Path, m: &InstalledMod) -> PathBuf {
    folder(instance, m.kind(), m.world.as_deref()).join(&m.filename)
}

fn list_path(instance: &Path) -> PathBuf {
    instance.join("overdrive-mods.json")
}

/// Worlds in this instance (folders in saves with a level.dat).
pub fn worlds(instance: &Path) -> Vec<String> {
    let mut list: Vec<String> = fs::read_dir(instance.join("saves"))
        .map(|dir| {
            dir.flatten()
                .filter(|e| e.path().join("level.dat").exists())
                .filter_map(|e| e.file_name().to_str().map(|s| s.to_string()))
                .collect()
        })
        .unwrap_or_default();
    list.sort_by_key(|w| w.to_lowercase());
    list
}

/// Everything installed in the instance, including files you dropped in the folders yourself.
pub fn load_installed(instance: &Path) -> Vec<InstalledMod> {
    let mut list: Vec<InstalledMod> = fs::read_to_string(list_path(instance))
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    // forget things whose file was deleted by hand
    list.retain(|m| item_path(instance, m).exists());

    // files added by hand (not through the launcher)
    for kind in [Kind::Mod, Kind::ResourcePack, Kind::Shader] {
        let dir = folder(instance, kind, None);
        let Ok(entries) = fs::read_dir(&dir) else { continue };
        for entry in entries.flatten() {
            let path = entry.path();
            if !path.is_file() {
                continue;
            }
            let ext = path.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
            if !kind.file_types().contains(&ext.as_str()) {
                continue;
            }
            let Some(name) = path.file_name().and_then(|n| n.to_str()).map(|s| s.to_string()) else { continue };
            if list.iter().any(|m| m.kind() == kind && m.filename == name) {
                continue;
            }
            list.push(local_entry(kind, &name, None));
        }
    }
    list
}

fn local_entry(kind: Kind, filename: &str, world: Option<&str>) -> InstalledMod {
    let title = Path::new(filename)
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or(filename)
        .to_string();
    InstalledMod {
        project_id: format!("local:{}:{}", kind.key(), filename),
        title,
        filename: filename.to_string(),
        kind: kind.key().to_string(),
        icon_url: None,
        world: world.map(|w| w.to_string()),
    }
}

pub(crate) fn save_installed(instance: &Path, list: &[InstalledMod]) {
    let _ = fs::create_dir_all(instance);
    if let Ok(text) = serde_json::to_string_pretty(list) {
        let _ = fs::write(list_path(instance), text);
    }
}

fn get(agent: &Agent, url: &str, query: &[(&str, &str)]) -> Result<Value, String> {
    let mut req = agent.get(url);
    for (k, v) in query {
        req = req.query(k, v);
    }
    req.call()
        .map_err(|e| format!("Modrinth didn't answer: {e}"))?
        .into_json::<Value>()
        .map_err(|e| format!("Bad reply from Modrinth: {e}"))
}

/// One page of results for this Minecraft version. Empty search = most popular.
pub fn search(agent: &Agent, kind: Kind, query: &str, mc_version: &str, offset: u64) -> Result<(Vec<Hit>, u64), String> {
    let facets = kind.facets(mc_version);
    let limit = PAGE_SIZE.to_string();
    let offset = offset.to_string();
    let v = get(
        agent,
        &format!("{API}/search"),
        &[
            ("query", query),
            ("facets", facets.as_str()),
            ("limit", limit.as_str()),
            ("offset", offset.as_str()),
            ("index", "relevance"),
        ],
    )?;
    let total = v["total_hits"].as_u64().unwrap_or(0);
    let hits = v["hits"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|h| {
                    Some(Hit {
                        id: h["project_id"].as_str()?.to_string(),
                        title: h["title"].as_str().unwrap_or("?").to_string(),
                        description: h["description"].as_str().unwrap_or("").to_string(),
                        downloads: h["downloads"].as_u64().unwrap_or(0),
                        icon_url: h["icon_url"].as_str().filter(|s| !s.is_empty()).map(|s| s.to_string()),
                        author: h["author"].as_str().unwrap_or_default().to_string(),
                        color: h["color"].as_u64().map(|c| c as u32),
                        source: Source::Modrinth,
                        page_url: h["slug"].as_str().map(|s| format!("https://modrinth.com/project/{s}")),
                    })
                })
                .collect()
        })
        .unwrap_or_default();
    Ok((hits, total))
}

/// Name + picture of a project (also turns a name like "iris" into its id).
fn project_info(agent: &Agent, id_or_slug: &str) -> Result<(String, String, Option<String>), String> {
    let p = get(agent, &format!("{API}/project/{id_or_slug}"), &[])?;
    let id = p["id"].as_str().unwrap_or(id_or_slug).to_string();
    let title = p["title"].as_str().unwrap_or(id_or_slug).to_string();
    let icon = p["icon_url"].as_str().filter(|s| !s.is_empty()).map(|s| s.to_string());
    Ok((id, title, icon))
}

/// Installs something (plus the mods it needs). Returns the new installed list.
#[allow(clippy::too_many_arguments)]
pub fn install(
    agent: &Agent,
    kind: Kind,
    project_id: &str,
    title: &str,
    icon_url: Option<String>,
    mc_version: &str,
    instance: &Path,
    world: Option<String>,
) -> Result<Vec<InstalledMod>, String> {
    let mut list = load_installed(instance);
    install_one(agent, kind, project_id, title, icon_url, mc_version, instance, world.as_deref(), &mut list, 0)?;
    if kind == Kind::Shader {
        let _ = add_iris(agent, mc_version, instance, &mut list); // shaders need the Iris mod
    }
    save_installed(instance, &list);
    Ok(list)
}

#[allow(clippy::too_many_arguments)]
fn install_one(
    agent: &Agent,
    kind: Kind,
    project_id: &str,
    title: &str,
    icon_url: Option<String>,
    mc_version: &str,
    instance: &Path,
    world: Option<&str>,
    list: &mut Vec<InstalledMod>,
    depth: u32,
) -> Result<(), String> {
    if depth > 4 || list.iter().any(|m| m.project_id == project_id && m.world.as_deref() == world) {
        return Ok(());
    }

    let game_versions = format!(r#"["{mc_version}"]"#);
    let versions = get(
        agent,
        &format!("{API}/project/{project_id}/version"),
        &[("loaders", kind.loaders()), ("game_versions", game_versions.as_str())],
    )?;
    let version = versions
        .as_array()
        .and_then(|v| v.first())
        .ok_or_else(|| format!("{title} has no download for Minecraft {mc_version}"))?;

    let files = version["files"].as_array().cloned().unwrap_or_default();
    let file = files
        .iter()
        .find(|f| f["primary"].as_bool() == Some(true))
        .or_else(|| files.first())
        .ok_or_else(|| format!("{title} has no file to download"))?;
    let url = file["url"].as_str().ok_or("The file has no link")?;
    let filename = file["filename"].as_str().ok_or("The file has no name")?.to_string();

    let dest = folder(instance, kind, world).join(&filename);
    crate::game::download_file(agent, url, &dest, file["size"].as_u64())?;
    list.retain(|m| !(m.kind() == kind && m.filename == filename && m.world.as_deref() == world));
    list.push(InstalledMod {
        project_id: project_id.to_string(),
        title: title.to_string(),
        filename,
        kind: kind.key().to_string(),
        icon_url,
        world: world.map(|w| w.to_string()),
    });

    // mods it needs (for example Fabric API)
    if kind == Kind::Mod {
        if let Some(deps) = version["dependencies"].as_array() {
            for dep in deps {
                if dep["dependency_type"].as_str() != Some("required") {
                    continue;
                }
                let Some(dep_id) = dep["project_id"].as_str() else { continue };
                if list.iter().any(|m| m.project_id == dep_id) {
                    continue;
                }
                let (dep_id, dep_title, dep_icon) =
                    project_info(agent, dep_id).unwrap_or((dep_id.to_string(), dep_id.to_string(), None));
                install_one(agent, Kind::Mod, &dep_id, &dep_title, dep_icon, mc_version, instance, None, list, depth + 1)?;
            }
        }
    }
    Ok(())
}

fn add_iris(agent: &Agent, mc_version: &str, instance: &Path, list: &mut Vec<InstalledMod>) -> Result<(), String> {
    let (id, title, icon) = project_info(agent, "iris")?;
    if list.iter().any(|m| m.project_id == id) {
        return Ok(());
    }
    install_one(agent, Kind::Mod, &id, &title, icon, mc_version, instance, None, list, 0)
}

/// Makes sure Iris is installed (needed for shaders you upload yourself).
pub fn ensure_iris(agent: &Agent, mc_version: &str, instance: &Path) -> Result<Vec<InstalledMod>, String> {
    let mut list = load_installed(instance);
    add_iris(agent, mc_version, instance, &mut list)?;
    save_installed(instance, &list);
    Ok(list)
}

/// Copies your own files (jar / zip) into the instance. Returns the new installed list.
pub fn add_local(instance: &Path, kind: Kind, files: &[PathBuf], world: Option<&str>) -> Result<Vec<InstalledMod>, String> {
    let dir = folder(instance, kind, world);
    fs::create_dir_all(&dir).map_err(|e| format!("Couldn't create {}: {e}", dir.display()))?;
    let mut list = load_installed(instance);
    for file in files {
        let Some(name) = file.file_name().and_then(|n| n.to_str()).map(|s| s.to_string()) else { continue };
        fs::copy(file, dir.join(&name)).map_err(|e| format!("Couldn't copy {name}: {e}"))?;
        list.retain(|m| !(m.kind() == kind && m.filename == name && m.world.as_deref() == world));
        list.push(local_entry(kind, &name, world));
    }
    save_installed(instance, &list);
    Ok(list)
}

/// Deletes the file. Returns the new installed list.
pub fn remove(instance: &Path, item: &InstalledMod) -> Vec<InstalledMod> {
    let _ = fs::remove_file(item_path(instance, item));
    let mut list = load_installed(instance);
    list.retain(|m| !(m.project_id == item.project_id && m.world == item.world && m.filename == item.filename));
    save_installed(instance, &list);
    list
}

// ===== performance pack =====

/// Mods added automatically for better FPS and less lag (Modrinth names).
pub const PERF_PACK: [&str; 11] = [
    "sodium",           // much faster rendering
    "lithium",          // faster game logic
    "ferrite-core",     // less memory
    "entityculling",    // skips drawing hidden mobs/chests
    "immediatelyfast",  // faster HUD, text and particles
    "modernfix",        // faster loading, less memory
    "dynamic-fps",      // lowers FPS when the game is in the background
    "sodium-extra",     // more FPS options for Sodium
    "moreculling",      // skips drawing hidden block faces
    "badoptimizations", // lots of small speed-ups
    "krypton",          // faster networking
];

/// What the OverDrive in-game mod needs: Fabric API, plus AppleSkin for saturation on the
/// hunger bar. The OverDrive mod itself (Right Shift menu + HUD) is built on this PC by
/// "Build OverDrive Mod.bat" and copied in by `install_overdrive_mod`.
pub const HUD_PACK: [&str; 2] = ["fabric-api", "appleskin"];

/// SHA-256 of the OverDrive in-game mod this launcher was built with (empty if it wasn't built).
const MOD_SHA256: &str = env!("OVERDRIVE_MOD_SHA256");

fn sha256_hex(bytes: &[u8]) -> String {
    crate::rsa_sign::sha256(bytes).iter().map(|b| format!("{b:02x}")).collect()
}

/// Makes sure the right OverDrive mod file is on this PC: downloads it from the OverDrive
/// server if needed, and only keeps it if it's exactly the file this launcher was built with.
fn fetch_overdrive_mod(agent: &Agent, mc_version: &str, jar: &Path) {
    if mc_version != "1.21.11" || MOD_SHA256.is_empty() {
        return;
    }
    if fs::read(jar).map(|b| sha256_hex(&b) == MOD_SHA256).unwrap_or(false) {
        return; // already have it
    }
    // 1. the GitHub release this launcher was built with, 2. the OverDrive server
    let mut urls = Vec::new();
    let github = env!("OVERDRIVE_MOD_URL");
    if !github.is_empty() {
        urls.push(github.to_string());
    }
    urls.push(format!("{}/mod/overdrive-{mc_version}.jar", crate::shop::SHOP_API));
    for url in urls {
        let Ok(resp) = agent.get(&url).call() else { continue };
        let mut bytes = Vec::new();
        if resp.into_reader().take(20_000_000).read_to_end(&mut bytes).is_err() {
            continue;
        }
        if sha256_hex(&bytes) != MOD_SHA256 {
            continue; // not the file we expect: don't use it
        }
        if let Some(parent) = jar.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let _ = fs::write(jar, &bytes);
        return;
    }
}

/// Where "Build OverDrive Mod.bat" puts the built OverDrive mod for a Minecraft version.
pub fn overdrive_mod_jar(mc_version: &str) -> PathBuf {
    crate::game::data_dir().join("overdrive-mod").join(format!("overdrive-{mc_version}.jar"))
}

/// Puts the OverDrive in-game mod (Right Shift menu + HUD) into this instance, or takes it out.
/// Also removes AxolotlClient, which earlier versions added and which also uses Right Shift.
/// Returns false when there's no OverDrive mod built for this Minecraft version.
pub fn install_overdrive_mod(agent: &Agent, mc_version: &str, instance: &Path, on: bool) -> bool {
    let mods_dir = instance.join("mods");
    let target = mods_dir.join("overdrive-client.jar");

    let old: Vec<InstalledMod> = load_installed(instance)
        .into_iter()
        .filter(|m| m.filename.to_lowercase().contains("axolotlclient"))
        .collect();
    for m in &old {
        remove(instance, m);
    }
    remove_broken(instance);

    if !on {
        let _ = fs::remove_file(&target);
        return true;
    }
    let jar = overdrive_mod_jar(mc_version);
    fetch_overdrive_mod(agent, mc_version, &jar);
    if !jar.exists() {
        let _ = fs::remove_file(&target);
        return false;
    }
    let _ = fs::create_dir_all(&mods_dir);
    fs::copy(&jar, &target).is_ok()
}

/// Mods earlier versions added that stop the game from starting:
/// Nvidium needs an older Sodium, and C2ME needs Java 25 (Minecraft 1.21.11 runs on Java 21).
const BROKEN: [&str; 2] = ["nvidium", "c2me"];

/// Takes out the mods in BROKEN, from the installed list and the mods folder.
pub fn remove_broken(instance: &Path) {
    let bad = |name: &str| {
        let n = name.to_lowercase();
        BROKEN.iter().any(|b| n.starts_with(b) || n.contains(&format!("-{b}")) || n.contains(b))
    };
    let old: Vec<InstalledMod> = load_installed(instance).into_iter().filter(|m| bad(&m.filename) || bad(&m.title)).collect();
    for m in &old {
        remove(instance, m);
    }
    if let Ok(entries) = fs::read_dir(instance.join("mods")) {
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.ends_with(".jar") && bad(&name) {
                let _ = fs::remove_file(e.path());
            }
        }
    }
}

/// Installs the performance mods that aren't installed yet. Each one is only added once,
/// so if you remove one yourself it stays removed.
pub fn ensure_perf_pack(agent: &Agent, mc_version: &str, instance: &Path, report: crate::game::Report) -> Result<(), String> {
    remove_broken(instance);
    ensure_pack(agent, &PERF_PACK, "overdrive-pack.json", "performance mods", mc_version, instance, report)
}

/// Installs the in-game HUD mods (same rules as the performance pack).
pub fn ensure_hud_pack(agent: &Agent, mc_version: &str, instance: &Path, report: crate::game::Report) -> Result<(), String> {
    ensure_pack(agent, &HUD_PACK, "overdrive-hud.json", "in-game HUD", mc_version, instance, report)
}

fn ensure_pack(
    agent: &Agent,
    pack: &[&str],
    file: &str,
    label: &str,
    mc_version: &str,
    instance: &Path,
    report: crate::game::Report,
) -> Result<(), String> {
    let pack_file = instance.join(file);
    let mut done: Vec<String> = fs::read_to_string(&pack_file)
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    let todo: Vec<&str> = pack.iter().copied().filter(|s| !done.iter().any(|d| d == s)).collect();
    if todo.is_empty() {
        return Ok(());
    }

    let mut list = load_installed(instance);
    let mut skipped = Vec::new();
    for (i, slug) in todo.iter().enumerate() {
        report(
            format!("Adding {label} ({}/{})...", i + 1, todo.len()),
            Some(i as f32 / todo.len() as f32),
        );
        let Ok((id, title, icon)) = project_info(agent, slug) else {
            skipped.push(slug.to_string());
            continue;
        };
        if list.iter().any(|m| m.project_id == id) {
            done.push(slug.to_string());
            continue;
        }
        match install_one(agent, Kind::Mod, &id, &title, icon, mc_version, instance, None, &mut list, 0) {
            Ok(()) => done.push(slug.to_string()),
            Err(_) => skipped.push(title),
        }
    }

    save_installed(instance, &list);
    let _ = fs::create_dir_all(instance);
    if let Ok(text) = serde_json::to_string_pretty(&done) {
        let _ = fs::write(&pack_file, text);
    }
    if skipped.is_empty() {
        Ok(())
    } else {
        Err(format!("not out for {mc_version} yet: {}", skipped.join(", ")))
    }
}
