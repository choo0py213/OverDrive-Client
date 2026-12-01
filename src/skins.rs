//! Change your Minecraft skin and cape (through Mojang's official profile API).

use crate::auth::Account;
use serde_json::{json, Value};
use std::io::Read;
use std::path::Path;
use ureq::Agent;

const PROFILE: &str = "https://api.minecraftservices.com/minecraft/profile";

#[derive(Clone, Default)]
pub struct Cape {
    pub id: String,
    pub alias: String,
    pub url: String,
    pub active: bool,
}

#[derive(Clone, Default)]
pub struct Profile {
    pub skin_url: Option<String>,
    pub slim: bool,
    pub capes: Vec<Cape>,
}

fn bearer(account: &Account) -> String {
    format!("Bearer {}", account.access_token)
}

fn err(e: ureq::Error, what: &str) -> String {
    match e {
        ureq::Error::Status(401, _) => "Your Minecraft login ran out. Log out and in again.".into(),
        ureq::Error::Status(429, _) => "Mojang says slow down. Wait a minute and try again.".into(),
        ureq::Error::Status(code, r) => {
            let msg = r
                .into_json::<Value>()
                .ok()
                .and_then(|v| v["errorMessage"].as_str().or(v["error"].as_str()).map(str::to_string))
                .unwrap_or_default();
            if msg.is_empty() {
                format!("Mojang couldn't {what} ({code})")
            } else {
                format!("Mojang couldn't {what}: {msg}")
            }
        }
        e => format!("No connection: {e}"),
    }
}

fn parse(v: &Value) -> Profile {
    let skin = v["skins"].as_array().and_then(|s| s.iter().find(|k| k["state"] == "ACTIVE").or(s.first()));
    Profile {
        skin_url: skin.and_then(|k| k["url"].as_str()).map(|u| u.replace("http://", "https://")),
        slim: skin.and_then(|k| k["variant"].as_str()).map(|s| s.eq_ignore_ascii_case("slim")).unwrap_or(false),
        capes: v["capes"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|c| Cape {
                        id: c["id"].as_str().unwrap_or_default().to_string(),
                        alias: c["alias"].as_str().unwrap_or("Cape").replace('_', " "),
                        url: c["url"].as_str().unwrap_or_default().replace("http://", "https://"),
                        active: c["state"] == "ACTIVE",
                    })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

pub fn profile(agent: &Agent, account: &Account) -> Result<Profile, String> {
    let v: Value = agent
        .get(PROFILE)
        .set("Authorization", &bearer(account))
        .call()
        .map_err(|e| err(e, "load your profile"))?
        .into_json()
        .map_err(|e| e.to_string())?;
    Ok(parse(&v))
}

/// Checks a skin file before sending it: must be a 64x64 or 64x32 PNG.
pub fn check_skin(path: &Path) -> Result<Vec<u8>, String> {
    let bytes = std::fs::read(path).map_err(|e| format!("Couldn't read that file: {e}"))?;
    if bytes.len() > 1_000_000 {
        return Err("That file is too big for a skin".into());
    }
    let img = image::load_from_memory_with_format(&bytes, image::ImageFormat::Png)
        .map_err(|_| "Skins have to be PNG pictures".to_string())?;
    let (w, h) = (img.width(), img.height());
    if !(w == 64 && (h == 64 || h == 32)) {
        return Err(format!("Skins have to be 64x64 (or 64x32) pixels. This one is {w}x{h}."));
    }
    Ok(bytes)
}

pub fn upload_skin(agent: &Agent, account: &Account, png: &[u8], slim: bool) -> Result<(), String> {
    let boundary = format!("----OverDrive{:x}", std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.as_nanos()).unwrap_or(7));
    let mut body = Vec::new();
    body.extend_from_slice(format!("--{boundary}\r\nContent-Disposition: form-data; name=\"variant\"\r\n\r\n{}\r\n", if slim { "slim" } else { "classic" }).as_bytes());
    body.extend_from_slice(
        format!("--{boundary}\r\nContent-Disposition: form-data; name=\"file\"; filename=\"skin.png\"\r\nContent-Type: image/png\r\n\r\n").as_bytes(),
    );
    body.extend_from_slice(png);
    body.extend_from_slice(format!("\r\n--{boundary}--\r\n").as_bytes());
    agent
        .post(&format!("{PROFILE}/skins"))
        .set("Authorization", &bearer(account))
        .set("Content-Type", &format!("multipart/form-data; boundary={boundary}"))
        .send_bytes(&body)
        .map_err(|e| err(e, "change your skin"))?;
    Ok(())
}

/// Switch between the classic (4px) and slim (3px) arms, keeping the same skin picture.
pub fn set_model(agent: &Agent, account: &Account, skin_url: &str, slim: bool) -> Result<(), String> {
    agent
        .post(&format!("{PROFILE}/skins"))
        .set("Authorization", &bearer(account))
        .send_json(json!({ "variant": if slim { "slim" } else { "classic" }, "url": skin_url }))
        .map_err(|e| err(e, "change your arm style"))?;
    Ok(())
}

pub fn reset_skin(agent: &Agent, account: &Account) -> Result<(), String> {
    agent
        .delete(&format!("{PROFILE}/skins/active"))
        .set("Authorization", &bearer(account))
        .call()
        .map_err(|e| err(e, "reset your skin"))?;
    Ok(())
}

/// Wear a cape you own (Some(id)) or hide your cape (None).
pub fn set_cape(agent: &Agent, account: &Account, cape: Option<&str>) -> Result<(), String> {
    let req = match cape {
        Some(id) => agent
            .put(&format!("{PROFILE}/capes/active"))
            .set("Authorization", &bearer(account))
            .send_json(json!({ "capeId": id })),
        None => agent.delete(&format!("{PROFILE}/capes/active")).set("Authorization", &bearer(account)).call(),
    };
    req.map_err(|e| err(e, "change your cape"))?;
    Ok(())
}

/// Downloads a skin/cape picture and turns it into raw RGBA pixels.
pub fn download_rgba(agent: &Agent, url: &str) -> Option<(u32, u32, Vec<u8>)> {
    let resp = agent.get(url).call().ok()?;
    let mut bytes = Vec::new();
    resp.into_reader().take(2_000_000).read_to_end(&mut bytes).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
    Some((img.width(), img.height(), img.into_raw()))
}

// ===== your saved skins (the grid on the Skins page) =====

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Saved {
    /// file name in the skins folder (its SHA-256, so the same skin is only kept once)
    pub file: String,
    pub slim: bool,
}

pub fn library_dir() -> std::path::PathBuf {
    crate::game::data_dir().join("skins")
}

pub fn library() -> Vec<Saved> {
    std::fs::read_to_string(library_dir().join("skins.json"))
        .ok()
        .and_then(|t| serde_json::from_str::<Vec<Saved>>(&t).ok())
        .unwrap_or_default()
        .into_iter()
        .filter(|s| library_dir().join(&s.file).exists())
        .collect()
}

fn save_library(list: &[Saved]) {
    let _ = std::fs::create_dir_all(library_dir());
    if let Ok(t) = serde_json::to_string_pretty(list) {
        let _ = std::fs::write(library_dir().join("skins.json"), t);
    }
}

/// Keeps a copy of a skin. Returns its file name.
pub fn add_to_library(png: &[u8], slim: bool) -> String {
    let file: String = crate::rsa_sign::sha256(png).iter().take(12).map(|b| format!("{b:02x}")).collect::<String>() + ".png";
    let _ = std::fs::create_dir_all(library_dir());
    let path = library_dir().join(&file);
    if !path.exists() {
        let _ = std::fs::write(&path, png);
    }
    let mut list = library();
    match list.iter_mut().find(|s| s.file == file) {
        Some(s) => s.slim = slim,
        None => list.insert(0, Saved { file: file.clone(), slim }),
    }
    save_library(&list);
    file
}

pub fn remove_from_library(file: &str) {
    let list: Vec<Saved> = library().into_iter().filter(|s| s.file != file).collect();
    let _ = std::fs::remove_file(library_dir().join(file));
    save_library(&list);
}

/// Downloads a picture as raw bytes (for keeping your current skin).
pub fn download_bytes(agent: &Agent, url: &str) -> Option<Vec<u8>> {
    let resp = agent.get(url).call().ok()?;
    let mut bytes = Vec::new();
    resp.into_reader().take(2_000_000).read_to_end(&mut bytes).ok()?;
    Some(bytes)
}

/// Reads a saved skin file as raw RGBA pixels.
pub fn library_rgba(file: &str) -> Option<(u32, u32, Vec<u8>)> {
    let bytes = std::fs::read(library_dir().join(file)).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
    Some((img.width(), img.height(), img.into_raw()))
}
