//! CurseForge: search and install mods, texture packs, shaders and data packs.
//! Goes through the OverDrive server, which holds the CurseForge key, so it just works for everyone.
//! (If you paste your own key in Settings, it talks to CurseForge directly instead.)

use crate::mods::{folder, load_installed, save_installed, Hit, InstalledMod, Kind, Source};
use serde_json::Value;
use std::path::Path;
use ureq::Agent;

const API: &str = "https://api.curseforge.com/v1";
const MINECRAFT: &str = "432";
const FABRIC: &str = "4";

fn class_id(kind: Kind) -> &'static str {
    match kind {
        Kind::Mod => "6",
        Kind::ResourcePack => "12",
        Kind::Shader => "6552",
        Kind::DataPack => "6945",
    }
}

/// Where API calls go: CurseForge itself with your own key, otherwise the OverDrive server.
fn api(key: &str) -> String {
    if key.trim().is_empty() {
        format!("{}/cf/v1", crate::shop::SHOP_API)
    } else {
        API.to_string()
    }
}

fn encode(s: &str) -> String {
    s.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

fn get(agent: &Agent, key: &str, url: &str, query: &[(&str, &str)]) -> Result<Value, String> {
    let mut req = agent.get(url).set("Accept", "application/json");
    if !key.trim().is_empty() {
        req = req.set("x-api-key", key.trim());
    }
    for (k, v) in query {
        req = req.query(k, v);
    }
    match req.call() {
        Ok(r) => r.into_json::<Value>().map_err(|e| format!("Bad reply from CurseForge: {e}")),
        Err(ureq::Error::Status(401 | 403, _)) if !key.trim().is_empty() => {
            Err("CurseForge didn't accept your own API key. Clear it in Settings to use the built-in one.".into())
        }
        Err(ureq::Error::Status(_, r)) if key.trim().is_empty() => {
            let msg = r.into_json::<Value>().ok().and_then(|v| v["error"].as_str().map(str::to_string));
            Err(msg.unwrap_or_else(|| "CurseForge isn't answering right now. Try again soon.".into()))
        }
        Err(e) => Err(format!("CurseForge didn't answer: {e}")),
    }
}

/// One page of results (most popular first).
pub fn search(agent: &Agent, key: &str, kind: Kind, query: &str, mc_version: &str, offset: u64, page_size: u64) -> Result<(Vec<Hit>, u64), String> {
    let index = offset.to_string();
    let size = page_size.to_string();
    let mut q: Vec<(&str, &str)> = vec![
        ("gameId", MINECRAFT),
        ("classId", class_id(kind)),
        ("gameVersion", mc_version),
        ("sortField", "2"),
        ("sortOrder", "desc"),
        ("index", index.as_str()),
        ("pageSize", size.as_str()),
    ];
    if !query.trim().is_empty() {
        q.push(("searchFilter", query.trim()));
    }
    if kind == Kind::Mod {
        q.push(("modLoaderType", FABRIC));
    }
    let v = get(agent, key, &format!("{}/mods/search", api(key)), &q)?;
    // CurseForge only lets you page through the first 10,000 results
    let total = v["pagination"]["totalCount"].as_u64().unwrap_or(0).min(10_000);
    let hits = v["data"]
        .as_array()
        .map(|list| {
            list.iter()
                .map(|m| Hit {
                    id: format!("cf:{}", m["id"].as_u64().unwrap_or(0)),
                    title: m["name"].as_str().unwrap_or("?").to_string(),
                    description: m["summary"].as_str().unwrap_or_default().to_string(),
                    downloads: m["downloadCount"].as_f64().unwrap_or(0.0) as u64,
                    icon_url: m["logo"]["thumbnailUrl"].as_str().filter(|s| !s.is_empty()).map(str::to_string),
                    author: m["authors"][0]["name"].as_str().unwrap_or_default().to_string(),
                    color: None,
                    source: Source::CurseForge,
                    page_url: m["links"]["websiteUrl"].as_str().map(str::to_string),
                })
                .collect()
        })
        .unwrap_or_default();
    Ok((hits, total))
}

/// Installs a CurseForge project (and the mods it needs). Returns the new installed list.
#[allow(clippy::too_many_arguments)]
pub fn install(
    agent: &Agent,
    key: &str,
    kind: Kind,
    id: &str,
    title: &str,
    icon_url: Option<String>,
    mc_version: &str,
    instance: &Path,
    world: Option<String>,
) -> Result<Vec<InstalledMod>, String> {
    let mut list = load_installed(instance);
    install_one(agent, key, kind, id, title, icon_url, mc_version, instance, world.as_deref(), &mut list, 0)?;
    save_installed(instance, &list);
    Ok(list)
}

#[allow(clippy::too_many_arguments)]
fn install_one(
    agent: &Agent,
    key: &str,
    kind: Kind,
    id: &str,
    title: &str,
    icon_url: Option<String>,
    mc_version: &str,
    instance: &Path,
    world: Option<&str>,
    list: &mut Vec<InstalledMod>,
    depth: u32,
) -> Result<(), String> {
    if depth > 4 || list.iter().any(|m| m.project_id == id && m.world.as_deref() == world) {
        return Ok(());
    }
    let num = id.trim_start_matches("cf:");
    let mut q: Vec<(&str, &str)> = vec![("gameVersion", mc_version), ("pageSize", "20")];
    if kind == Kind::Mod {
        q.push(("modLoaderType", FABRIC));
    }
    let v = get(agent, key, &format!("{}/mods/{num}/files", api(key)), &q)?;
    let file = v["data"]
        .as_array()
        .and_then(|a| a.iter().find(|f| f["isAvailable"].as_bool() != Some(false)).or(a.first()))
        .cloned()
        .ok_or_else(|| format!("{title} has no download for Minecraft {mc_version}"))?;
    let Some(url) = file["downloadUrl"].as_str() else {
        return Err(format!("{title}'s maker only allows downloads on the CurseForge website"));
    };
    let filename = file["fileName"].as_str().ok_or("The file has no name")?.to_string();
    let dest = folder(instance, kind, world).join(&filename);
    if key.trim().is_empty() {
        // the OverDrive server fetches it from CurseForge's download servers with its key
        let via = format!("{}/cf/file?u={}", crate::shop::SHOP_API, encode(url));
        crate::game::download_file(agent, &via, &dest, file["fileLength"].as_u64())?;
    } else {
        download_with_key(agent, key.trim(), url, &dest)?;
    }
    list.retain(|m| !(m.kind() == kind && m.filename == filename && m.world.as_deref() == world));
    list.push(InstalledMod {
        project_id: id.to_string(),
        title: title.to_string(),
        filename,
        kind: kind.key().to_string(),
        icon_url,
        world: world.map(|w| w.to_string()),
    });

    // mods it needs (relationType 3 = required)
    if kind == Kind::Mod {
        if let Some(deps) = file["dependencies"].as_array() {
            for dep in deps {
                if dep["relationType"].as_u64() != Some(3) {
                    continue;
                }
                let Some(dep_num) = dep["modId"].as_u64() else { continue };
                let dep_id = format!("cf:{dep_num}");
                if list.iter().any(|m| m.project_id == dep_id) {
                    continue;
                }
                let info = get(agent, key, &format!("{}/mods/{dep_num}", api(key)), &[]).ok();
                let dep_title = info.as_ref().and_then(|i| i["data"]["name"].as_str()).unwrap_or("Required mod").to_string();
                let dep_icon = info.as_ref().and_then(|i| i["data"]["logo"]["thumbnailUrl"].as_str()).map(str::to_string);
                install_one(agent, key, Kind::Mod, &dep_id, &dep_title, dep_icon, mc_version, instance, None, list, depth + 1)?;
            }
        }
    }
    Ok(())
}

fn download_with_key(agent: &Agent, key: &str, url: &str, dest: &Path) -> Result<(), String> {
    use std::io::Read;
    let r = agent.get(url).set("x-api-key", key).call().map_err(|e| format!("Download failed: {e}"))?;
    let mut bytes = Vec::new();
    r.into_reader().take(512 * 1024 * 1024).read_to_end(&mut bytes).map_err(|e| format!("Download failed: {e}"))?;
    if let Some(dir) = dest.parent() {
        std::fs::create_dir_all(dir).map_err(|e| e.to_string())?;
    }
    std::fs::write(dest, bytes).map_err(|e| format!("Couldn't save the file: {e}"))
}
