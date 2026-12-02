//! OverDrive Client - a Minecraft: Java Edition launcher written in Rust.
//! Login with Microsoft, make instances, add mods / texture packs / shaders / data packs, press Play.

#![windows_subsystem = "windows"]

mod auth;
mod curseforge;
mod game;
mod instances;
mod mods;
mod rsa_sign;
mod shop;
mod skins;
mod social;

use instances::Instance;
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;
use mods::Kind;
use serde::{Deserialize, Serialize};
use serde_json::json;
use std::cell::Cell;
use std::collections::{HashMap, HashSet};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

// ===== theme: dark background, see-through purple panels =====

const BG: Color = Color::new(0.024, 0.014, 0.042, 1.0);
const TOPBAR: Color = Color::new(0.060, 0.040, 0.105, 0.86);
const SIDEBAR: Color = Color::new(0.055, 0.036, 0.098, 0.80);
const PANEL: Color = Color::new(0.200, 0.150, 0.320, 0.58);
const PANEL2: Color = Color::new(0.275, 0.210, 0.430, 0.66);
const PANEL3: Color = Color::new(0.370, 0.285, 0.555, 0.78);
const SHADOW: Color = Color::new(0.0, 0.0, 0.0, 0.22);
const HERO_GLOW: Color = Color::new(0.460, 0.220, 0.620, 0.60);
const ACCENT: Color = Color::new(0.702, 0.361, 0.949, 1.0);
const ACCENT_LIGHT: Color = Color::new(0.790, 0.520, 0.975, 1.0);
const PINK: Color = Color::new(0.941, 0.486, 0.847, 1.0);
const PINK_LIGHT: Color = Color::new(0.975, 0.620, 0.900, 1.0);
const TEXT: Color = Color::new(0.960, 0.940, 0.990, 1.0);
const MUTED: Color = Color::new(0.660, 0.610, 0.750, 1.0);
const ERR: Color = Color::new(1.0, 0.500, 0.590, 1.0);
const STOP_A: Color = Color::new(0.960, 0.360, 0.460, 1.0);
const STOP_B: Color = Color::new(0.820, 0.260, 0.560, 1.0);

const TOP: f32 = 64.0;
const SIDE: f32 = 76.0;
const GAP: f32 = 16.0;

const LOGO_PNG: &[u8] = include_bytes!("../assets/logo.png");
const GAUGE_PNG: &[u8] = include_bytes!("../assets/gauge.png");
const CLICK_WAV: &[u8] = include_bytes!("../assets/click.wav");

// ===== launcher update news (newest first) =====

struct ChangelogEntry {
    version: &'static str,
    date: &'static str,
    title: &'static str,
    items: &'static [&'static str],
}

const CHANGELOG: &[ChangelogEntry] = &[
    ChangelogEntry {
        version: "v0.7.6",
        date: "Dec 1, 2026",
        title: "CurseForge, new mod cards, themes and an RTX boost",
        items: &[
            "Mods page: switch between Modrinth and CurseForge (no key needed)",
            "New mod cards with a banner, author, downloads and icons on every tab",
            "In-game menu now looks like the launcher: icon sidebar, tabs and mod-style cards",
            "6 colour themes and 8 accent colours for the in-game menu and HUD",
            "Fixed: the game not starting because of Nvidium / C2ME (removed them)",
            "Minecraft now runs on your NVIDIA GPU instead of the built-in one",
            "Leaner Java settings: less memory and smoother frames",
        ],
    },
    ChangelogEntry {
        version: "v0.7.0",
        date: "Oct 21, 2026",
        title: "Beta 7.0: skins, capes and 28 new in-game things",
        items: &[
            "New Skins page: upload a skin, switch classic / slim arms or reset it",
            "Wear or hide any Minecraft cape you own",
            "28 new things in the in-game OverDrive menu (Right Shift)",
            "Zoom (hold C), Toggle Sprint, Fullbright and a custom crosshair",
            "New in-game menu look: icons, search, categories and switches",
            "Skin editor button on the Skins page",
            "New look: Home with your instance and friends list",
            "Friends: add by Minecraft name, see who's online or playing",
            "25 more things in the in-game menu: reach, combo, pearls and more",
            "Instance page with Play, settings and everything installed",
            "Skins page keeps all your skins: click one to wear it",
            "Max FPS mode: 12 speed mods, fast settings and tuned Java",
        ],
    },
    ChangelogEntry {
        version: "v0.6.0",
        date: "Oct 5, 2026",
        title: "In-game HUD",
        items: &[
            "Your own OverDrive menu in-game: press Right Shift",
            "HUD parts: FPS, CPS, keystrokes, armour, potions, coordinates, food and more",
            "Drag HUD parts anywhere with Edit HUD layout",
            "Shop login works without Mojang errors",
            "Cleaner Home page with quick info cards",
        ],
    },
    ChangelogEntry {
        version: "v0.5.0",
        date: "Sep 30, 2026",
        title: "The OverDrive Shop",
        items: &[
            "Buy coins and Supporter (paid securely through Tebex)",
            "Spend coins on badges and name colours",
            "Your coins and Supporter tag show in the top bar",
        ],
    },
    ChangelogEntry {
        version: "v0.4.0",
        date: "Sep 22, 2026",
        title: "Instances and more content",
        items: &[
            "Create instances with their own name, picture, version and loader",
            "Texture packs, shaders and data packs from Modrinth",
            "Pictures for every mod, pack and shader",
            "Upload your own mods, packs, shaders and data packs",
            "Darker background, see-through panels and a softer click",
        ],
    },
    ChangelogEntry {
        version: "v0.3.0",
        date: "Sep 17, 2026",
        title: "Smoother launcher",
        items: &[
            "Soft click sound on every button",
            "Scroll down on Home for launcher news and credits",
            "Wider layout, card shadows and a purple glow",
            "Buttons press in when you click them",
        ],
    },
    ChangelogEntry {
        version: "v0.2.0",
        date: "Aug 6, 2026",
        title: "Purple makeover",
        items: &[
            "New purple theme with the OverDrive logo",
            "Sidebar with Home, Mods and Settings",
            "Performance mods (Sodium, Lithium & more) added automatically",
            "Mods page with scrolling and Back / Next pages",
            "Choose how much RAM Minecraft gets",
            "Stop button while the game is running",
        ],
    },
    ChangelogEntry {
        version: "v0.1.0",
        date: "Aug 3, 2026",
        title: "First release",
        items: &[
            "Log in with your Microsoft account",
            "Play any Minecraft: Java Edition release",
            "Fabric support and mods from Modrinth",
        ],
    },
];

fn news_card_height(e: &ChangelogEntry) -> f32 {
    86.0 + e.items.len() as f32 * 24.0
}

// ===== shared state (background threads write, the screen reads) =====

#[derive(Clone)]
enum PendingPack {
    Hit(mods::Hit),
    Files(Vec<PathBuf>),
}

#[derive(Default, Clone)]
struct State {
    account: Option<auth::Account>,
    head_png: Option<(String, Arc<Vec<u8>>)>,
    status: String,
    progress: Option<f32>,
    login_code: Option<(String, String)>, // (link, code)
    login_attempt: u64,
    busy: bool,
    running: bool,
    stop_requested: bool,
    error: Option<String>,

    versions: Vec<String>, // releases, newest first
    instances: Vec<Instance>,
    selected: usize,
    perf_mods: bool,
    hud_mods: bool,
    ram_mb: u32,
    sounds: bool,
    last_played: Option<String>,

    search_results: Vec<mods::Hit>,
    results_kind: Option<Kind>,
    results_source: Option<mods::Source>,
    cf_key: String,
    search_total: u64,
    search_offset: u64,
    installed: Vec<mods::InstalledMod>,
    mods_busy: bool,
    mods_status: String,
    mods_status_error: bool,

    // pictures: downloaded + decoded in the background, turned into textures on screen
    icon_queue: Vec<(String, u32, u32, Vec<u8>)>,
    icon_requested: HashSet<String>,

    picked_image: Option<PathBuf>,
    pending_datapack: Option<PendingPack>,

    // friends
    social: Option<social::Social>,
    social_status: String,
    social_error: bool,
    social_busy: bool,

    // skins
    skin_library: Vec<skins::Saved>,
    skin_current: Option<String>,
    skin_profile: Option<skins::Profile>,
    skin_status: String,
    skin_error: bool,
    skin_busy: bool,

    // shop
    shop_packages: Vec<shop::Package>,
    shop_items: Vec<shop::Item>,
    /// (new version, page to download it) when GitHub has a newer OverDrive
    update_available: Option<(String, String)>,
    shop_me: Option<shop::Me>,
    shop_status: String,
    shop_error: bool,
    shop_busy: bool,
    shop_waiting: bool,
}

impl State {
    fn instance(&self) -> Option<&Instance> {
        self.instances.get(self.selected)
    }
}

type Shared = Arc<Mutex<State>>;

fn update(shared: &Shared, f: impl FnOnce(&mut State)) {
    if let Ok(mut s) = shared.lock() {
        f(&mut s);
    }
}

// ===== settings =====

#[derive(Serialize, Deserialize)]
struct Settings {
    /// old (before instances): used once to make the first instance
    #[serde(default)]
    version: Option<String>,
    #[serde(default = "yes")]
    fabric: bool,
    #[serde(default = "yes")]
    perf_mods: bool,
    #[serde(default = "yes")]
    hud_mods: bool,
    #[serde(default = "default_ram")]
    ram_mb: u32,
    #[serde(default)]
    last_played: Option<String>,
    #[serde(default)]
    selected_instance: Option<String>,
    #[serde(default = "yes")]
    sounds: bool,
    #[serde(default)]
    curseforge_key: String,
}

fn yes() -> bool {
    true
}

fn default_ram() -> u32 {
    4096
}

fn settings_path() -> PathBuf {
    game::data_dir().join("settings.json")
}

fn load_settings() -> Settings {
    std::fs::read_to_string(settings_path())
        .ok()
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_else(|| serde_json::from_str("{}").expect("default settings"))
}

fn save_settings(s: &State) {
    let inst = s.instance();
    let settings = Settings {
        version: inst.map(|i| i.version.clone()),
        fabric: inst.map(|i| i.fabric).unwrap_or(true),
        perf_mods: s.perf_mods,
        hud_mods: s.hud_mods,
        ram_mb: s.ram_mb,
        last_played: s.last_played.clone(),
        selected_instance: inst.map(|i| i.id.clone()),
        sounds: s.sounds,
        curseforge_key: s.cf_key.clone(),
    };
    let _ = std::fs::create_dir_all(game::data_dir());
    if let Ok(text) = serde_json::to_string_pretty(&settings) {
        let _ = std::fs::write(settings_path(), text);
    }
}

fn open_url(url: &str) {
    let mut cmd = std::process::Command::new("cmd");
    cmd.args(["/C", "start", "", url]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000); // no black window
    }
    let _ = cmd.spawn();
}

/// Text on the Windows clipboard (used to paste the CurseForge key).
fn read_clipboard() -> Option<String> {
    let mut cmd = std::process::Command::new("powershell");
    cmd.args(["-NoProfile", "-Command", "Get-Clipboard -Raw"]);
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x0800_0000);
    }
    let out = cmd.output().ok()?;
    let text = String::from_utf8_lossy(&out.stdout).trim().to_string();
    (!text.is_empty()).then_some(text)
}

fn open_folder(path: &Path) {
    let _ = std::fs::create_dir_all(path);
    open_url(&path.display().to_string());
}

fn file_key(path: &Path) -> String {
    let stamp = std::fs::metadata(path)
        .ok()
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_millis())
        .unwrap_or(0);
    format!("file:{}#{}", path.display(), stamp)
}

fn instance_icon_key(inst: &Instance) -> Option<String> {
    let path = instances::icon_path(inst)?;
    path.exists().then(|| file_key(&path))
}

// ===== background jobs =====

/// Downloads (or reads) pictures and shrinks them, so the screen can show them.
fn request_icons(shared: &Shared, keys: Vec<String>) {
    let mut todo = Vec::new();
    update(shared, |s| {
        for k in keys {
            if !k.is_empty() && s.icon_requested.insert(k.clone()) {
                todo.push(k);
            }
        }
    });
    if todo.is_empty() {
        return;
    }
    // a few at a time so a page of results fills in quickly
    let chunk = todo.len().div_ceil(4).max(1);
    for part in todo.chunks(chunk) {
        let part = part.to_vec();
        let shared = shared.clone();
        std::thread::spawn(move || {
            let agent = auth::agent();
            for key in part {
                let bytes = if let Some(rest) = key.strip_prefix("file:") {
                    let path = rest.rsplit_once('#').map(|(p, _)| p).unwrap_or(rest);
                    std::fs::read(path).ok()
                } else {
                    agent.get(&key).call().ok().and_then(|r| {
                        let mut b = Vec::new();
                        r.into_reader().take(8_000_000).read_to_end(&mut b).ok().map(|_| b)
                    })
                };
                let Some(bytes) = bytes else { continue };
                let Ok(img) = image::load_from_memory(&bytes) else { continue };
                let img = img.resize_to_fill(128, 128, image::imageops::FilterType::Triangle).to_rgba8();
                let (w, h) = img.dimensions();
                let raw = img.into_raw();
                update(&shared, |s| s.icon_queue.push((key.clone(), w, h, raw)));
            }
        });
    }
}

fn start_load_versions(shared: Shared, old_version: Option<String>, old_fabric: bool) {
    std::thread::spawn(move || {
        let agent = auth::agent();
        match game::list_releases(&agent) {
            Ok(list) => update(&shared, |s| {
                if s.instances.is_empty() {
                    // first run with instances: turn the old setup into the first instance
                    let version = old_version.filter(|v| list.contains(v)).unwrap_or_else(|| list[0].clone());
                    let id = format!("{version}-{}", if old_fabric { "fabric" } else { "vanilla" });
                    s.instances.push(Instance { id, name: "OverDrive".into(), version, fabric: old_fabric, icon: None });
                    s.selected = 0;
                    instances::save(&s.instances);
                    save_settings(s);
                }
                s.versions = list;
            }),
            Err(e) => update(&shared, |s| s.error = Some(format!("Couldn't load the version list: {e}"))),
        }
    });
}

/// Downloads your skin's face for the account box.
fn fetch_head(shared: Shared, uuid: String) {
    std::thread::spawn(move || {
        let agent = auth::agent();
        if let Ok(resp) = agent.get(&format!("https://mc-heads.net/avatar/{uuid}/64")).call() {
            let mut bytes = Vec::new();
            if resp.into_reader().take(2_000_000).read_to_end(&mut bytes).is_ok() && !bytes.is_empty() {
                update(&shared, |s| s.head_png = Some((uuid, Arc::new(bytes))));
            }
        }
    });
}

/// Logs back in with the saved account when the launcher opens.
fn start_silent_login(shared: Shared) {
    let Some(saved) = auth::load_saved() else { return };
    update(&shared, |s| {
        s.busy = true;
        s.status = format!("Logging in as {}...", saved.name);
    });
    std::thread::spawn(move || {
        let agent = auth::agent();
        let result = auth::refresh(&agent, &saved).and_then(|(ms_token, refresh_token)| {
            let account = auth::minecraft_login(&agent, &ms_token)?;
            auth::save(&auth::Saved {
                client_id: saved.client_id.clone(),
                refresh_token,
                name: account.name.clone(),
            });
            Ok(account)
        });
        let uuid = result.as_ref().ok().map(|a| a.uuid.clone());
        update(&shared, |s| {
            s.busy = false;
            s.status.clear();
            match result {
                Ok(account) => s.account = Some(account),
                Err(e) => s.error = Some(format!("Couldn't log back in automatically, press Login. {e}")),
            }
        });
        if let Some(uuid) = uuid {
            fetch_head(shared.clone(), uuid);
        }
        if let Some(account) = shared.lock().ok().and_then(|s| s.account.clone()) {
            start_shop_me(shared.clone(), account);
        }
    });
}

/// Asks GitHub if there's a newer OverDrive than this one (only for builds made by GitHub).
fn start_update_check(shared: Shared) {
    let repo = env!("OVERDRIVE_UPDATE_REPO");
    let mine = env!("OVERDRIVE_BUILD_TAG");
    if repo.is_empty() || mine.is_empty() {
        return;
    }
    std::thread::spawn(move || {
        let agent = auth::agent();
        let url = format!("https://api.github.com/repos/{repo}/releases/latest");
        let Ok(resp) = agent.get(&url).set("User-Agent", "OverDrive-Client").set("Accept", "application/vnd.github+json").call() else {
            return;
        };
        let Ok(v) = resp.into_json::<serde_json::Value>() else { return };
        let tag = v["tag_name"].as_str().unwrap_or_default().to_string();
        let page = v["html_url"].as_str().unwrap_or_default().to_string();
        if !tag.is_empty() && tag != mine && page.starts_with("https://github.com/") {
            update(&shared, |s| s.update_available = Some((tag.clone(), page.clone())));
        }
    });
}

fn start_login(shared: Shared) {
    let mut attempt = 0;
    update(&shared, |s| {
        s.login_attempt += 1;
        attempt = s.login_attempt;
        s.busy = true;
        s.error = None;
        s.status = "Asking Microsoft for a login code...".into();
    });
    std::thread::spawn(move || {
        let agent = auth::agent();
        let still_wanted = |shared: &Shared| shared.lock().map(|s| s.login_attempt == attempt).unwrap_or(false);
        let result = (|| -> Result<auth::Account, String> {
            let dc = auth::start_device_login(&agent)?;
            if !still_wanted(&shared) {
                return Err(String::new());
            }
            update(&shared, |s| {
                s.login_code = Some((dc.verification_uri.clone(), dc.user_code.clone()));
                s.status = "Waiting for you to finish logging in...".into();
            });
            open_url(&dc.verification_uri);
            let (ms_token, refresh_token) = auth::poll_device_login(&agent, &dc)?;
            if !still_wanted(&shared) {
                return Err(String::new());
            }
            update(&shared, |s| {
                s.login_code = None;
                s.status = "Logging in to Minecraft...".into();
            });
            let account = auth::minecraft_login(&agent, &ms_token)?;
            auth::save(&auth::Saved {
                client_id: dc.client_id.clone(),
                refresh_token,
                name: account.name.clone(),
            });
            Ok(account)
        })();
        if !still_wanted(&shared) {
            return; // cancelled
        }
        let uuid = result.as_ref().ok().map(|a| a.uuid.clone());
        update(&shared, |s| {
            s.busy = false;
            s.login_code = None;
            s.status.clear();
            match result {
                Ok(account) => s.account = Some(account),
                Err(e) => s.error = Some(e),
            }
        });
        if let Some(uuid) = uuid {
            fetch_head(shared.clone(), uuid);
        }
        if let Some(account) = shared.lock().ok().and_then(|s| s.account.clone()) {
            start_shop_me(shared.clone(), account);
        }
    });
}

fn start_play(shared: Shared, account: auth::Account, inst: Instance, perf_mods: bool, hud_mods: bool, ram_mb: u32) {
    update(&shared, |s| {
        s.busy = true;
        s.error = None;
        s.progress = None;
        s.stop_requested = false;
        s.status = "Getting Minecraft ready...".into();
    });
    std::thread::spawn(move || {
        let agent = auth::agent();
        let report_shared = shared.clone();
        let report = move |msg: String, progress: Option<f32>| {
            update(&report_shared, |s| {
                s.status = msg;
                s.progress = progress;
            })
        };
        let dir = instances::dir(&inst.id);

        if inst.fabric && perf_mods {
            report("Checking performance mods...".into(), None);
            let _ = mods::ensure_perf_pack(&agent, &inst.version, &dir, &report);
        }
        if inst.fabric {
            if hud_mods {
                report("Checking the OverDrive in-game menu...".into(), None);
                let _ = mods::ensure_hud_pack(&agent, &inst.version, &dir, &report);
            }
            mods::install_overdrive_mod(&agent, &inst.version, &dir, hud_mods);
        }

        if perf_mods {
            game::apply_fps_settings(&dir);
        }
        match game::launch(&agent, &account, &inst.version, inst.fabric, ram_mb, &dir, &report) {
            Ok(mut child) => {
                let label = format!("{} (Minecraft {})", inst.name, inst.version);
                update(&shared, |s| {
                    s.busy = false;
                    s.running = true;
                    s.progress = None;
                    s.status = format!("Playing {label}");
                    s.last_played = Some(label.clone());
                    save_settings(s);
                });
                // wait for the game to close (or for Stop)
                let exit = loop {
                    if shared.lock().map(|s| s.stop_requested).unwrap_or(false) {
                        let _ = child.kill();
                    }
                    match child.try_wait() {
                        Ok(Some(status)) => break Some(status),
                        Ok(None) => {}
                        Err(_) => break None,
                    }
                    std::thread::sleep(std::time::Duration::from_millis(400));
                };
                update(&shared, |s| {
                    let stopped = s.stop_requested;
                    s.running = false;
                    s.stop_requested = false;
                    s.status.clear();
                    if let Some(code) = exit {
                        if !code.success() && !stopped {
                            s.error = Some(
                                "Minecraft closed with an error. Details are in overdrive-game.log in %APPDATA%\\.overdrive"
                                    .into(),
                            );
                        }
                    }
                });
            }
            Err(e) => update(&shared, |s| {
                s.busy = false;
                s.progress = None;
                s.status.clear();
                s.error = Some(e);
            }),
        }
    });
}

fn start_search(shared: Shared, source: mods::Source, cf_key: String, kind: Kind, query: String, version: String, offset: u64) {
    update(&shared, |s| {
        s.mods_busy = true;
        s.mods_status = format!("Searching {}...", source.label());
        s.mods_status_error = false;
        if s.results_kind != Some(kind) || s.results_source != Some(source) {
            s.search_results.clear();
            s.search_total = 0;
            s.search_offset = 0;
        }
    });
    std::thread::spawn(move || {
        let agent = auth::agent();
        let result = match source {
            mods::Source::Modrinth => mods::search(&agent, kind, &query, &version, offset),
            mods::Source::CurseForge => curseforge::search(&agent, cf_key.trim(), kind, &query, &version, offset, mods::PAGE_SIZE),
        };
        update(&shared, |s| {
            s.mods_busy = false;
            match result {
                Ok((hits, total)) => {
                    s.mods_status = if hits.is_empty() {
                        format!("No {} found for Minecraft {version}", kind.label().to_lowercase())
                    } else {
                        format!("{total} found on {}", source.label())
                    };
                    s.search_results = hits;
                    s.results_kind = Some(kind);
                    s.results_source = Some(source);
                    s.search_total = total;
                    s.search_offset = offset;
                }
                Err(e) => {
                    s.mods_status = e;
                    s.mods_status_error = true;
                }
            }
        });
    });
}

fn start_install(shared: Shared, cf_key: String, kind: Kind, hit: mods::Hit, dir: PathBuf, version: String, world: Option<String>) {
    update(&shared, |s| {
        s.mods_busy = true;
        s.mods_status = format!("Installing {}...", hit.title);
        s.mods_status_error = false;
    });
    std::thread::spawn(move || {
        let agent = auth::agent();
        let result = match hit.source {
            mods::Source::Modrinth => mods::install(&agent, kind, &hit.id, &hit.title, hit.icon_url.clone(), &version, &dir, world.clone()),
            mods::Source::CurseForge => curseforge::install(&agent, cf_key.trim(), kind, &hit.id, &hit.title, hit.icon_url.clone(), &version, &dir, world.clone()),
        };
        update(&shared, |s| {
            s.mods_busy = false;
            match result {
                Ok(list) => {
                    s.mods_status = match &world {
                        Some(w) => format!("Added {} to {w}", hit.title),
                        None => format!("Installed {}", hit.title),
                    };
                    s.installed = list;
                }
                Err(e) => {
                    s.mods_status = e;
                    s.mods_status_error = true;
                }
            }
        });
    });
}

fn start_add_local(shared: Shared, kind: Kind, dir: PathBuf, version: String, files: Vec<PathBuf>, world: Option<String>) {
    update(&shared, |s| {
        s.mods_busy = true;
        s.mods_status = "Copying your files...".into();
        s.mods_status_error = false;
    });
    std::thread::spawn(move || {
        let mut result = mods::add_local(&dir, kind, &files, world.as_deref());
        if kind == Kind::Shader && result.is_ok() {
            // shaders need the Iris mod
            update(&shared, |s| s.mods_status = "Adding Iris (needed for shaders)...".into());
            let agent = auth::agent();
            if let Ok(list) = mods::ensure_iris(&agent, &version, &dir) {
                result = Ok(list);
            }
        }
        update(&shared, |s| {
            s.mods_busy = false;
            match result {
                Ok(list) => {
                    s.mods_status = format!("Added {} file{}", files.len(), if files.len() == 1 { "" } else { "s" });
                    s.installed = list;
                }
                Err(e) => {
                    s.mods_status = e;
                    s.mods_status_error = true;
                }
            }
        });
    });
}

/// "Upload": opens a Windows "choose files" window, then copies them into the instance.
fn start_upload(shared: Shared, kind: Kind, dir: PathBuf, version: String) {
    std::thread::spawn(move || {
        let files = rfd::FileDialog::new()
            .set_title(format!("Choose {} files to add", kind.one()))
            .add_filter(kind.label(), kind.file_types())
            .pick_files();
        let Some(files) = files else { return };
        if files.is_empty() {
            return;
        }
        if kind == Kind::DataPack {
            // data packs go in a world: ask which one
            update(&shared, |s| s.pending_datapack = Some(PendingPack::Files(files)));
        } else {
            start_add_local(shared, kind, dir, version, files, None);
        }
    });
}

fn start_pick_image(shared: Shared) {
    std::thread::spawn(move || {
        let file = rfd::FileDialog::new()
            .set_title("Choose a picture for this instance")
            .add_filter("Pictures", &["png", "jpg", "jpeg", "webp", "gif"])
            .pick_file();
        if let Some(file) = file {
            update(&shared, |s| s.picked_image = Some(file));
        }
    });
}

// ===== skin jobs =====

/// Loads your skin + capes from Mojang (and their pictures). `done` is shown when it finishes.
fn start_skin_load(shared: Shared, account: Option<auth::Account>, done: String) {
    let Some(account) = account else { return };
    update(&shared, |s| {
        s.skin_busy = true;
        if done.is_empty() {
            s.skin_status = "Loading your skin...".into();
            s.skin_error = false;
        }
    });
    std::thread::spawn(move || {
        let agent = auth::agent();
        match skins::profile(&agent, &account) {
            Ok(p) => {
                let mut pics = Vec::new();
                let mut current = None;
                if let Some(url) = &p.skin_url {
                    if let Some(bytes) = skins::download_bytes(&agent, url) {
                        current = Some(skins::add_to_library(&bytes, p.slim));
                        if let Ok(img) = image::load_from_memory(&bytes) {
                            let img = img.to_rgba8();
                            pics.push((format!("skin:{url}"), img.width(), img.height(), img.into_raw()));
                        }
                    }
                }
                for c in &p.capes {
                    if let Some((w, h, raw)) = skins::download_rgba(&agent, &c.url) {
                        pics.push((format!("cape:{}", c.id), w, h, raw));
                    }
                }
                update(&shared, |s| {
                    s.skin_profile = Some(p);
                    s.skin_current = current.clone();
                    s.icon_queue.extend(pics);
                    s.skin_busy = false;
                    s.skin_status = done.clone();
                    s.skin_error = false;
                });
                load_skin_library(&shared);
            }
            Err(e) => update(&shared, |s| {
                s.skin_busy = false;
                s.skin_status = e;
                s.skin_error = true;
            }),
        }
    });
}

/// Your saved skins + their pictures.
fn load_skin_library(shared: &Shared) {
    let list = skins::library();
    let mut want = Vec::new();
    update(shared, |s| {
        for e in &list {
            let k = format!("skinlib:{}", e.file);
            if s.icon_requested.insert(k) {
                want.push(e.file.clone());
            }
        }
    });
    let mut pics = Vec::new();
    for f in want {
        if let Some((w, h, raw)) = skins::library_rgba(&f) {
            pics.push((format!("skinlib:{f}"), w, h, raw));
        }
    }
    update(shared, |s| {
        s.skin_library = list.clone();
        s.icon_queue.extend(pics);
    });
}

// ===== friends jobs =====

/// Loads skin pictures for these players (for friend faces).
fn request_skins(shared: &Shared, uuids: Vec<String>) {
    let mut todo = Vec::new();
    update(shared, |s| {
        for u in uuids {
            if u.is_empty() {
                continue;
            }
            let key = format!("skin:https://mc-heads.net/skin/{u}");
            if s.icon_requested.insert(key.clone()) {
                todo.push(key);
            }
        }
    });
    if todo.is_empty() {
        return;
    }
    let shared = shared.clone();
    std::thread::spawn(move || {
        let agent = auth::agent();
        for key in todo {
            if let Some((w, h, raw)) = skins::download_rgba(&agent, &key["skin:".len()..]) {
                update(&shared, |s| s.icon_queue.push((key.clone(), w, h, raw)));
            }
        }
    });
}

/// Talks to the friends server. `action` = None just refreshes.
fn start_social(shared: Shared, account: Option<auth::Account>, action: Option<(String, serde_json::Value)>, done: String) {
    let Some(account) = account else { return };
    if action.is_none() && shared.lock().map(|s| s.social_busy).unwrap_or(false) {
        return;
    }
    update(&shared, |s| s.social_busy = true);
    std::thread::spawn(move || {
        let agent = auth::agent();
        let result = match &action {
            Some((path, body)) => social::post(&agent, &account, path, body.clone()),
            None => social::load(&agent, &account),
        };
        apply_social(&shared, result, done, action.is_some());
    });
}

fn apply_social(shared: &Shared, result: Result<social::Social, String>, done: String, was_action: bool) {
    match result {
        Ok(soc) => {
            let mut uuids: Vec<String> = soc.friends.iter().chain(soc.incoming.iter()).chain(soc.outgoing.iter()).map(|p| p.uuid.clone()).collect();
            if let Some(p) = &soc.party {
                uuids.extend(p.members.iter().map(|m| m.uuid.clone()));
            }
            uuids.extend(soc.invites.iter().map(|i| i.from.uuid.clone()));
            request_skins(shared, uuids);
            update(shared, |s| {
                s.social = Some(soc);
                s.social_busy = false;
                if was_action {
                    s.social_status = done.clone();
                    s.social_error = false;
                }
            });
        }
        Err(e) => update(shared, |s| {
            s.social_busy = false;
            if was_action || s.social.is_none() {
                s.social_status = e;
                s.social_error = true;
            }
        }),
    }
}

/// Tells friends you're online / playing.
fn start_presence(shared: Shared, account: Option<auth::Account>, status: &'static str, detail: String) {
    let Some(account) = account else { return };
    std::thread::spawn(move || {
        let agent = auth::agent();
        let result = social::presence(&agent, &account, status, &detail);
        apply_social(&shared, result, String::new(), false);
    });
}

fn skin_job(shared: Shared, account: Option<auth::Account>, working: &str, done: &str, job: impl FnOnce(&ureq::Agent, &auth::Account) -> Result<bool, String> + Send + 'static) {
    let Some(account) = account else { return };
    let (working, done) = (working.to_string(), done.to_string());
    update(&shared, |s| {
        s.skin_busy = true;
        s.skin_status = working;
        s.skin_error = false;
    });
    std::thread::spawn(move || {
        let agent = auth::agent();
        match job(&agent, &account) {
            Ok(true) => {
                update(&shared, |s| s.skin_busy = false);
                start_skin_load(shared, Some(account), done);
            }
            Ok(false) => update(&shared, |s| {
                s.skin_busy = false;
                s.skin_status.clear();
            }),
            Err(e) => update(&shared, |s| {
                s.skin_busy = false;
                s.skin_status = e;
                s.skin_error = true;
            }),
        }
    });
}

// ===== shop jobs =====

fn shop_result(shared: &Shared, result: Result<shop::Me, String>, ok_msg: String) {
    update(shared, |s| {
        s.shop_busy = false;
        match result {
            Ok(me) => {
                s.shop_me = Some(me);
                s.shop_status = ok_msg;
                s.shop_error = false;
            }
            Err(e) => {
                s.shop_status = e;
                s.shop_error = true;
            }
        }
    });
}

/// Loads coin packs (Tebex), coin items and your balance (shop server).
fn start_shop_load(shared: Shared, account: Option<auth::Account>) {
    if !shop::configured() {
        return;
    }
    update(&shared, |s| {
        s.shop_busy = true;
        s.shop_status = "Loading the shop...".into();
        s.shop_error = false;
    });
    std::thread::spawn(move || {
        let agent = auth::agent();
        let packages = shop::packages(&agent);
        let items = shop::items(&agent);
        let me = account.as_ref().map(|a| shop::me(&agent, a));
        update(&shared, |s| {
            s.shop_busy = false;
            s.shop_status.clear();
            match packages {
                Ok(p) => s.shop_packages = p,
                Err(e) => {
                    s.shop_status = format!("Couldn't load coin packs: {e}");
                    s.shop_error = true;
                }
            }
            match items {
                Ok(i) => s.shop_items = i,
                Err(e) => {
                    s.shop_status = format!("Couldn't load the shop: {e}");
                    s.shop_error = true;
                }
            }
            match me {
                Some(Ok(m)) => s.shop_me = Some(m),
                Some(Err(e)) => {
                    s.shop_status = format!("Couldn't load your coins: {e}");
                    s.shop_error = true;
                }
                None => {}
            }
        });
    });
}

/// Just your balance (after logging in).
fn start_shop_me(shared: Shared, account: auth::Account) {
    if !shop::configured() {
        return;
    }
    std::thread::spawn(move || {
        let agent = auth::agent();
        if let Ok(me) = shop::me(&agent, &account) {
            update(&shared, |s| s.shop_me = Some(me));
        }
    });
}

/// Opens Tebex checkout in the browser, then watches for the payment to arrive.
fn start_shop_checkout(shared: Shared, account: auth::Account, package: shop::Package) {
    update(&shared, |s| {
        s.shop_busy = true;
        s.shop_status = format!("Opening checkout for {}...", package.name);
        s.shop_error = false;
    });
    std::thread::spawn(move || {
        let agent = auth::agent();
        let before = shop::me(&agent, &account).ok();
        match shop::checkout(&agent, &account.name, &account.uuid, package.id) {
            Ok(link) => {
                open_url(&link);
                update(&shared, |s| {
                    s.shop_busy = false;
                    s.shop_waiting = true;
                    s.shop_status = "Finish paying in your browser. Your coins show up here by themselves.".into();
                });
                // check every 5 seconds for up to 10 minutes
                for _ in 0..120 {
                    std::thread::sleep(std::time::Duration::from_secs(5));
                    if !shared.lock().map(|s| s.shop_waiting).unwrap_or(false) {
                        return;
                    }
                    let Ok(now) = shop::me(&agent, &account) else { continue };
                    let changed = match &before {
                        Some(b) => now.coins != b.coins || now.supporter != b.supporter,
                        None => now.coins > 0 || now.supporter,
                    };
                    update(&shared, |s| s.shop_me = Some(now.clone()));
                    if changed {
                        update(&shared, |s| {
                            s.shop_waiting = false;
                            s.shop_status = "Thank you! Your purchase has arrived.".into();
                            s.shop_error = false;
                        });
                        return;
                    }
                }
                update(&shared, |s| {
                    s.shop_waiting = false;
                    s.shop_status = "Still waiting for the payment. It will show up next time you open the Shop.".into();
                });
            }
            Err(e) => update(&shared, |s| {
                s.shop_busy = false;
                s.shop_status = format!("Couldn't open checkout: {e}");
                s.shop_error = true;
            }),
        }
    });
}

fn start_shop_buy(shared: Shared, account: auth::Account, item: shop::Item) {
    update(&shared, |s| {
        s.shop_busy = true;
        s.shop_status = format!("Buying {}...", item.name);
        s.shop_error = false;
    });
    std::thread::spawn(move || {
        let agent = auth::agent();
        let result = shop::buy_item(&agent, &account, &item.id);
        shop_result(&shared, result, format!("You bought {}!", item.name));
    });
}

fn start_shop_equip(shared: Shared, account: auth::Account, kind: String, item: Option<String>) {
    update(&shared, |s| {
        s.shop_busy = true;
        s.shop_error = false;
    });
    std::thread::spawn(move || {
        let agent = auth::agent();
        let result = shop::equip(&agent, &account, &kind, item.as_deref());
        let msg = if item.is_some() { "Equipped!".to_string() } else { "Taken off".to_string() };
        shop_result(&shared, result, msg);
    });
}

// ===== shapes =====

/// Quarter circle made of triangles (no overlap, so see-through colours stay even).
fn corner(cx: f32, cy: f32, r: f32, start: f32, c: Color) {
    if r <= 0.0 {
        return;
    }
    let steps = ((r * 0.7) as usize).clamp(4, 14);
    let step = std::f32::consts::FRAC_PI_2 / steps as f32;
    for i in 0..steps {
        let a0 = start + step * i as f32;
        let a1 = a0 + step;
        draw_triangle(
            vec2(cx, cy),
            vec2(cx + a0.cos() * r, cy + a0.sin() * r),
            vec2(cx + a1.cos() * r, cy + a1.sin() * r),
            c,
        );
    }
}

fn rrect(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    use std::f32::consts::PI;
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    draw_rectangle(x + r, y, w - 2.0 * r, h, c);
    draw_rectangle(x, y + r, r, h - 2.0 * r, c);
    draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, c);
    corner(x + r, y + r, r, PI, c);
    corner(x + w - r, y + r, r, PI * 1.5, c);
    corner(x + w - r, y + h - r, r, 0.0, c);
    corner(x + r, y + h - r, r, PI * 0.5, c);
}

fn mix(a: Color, b: Color, t: f32) -> Color {
    Color::new(a.r + (b.r - a.r) * t, a.g + (b.g - a.g) * t, a.b + (b.b - a.b) * t, a.a + (b.a - a.a) * t)
}

fn quad_grad(x: f32, y: f32, w: f32, h: f32, a: Color, b: Color) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    let mesh = Mesh {
        vertices: vec![
            Vertex::new(x, y, 0.0, 0.0, 0.0, a),
            Vertex::new(x + w, y, 0.0, 1.0, 0.0, b),
            Vertex::new(x + w, y + h, 0.0, 1.0, 1.0, b),
            Vertex::new(x, y + h, 0.0, 0.0, 1.0, a),
        ],
        indices: vec![0, 1, 2, 0, 2, 3],
        texture: None,
    };
    draw_mesh(&mesh);
}

/// Rounded rectangle with a smooth left-to-right colour fade (pink -> purple).
fn grad_rrect(x: f32, y: f32, w: f32, h: f32, r: f32, a: Color, b: Color) {
    if w <= 0.0 || h <= 0.0 {
        return;
    }
    use std::f32::consts::PI;
    let r = r.min(w / 2.0).min(h / 2.0).max(0.0);
    draw_rectangle(x, y + r, r, h - 2.0 * r, a);
    corner(x + r, y + r, r, PI, a);
    corner(x + r, y + h - r, r, PI * 0.5, a);
    draw_rectangle(x + w - r, y + r, r, h - 2.0 * r, b);
    corner(x + w - r, y + r, r, PI * 1.5, b);
    corner(x + w - r, y + h - r, r, 0.0, b);
    quad_grad(x + r, y, w - 2.0 * r, h, a, b);
}

/// Card with a soft shadow under it.
fn card(x: f32, y: f32, w: f32, h: f32, r: f32, c: Color) {
    rrect(x + 2.0, y + 6.0, w - 4.0, h, r, SHADOW);
    rrect(x, y, w, h, r, c);
}

/// Soft round glow (lots of faint circles).
fn glow(cx: f32, cy: f32, radius: f32, c: Color, strength: f32) {
    let rings = 22;
    for i in 0..rings {
        let t = i as f32 / rings as f32;
        draw_poly(cx, cy, 64, radius * (1.0 - t), 0.0, Color::new(c.r, c.g, c.b, strength / rings as f32));
    }
}

fn draw_background() {
    clear_background(BG);
    let (w, h) = (screen_width(), screen_height());
    glow(w * 0.80, h * 0.10, 560.0, Color::new(0.60, 0.25, 0.92, 1.0), 0.30);
    glow(w * 0.18, h * 1.00, 520.0, Color::new(0.94, 0.42, 0.80, 1.0), 0.20);
}

fn icon_instances(cx: f32, cy: f32, c: Color) {
    rrect(cx - 12.0, cy - 12.0, 24.0, 6.0, 2.0, c);
    rrect(cx - 12.0, cy - 3.0, 24.0, 6.0, 2.0, c);
    rrect(cx - 12.0, cy + 6.0, 24.0, 6.0, 2.0, c);
}

fn icon_play(cx: f32, cy: f32, c: Color) {
    draw_triangle(vec2(cx - 8.0, cy - 12.0), vec2(cx - 8.0, cy + 12.0), vec2(cx + 12.0, cy), c);
}

fn icon_search(cx: f32, cy: f32, c: Color) {
    draw_circle_lines(cx - 3.0, cy - 3.0, 8.5, 3.0, c);
    draw_line(cx + 3.5, cy + 3.5, cx + 11.0, cy + 11.0, 4.0, c);
}

fn icon_shirt(cx: f32, cy: f32, c: Color) {
    draw_rectangle(cx - 7.0, cy - 9.0, 14.0, 21.0, c);
    draw_rectangle(cx - 11.0, cy - 12.0, 22.0, 5.0, c);
    draw_triangle(vec2(cx - 11.0, cy - 12.0), vec2(cx - 17.0, cy - 2.0), vec2(cx - 7.0, cy + 1.0), c);
    draw_triangle(vec2(cx + 11.0, cy - 12.0), vec2(cx + 17.0, cy - 2.0), vec2(cx + 7.0, cy + 1.0), c);
}

/// "Playing Minecraft 1.21.11" / "Online" / "Offline", with its colour.
fn status_label(p: &social::Person) -> (String, Color) {
    match p.status.as_str() {
        "playing" if p.detail.is_empty() => ("Playing".into(), PINK),
        "playing" => (format!("Playing {}", p.detail), PINK),
        "online" => ("Online".into(), Color::new(0.35, 0.95, 0.55, 1.0)),
        _ => ("Offline".into(), MUTED),
    }
}

fn icon_shop(cx: f32, cy: f32, c: Color) {
    draw_circle_lines(cx, cy - 5.0, 6.5, 2.5, c);
    rrect(cx - 12.0, cy - 5.0, 24.0, 17.0, 4.0, c);
}

/// A gold coin.
fn coin(cx: f32, cy: f32, r: f32) {
    draw_circle(cx, cy, r, Color::new(0.97, 0.79, 0.28, 1.0));
    draw_circle(cx, cy, r * 0.68, Color::new(1.0, 0.88, 0.45, 1.0));
    draw_circle_lines(cx, cy, r * 0.68, 1.0, Color::new(0.85, 0.62, 0.15, 1.0));
}

fn icon_gear(cx: f32, cy: f32, c: Color) {
    draw_circle(cx, cy, 9.0, c);
    for k in 0..8 {
        let a = k as f32 * std::f32::consts::PI / 4.0;
        draw_circle(cx + a.cos() * 10.0, cy + a.sin() * 10.0, 3.2, c);
    }
    draw_circle(cx, cy, 4.0, BG);
}

/// Small icon for each kind of content (about 16px).
fn kind_icon(kind: Kind, cx: f32, cy: f32, c: Color) {
    match kind {
        Kind::Mod => {
            // puzzle piece
            draw_rectangle(cx - 7.0, cy - 5.0, 12.0, 12.0, c);
            draw_circle(cx - 1.0, cy - 6.0, 3.0, c);
            draw_circle(cx + 6.0, cy + 1.0, 3.0, c);
        }
        Kind::ResourcePack => {
            // picture with a mountain
            draw_rectangle_lines(cx - 8.0, cy - 7.0, 16.0, 14.0, 2.0, c);
            draw_triangle(vec2(cx - 6.0, cy + 5.0), vec2(cx - 1.0, cy - 2.0), vec2(cx + 4.0, cy + 5.0), c);
            draw_circle(cx + 4.0, cy - 3.0, 1.8, c);
        }
        Kind::Shader => {
            // sun
            draw_circle(cx, cy, 4.5, c);
            for k in 0..8 {
                let a = k as f32 * std::f32::consts::PI / 4.0;
                draw_line(cx + a.cos() * 6.5, cy + a.sin() * 6.5, cx + a.cos() * 9.0, cy + a.sin() * 9.0, 2.0, c);
            }
        }
        Kind::DataPack => {
            // box
            draw_rectangle_lines(cx - 7.0, cy - 6.0, 14.0, 13.0, 2.0, c);
            draw_line(cx - 7.0, cy - 2.0, cx + 7.0, cy - 2.0, 2.0, c);
            draw_rectangle(cx - 2.0, cy - 2.0, 4.0, 4.0, c);
        }
    }
}

fn icon_download(cx: f32, cy: f32, c: Color) {
    draw_line(cx, cy - 6.0, cx, cy + 2.0, 2.0, c);
    draw_triangle(vec2(cx - 4.5, cy), vec2(cx + 4.5, cy), vec2(cx, cy + 5.0), c);
    draw_line(cx - 6.0, cy + 6.5, cx + 6.0, cy + 6.5, 2.0, c);
}

fn arrow(cx: f32, cy: f32, up: bool, c: Color) {
    if up {
        draw_triangle(vec2(cx - 6.0, cy + 3.0), vec2(cx + 6.0, cy + 3.0), vec2(cx, cy - 4.0), c);
    } else {
        draw_triangle(vec2(cx - 6.0, cy - 3.0), vec2(cx + 6.0, cy - 3.0), vec2(cx, cy + 4.0), c);
    }
}

// ===== the app =====

#[derive(Clone, Copy, PartialEq)]
enum Page {
    Home,
    Instances,
    Mods,
    Skins,
    Shop,
    Settings,
}

#[derive(Clone, Copy, PartialEq)]
enum Btn {
    Primary,
    Secondary,
    Flat,
}

#[derive(Clone, Copy, PartialEq)]
enum Focus {
    None,
    Search,
    Name,
    AddFriend,
    CfKey,
}

/// The "New instance" / "Edit instance" window.
struct EditState {
    new: bool,
    id: String,
    name: String,
    version_idx: usize,
    version_fallback: String,
    fabric: bool,
    icon_file: Option<PathBuf>,
    icon_reset: bool,
    delete_armed: bool,
}

struct App {
    shared: Shared,
    regular: Option<Font>,
    bold: Option<Font>,
    logo: Texture2D,
    gauge: Texture2D,
    head: Option<Texture2D>,
    head_uuid: String,
    icons: HashMap<String, Texture2D>,

    page: Page,
    kind: Kind,
    source: mods::Source,
    search_text: String,
    search_query: String,
    focus: Focus,
    results_scroll: usize,
    installed_scroll: usize,
    world_scroll: usize,
    home_scroll: f32,
    home_target: f32,
    shop_scroll: f32,
    account_menu: bool,
    edit: Option<EditState>,
    friend_name: String,
    friends_scroll: usize,
    remove_armed: Option<String>,
    inst_menu: bool,
    skins_scroll: usize,
    tooltip: Option<(String, f32, f32)>,
    last_social: f64,
    last_presence: f64,
    was_running: bool,

    click: Option<Sound>,
    clicked_ui: Cell<bool>,
    content_clip: bool,
    debug: bool,

    // input this frame
    blocked: bool,
    mouse: Vec2,
    clicked: bool,
    wheel: f32,
}

impl App {
    // ----- text -----

    fn font(&self, bold: bool) -> Option<&Font> {
        if bold {
            self.bold.as_ref().or(self.regular.as_ref())
        } else {
            self.regular.as_ref()
        }
    }

    fn text(&self, s: &str, x: f32, y: f32, size: f32, color: Color, bold: bool) {
        draw_text_ex(
            s,
            x,
            y,
            TextParams { font: self.font(bold), font_size: size as u16, color, ..Default::default() },
        );
    }

    fn tw(&self, s: &str, size: f32, bold: bool) -> f32 {
        measure_text(s, self.font(bold), size as u16, 1.0).width
    }

    fn text_center(&self, s: &str, cx: f32, y: f32, size: f32, color: Color, bold: bool) {
        let w = self.tw(s, size, bold);
        self.text(s, cx - w / 2.0, y, size, color, bold);
    }

    fn text_right(&self, s: &str, right: f32, y: f32, size: f32, color: Color, bold: bool) {
        let w = self.tw(s, size, bold);
        self.text(s, right - w, y, size, color, bold);
    }

    /// Cuts text with "..." so it fits in max_w pixels.
    fn fit(&self, s: &str, size: f32, max_w: f32, bold: bool) -> String {
        if self.tw(s, size, bold) <= max_w {
            return s.to_string();
        }
        let mut chars: Vec<char> = s.chars().collect();
        while !chars.is_empty() {
            chars.pop();
            let candidate = format!("{}...", chars.iter().collect::<String>().trim_end());
            if self.tw(&candidate, size, bold) <= max_w {
                return candidate;
            }
        }
        String::new()
    }

    fn wrap(&self, s: &str, size: f32, max_w: f32, bold: bool) -> Vec<String> {
        let mut lines = Vec::new();
        for para in s.lines() {
            let mut current = String::new();
            for word in para.split_whitespace() {
                let candidate = if current.is_empty() { word.to_string() } else { format!("{current} {word}") };
                if !current.is_empty() && self.tw(&candidate, size, bold) > max_w {
                    lines.push(std::mem::take(&mut current));
                    current = word.to_string();
                } else {
                    current = candidate;
                }
            }
            lines.push(current);
        }
        lines
    }

    // ----- widgets -----

    fn hovered(&self, r: Rect) -> bool {
        // page content can scroll under the top bar: ignore the mouse up there
        !self.blocked && r.contains(self.mouse) && (!self.content_clip || self.mouse.y > TOP)
    }

    /// True when this widget was clicked (and plays the click sound).
    fn hit(&self, hover: bool) -> bool {
        let hit = hover && self.clicked;
        if hit {
            self.clicked_ui.set(true);
        }
        hit
    }

    fn button(&self, label: &str, r: Rect, kind: Btn, enabled: bool) -> bool {
        let hover = enabled && self.hovered(r);
        // press in a little while the mouse button is held
        let r = if hover && is_mouse_button_down(MouseButton::Left) {
            Rect::new(r.x + 1.5, r.y + 1.5, r.w - 3.0, r.h - 3.0)
        } else {
            r
        };
        let radius = 10.0_f32.min(r.h / 2.0);
        match kind {
            Btn::Primary if enabled => {
                let (a, b) = if hover { (PINK_LIGHT, ACCENT_LIGHT) } else { (PINK, ACCENT) };
                grad_rrect(r.x, r.y, r.w, r.h, radius, a, b);
            }
            Btn::Flat if enabled && hover => rrect(r.x, r.y, r.w, r.h, radius, ACCENT),
            Btn::Flat => rrect(r.x, r.y, r.w, r.h, radius, PANEL3),
            _ => rrect(r.x, r.y, r.w, r.h, radius, if hover { PANEL3 } else { PANEL2 }),
        }
        if !label.is_empty() {
            let size = (r.h * 0.40).clamp(13.0, 22.0);
            self.text_center(
                label,
                r.x + r.w / 2.0,
                r.y + r.h / 2.0 + size * 0.36,
                size,
                if enabled { TEXT } else { MUTED },
                true,
            );
        }
        self.hit(hover)
    }

    fn toggle(&self, label: &str, r: Rect, selected: bool, enabled: bool) -> bool {
        let hover = enabled && self.hovered(r);
        if selected {
            grad_rrect(r.x, r.y, r.w, r.h, 10.0, PINK, ACCENT);
        } else {
            rrect(r.x, r.y, r.w, r.h, 10.0, if hover { PANEL3 } else { PANEL2 });
        }
        let color = if selected || enabled { TEXT } else { MUTED };
        self.text_center(label, r.x + r.w / 2.0, r.y + r.h / 2.0 + 5.5, 15.0, color, true);
        self.hit(hover && !selected)
    }

    fn switch(&self, r: Rect, on: bool, enabled: bool) -> bool {
        let hover = enabled && self.hovered(r);
        let bg = if on && enabled {
            ACCENT
        } else if hover {
            PANEL3
        } else {
            PANEL2
        };
        rrect(r.x, r.y, r.w, r.h, r.h / 2.0, bg);
        let knob_x = if on { r.x + r.w - r.h / 2.0 } else { r.x + r.h / 2.0 };
        draw_circle(knob_x, r.y + r.h / 2.0, r.h / 2.0 - 4.0, if enabled { TEXT } else { MUTED });
        self.hit(hover)
    }

    /// Text box. Clicking it gives it the keyboard.
    fn text_box(&mut self, r: Rect, value: &str, placeholder: &str, focus: Focus) {
        if self.clicked && !self.blocked {
            if self.hovered(r) {
                self.focus = focus;
            } else if self.focus == focus {
                self.focus = Focus::None;
            }
        }
        let focused = self.focus == focus;
        rrect(r.x, r.y, r.w, r.h, 10.0, PANEL2);
        if focused {
            draw_rectangle(r.x + 10.0, r.y + r.h - 2.0, r.w - 20.0, 2.0, ACCENT);
        }
        let ty = r.y + r.h / 2.0 + 6.0;
        if value.is_empty() && !focused {
            self.text(placeholder, r.x + 14.0, ty, 16.0, MUTED, false);
        } else {
            let shown = self.fit(value, 16.0, r.w - 30.0, false);
            self.text(&shown, r.x + 14.0, ty, 16.0, TEXT, false);
            if focused && (get_time() * 2.0) as i64 % 2 == 0 {
                let tw = self.tw(&shown, 16.0, false);
                draw_rectangle(r.x + 15.0 + tw, r.y + r.h / 2.0 - 10.0, 2.0, 20.0, TEXT);
            }
        }
    }

    /// Picture (from a link or a file) in a rounded box; shows the first letter until it loads.
    fn draw_icon(&self, key: Option<&str>, name: &str, x: f32, y: f32, size: f32) {
        rrect(x, y, size, size, 10.0, PANEL3);
        if let Some(key) = key {
            if let Some(tex) = self.icons.get(key) {
                draw_texture_ex(tex, x, y, WHITE, DrawTextureParams { dest_size: Some(vec2(size, size)), ..Default::default() });
                return;
            }
            request_icons(&self.shared, vec![key.to_string()]);
        }
        let initial = name.chars().next().unwrap_or('?').to_uppercase().to_string();
        let ts = size * 0.45;
        self.text_center(&initial, x + size / 2.0, y + size / 2.0 + ts * 0.36, ts, PINK, true);
    }

    /// Instance picture, or the OverDrive logo if it has none.
    fn draw_instance_image(&self, inst: Option<&Instance>, x: f32, y: f32, size: f32) {
        if let Some(key) = inst.and_then(instance_icon_key) {
            self.draw_icon(Some(&key), &inst.map(|i| i.name.clone()).unwrap_or_default(), x, y, size);
        } else {
            rrect(x, y, size, size, 14.0, PANEL2);
            let lw = size * 0.82;
            let lh = lw * 357.0 / 401.0;
            draw_texture_ex(
                &self.logo,
                x + (size - lw) / 2.0,
                y + (size - lh) / 2.0,
                WHITE,
                DrawTextureParams { dest_size: Some(vec2(lw, lh)), ..Default::default() },
            );
        }
    }

    fn scrollbar(&self, x: f32, y: f32, h: f32, scroll: usize, visible: usize, total: usize) {
        if total <= visible || total == 0 {
            return;
        }
        rrect(x, y, 4.0, h, 2.0, PANEL2);
        let thumb_h = (h * visible as f32 / total as f32).max(24.0);
        let max_scroll = (total - visible) as f32;
        let thumb_y = y + (h - thumb_h) * (scroll as f32 / max_scroll);
        rrect(x, thumb_y, 4.0, thumb_h, 2.0, ACCENT);
    }

    /// Mouse wheel over an area moves a list by rows.
    fn scroll_list(&self, area: Rect, scroll: usize, max_scroll: usize) -> usize {
        let mut s = scroll.min(max_scroll);
        if self.hovered(area) && self.wheel != 0.0 {
            let notches = if self.wheel.abs() > 20.0 { self.wheel / 120.0 } else { self.wheel };
            let rows = notches.abs().round().max(1.0) as usize;
            if self.wheel > 0.0 {
                s = s.saturating_sub(rows);
            } else {
                s = (s + rows).min(max_scroll);
            }
        }
        s
    }

    fn logout(&mut self) {
        auth::forget();
        update(&self.shared, |s| {
            s.account = None;
            s.head_png = None;
        });
        self.head = None;
        self.head_uuid.clear();
        self.account_menu = false;
    }

    /// Loads the installed list and searches the current tab.
    fn refresh_content(&mut self, st: &State) {
        let Some(inst) = st.instance().cloned() else { return };
        let installed = mods::load_installed(&instances::dir(&inst.id));
        update(&self.shared, |s| {
            s.installed = installed;
            s.mods_status.clear();
        });
        self.results_scroll = 0;
        self.installed_scroll = 0;
        if self.kind.needs_fabric() && !inst.fabric {
            return;
        }
        start_search(self.shared.clone(), self.source, st.cf_key.clone(), self.kind, self.search_query.clone(), inst.version, 0);
    }

    fn open_page(&mut self, page: Page, st: &State) {
        self.page = page;
        self.account_menu = false;
        self.focus = Focus::None;
        if page == Page::Shop {
            self.shop_scroll = 0.0;
            start_shop_load(self.shared.clone(), st.account.clone());
        }
        if page == Page::Skins && st.skin_profile.is_none() && !st.skin_busy {
            start_skin_load(self.shared.clone(), st.account.clone(), String::new());
        }
        self.inst_menu = false;
        if page == Page::Instances {
            if let Some(inst) = st.instance() {
                let installed = mods::load_installed(&instances::dir(&inst.id));
                update(&self.shared, |s| s.installed = installed);
            }
        }
        if page == Page::Mods {
            self.focus = Focus::Search;
            self.search_query = self.search_text.clone();
            self.refresh_content(st);
        }
    }

    fn select_instance(&mut self, index: usize, st: &State) {
        update(&self.shared, |s| {
            if index < s.instances.len() {
                s.selected = index;
                save_settings(s);
            }
        });
        if self.page == Page::Mods {
            let mut st2 = st.clone();
            st2.selected = index;
            self.refresh_content(&st2);
        }
        if self.page == Page::Instances {
            if let Some(inst) = st.instances.get(index) {
                let installed = mods::load_installed(&instances::dir(&inst.id));
                update(&self.shared, |s| s.installed = installed);
            }
            self.installed_scroll = 0;
        }
    }

    fn open_edit(&mut self, st: &State, new: bool) {
        let (id, name, version, fabric) = match (new, st.instance()) {
            (false, Some(i)) => (i.id.clone(), i.name.clone(), i.version.clone(), i.fabric),
            _ => (String::new(), "New instance".to_string(), st.versions.first().cloned().unwrap_or_default(), true),
        };
        let version_idx = st.versions.iter().position(|v| *v == version).unwrap_or(0);
        self.edit = Some(EditState {
            new,
            id,
            name,
            version_idx,
            version_fallback: version,
            fabric,
            icon_file: None,
            icon_reset: false,
            delete_armed: false,
        });
        self.focus = Focus::Name;
        self.account_menu = false;
        update(&self.shared, |s| s.picked_image = None);
    }

    // ----- top bar -----

    fn draw_topbar(&mut self, st: &State) {
        let w = screen_width();
        draw_rectangle(0.0, 0.0, w, TOP, TOPBAR);
        draw_line(0.0, TOP, w, TOP, 1.0, PANEL2);

        draw_texture_ex(
            &self.gauge,
            16.0,
            13.0,
            WHITE,
            DrawTextureParams { dest_size: Some(vec2(62.0, 38.0)), ..Default::default() },
        );
        self.text("OverDrive", 90.0, 42.0, 26.0, PINK, true);
        let ow = self.tw("OverDrive", 26.0, true);
        self.text("Client", 90.0 + ow + 8.0, 42.0, 26.0, TEXT, false);
        let cw = self.tw("Client", 26.0, false);
        let bx = 90.0 + ow + 8.0 + cw + 14.0;
        let bw = self.tw("BETA 7.0", 14.0, true) + 22.0;
        grad_rrect(bx, 20.0, bw, 26.0, 13.0, PINK, ACCENT);
        self.text("BETA 7.0", bx + 11.0, 38.0, 14.0, WHITE, true);

        // a newer version is on GitHub
        if let Some((_tag, page)) = &st.update_available {
            let label = "Update available";
            let uw = self.tw(label, 13.0, true) + 30.0;
            let ur = Rect::new(bx + bw + 10.0, 20.0, uw, 26.0);
            let hover = self.hovered(ur);
            rrect(ur.x, ur.y, ur.w, ur.h, 13.0, if hover { PANEL3 } else { PANEL2 });
            draw_circle(ur.x + 13.0, ur.y + 13.0, 4.0, Color::new(0.35, 0.95, 0.55, 1.0));
            self.text(label, ur.x + 22.0, ur.y + 18.0, 13.0, TEXT, true);
            if self.hit(hover) {
                open_url(page);
            }
        }

        // coins (left of the account box)
        if let Some(me) = &st.shop_me {
            let label = format!("{}", me.coins);
            let lw = self.tw(&label, 16.0, true) + 46.0;
            let cr = Rect::new(w - 266.0 - 12.0 - lw, 14.0, lw, 36.0);
            let hover = self.hovered(cr);
            rrect(cr.x, cr.y, cr.w, cr.h, 18.0, if hover { PANEL3 } else { PANEL2 });
            coin(cr.x + 18.0, cr.y + 18.0, 9.0);
            self.text(&label, cr.x + 34.0, cr.y + 24.0, 16.0, TEXT, true);
            if self.hit(hover) && self.page != Page::Shop {
                self.open_page(Page::Shop, st);
            }
        }

        // account box (top right)
        let r = Rect::new(w - 266.0, 10.0, 250.0, 44.0);
        match &st.account {
            Some(acc) => {
                let hover = self.hovered(r);
                rrect(r.x, r.y, r.w, r.h, 10.0, if hover || self.account_menu { PANEL3 } else { PANEL2 });
                match &self.head {
                    Some(tex) => draw_texture_ex(
                        tex,
                        r.x + 8.0,
                        r.y + 6.0,
                        WHITE,
                        DrawTextureParams { dest_size: Some(vec2(32.0, 32.0)), ..Default::default() },
                    ),
                    None => rrect(r.x + 8.0, r.y + 6.0, 32.0, 32.0, 6.0, ACCENT),
                }
                let name = self.fit(&acc.name, 17.0, 160.0, true);
                // name colour from the shop
                let name_color = st
                    .shop_me
                    .as_ref()
                    .and_then(|m| m.color.as_ref())
                    .and_then(|id| st.shop_items.iter().find(|i| &i.id == id))
                    .map(|i| Color::new(i.color.r, i.color.g, i.color.b, 1.0))
                    .unwrap_or(TEXT);
                self.text(&name, r.x + 50.0, r.y + 21.0, 17.0, name_color, true);
                let supporter = st.shop_me.as_ref().map(|m| m.supporter).unwrap_or(false);
                if supporter {
                    self.text("Supporter", r.x + 50.0, r.y + 37.0, 12.0, PINK, true);
                } else {
                    self.text("Microsoft account", r.x + 50.0, r.y + 37.0, 12.0, MUTED, false);
                }
                arrow(r.x + r.w - 20.0, r.y + r.h / 2.0, self.account_menu, MUTED);
                if self.hit(hover) {
                    self.account_menu = !self.account_menu;
                }
            }
            None => {
                let label = if st.busy && st.login_code.is_some() { "Logging in..." } else { "Login with Microsoft" };
                if self.button(label, r, Btn::Primary, !st.busy) {
                    start_login(self.shared.clone());
                }
            }
        }
    }

    fn draw_account_menu(&mut self, st: &State, menu: Rect) {
        let account_box = Rect::new(screen_width() - 266.0, 10.0, 250.0, 44.0);
        card(menu.x, menu.y, menu.w, menu.h, 12.0, Color::new(0.17, 0.12, 0.27, 0.97));
        if self.button("Shop", Rect::new(menu.x + 8.0, menu.y + 8.0, menu.w - 16.0, 40.0), Btn::Flat, true) {
            self.account_menu = false;
            self.open_page(Page::Shop, st);
        }
        let idle = !st.busy && !st.running;
        if self.button("Log out", Rect::new(menu.x + 8.0, menu.y + 56.0, menu.w - 16.0, 40.0), Btn::Flat, idle) {
            self.logout();
        }
        if self.clicked && !menu.contains(self.mouse) && !account_box.contains(self.mouse) {
            self.account_menu = false;
        }
    }

    // ----- sidebar -----

    fn draw_sidebar(&mut self, st: &State) {
        draw_rectangle(0.0, TOP, SIDE, screen_height() - TOP, SIDEBAR);
        let items = [(Page::Home, "Home"), (Page::Instances, "Instance"), (Page::Mods, "Mods & packs"), (Page::Skins, "Skins")];
        for (i, (page, label)) in items.iter().enumerate() {
            let r = Rect::new(10.0, TOP + 16.0 + i as f32 * 66.0, SIDE - 20.0, 56.0);
            self.side_item(st, r, *page, label);
        }
        let r = Rect::new(10.0, screen_height() - 16.0 - 56.0, SIDE - 20.0, 56.0);
        self.side_item(st, r, Page::Settings, "Settings");
    }

    fn side_item(&mut self, st: &State, r: Rect, page: Page, label: &str) {
        let active = self.page == page;
        let hover = self.hovered(r);
        if active {
            rrect(r.x, r.y, r.w, r.h, 12.0, PANEL2);
            rrect(0.0, r.y + 14.0, 4.0, r.h - 28.0, 2.0, PINK);
        } else if hover {
            rrect(r.x, r.y, r.w, r.h, 12.0, PANEL);
        }
        let c = if active {
            PINK
        } else if hover {
            TEXT
        } else {
            MUTED
        };
        let (cx, cy) = (r.x + r.w / 2.0, r.y + r.h / 2.0);
        match page {
            Page::Home => icon_play(cx, cy, c),
            Page::Instances => icon_instances(cx, cy, c),
            Page::Mods => icon_search(cx, cy, c),
            Page::Skins => icon_shirt(cx, cy, c),
            Page::Shop => icon_shop(cx, cy, c),
            Page::Settings => icon_gear(cx, cy, c),
        }
        if hover {
            self.tooltip = Some((label.to_string(), r.x + r.w + 12.0, cy));
        }
        if self.hit(hover && !active) {
            self.open_page(page, st);
        }
    }

    /// A player's face, cut out of their skin.
    fn draw_head(&self, uuid: &str, x: f32, y: f32, size: f32) {
        let key = format!("skin:https://mc-heads.net/skin/{uuid}");
        match self.icons.get(&key) {
            Some(tex) => {
                let k = tex.width() / 64.0;
                for (sx, sy) in [(8.0, 8.0), (40.0, 8.0)] {
                    draw_texture_ex(
                        tex,
                        x,
                        y,
                        WHITE,
                        DrawTextureParams {
                            dest_size: Some(vec2(size, size)),
                            source: Some(Rect::new(sx * k, sy * k, 8.0 * k, 8.0 * k)),
                            ..Default::default()
                        },
                    );
                }
            }
            None => {
                rrect(x, y, size, size, 4.0, PANEL3);
                if !uuid.is_empty() {
                    request_skins(&self.shared, vec![uuid.to_string()]);
                }
            }
        }
    }

    /// Play / Stop button (used on Home and the Instance page).
    fn play_button(&mut self, st: &State, pr: Rect) {
        let idle = !st.busy && !st.running;
        let inst = st.instance().cloned();
        let ready = inst.is_some() && !st.versions.is_empty();
        if st.running {
            let hover = self.hovered(pr);
            let (a, b) = if hover { (mix(STOP_A, WHITE, 0.15), mix(STOP_B, WHITE, 0.15)) } else { (STOP_A, STOP_B) };
            grad_rrect(pr.x, pr.y, pr.w, pr.h, 12.0, a, b);
            let label = if st.stop_requested { "STOPPING..." } else { "STOP" };
            self.text_center(label, pr.x + pr.w / 2.0, pr.y + pr.h / 2.0 + 8.0, 22.0, TEXT, true);
            if self.hit(hover && !st.stop_requested) {
                update(&self.shared, |s| s.stop_requested = true);
            }
            return;
        }
        if idle && ready && st.account.is_some() {
            // soft breathing glow behind Play
            let pulse = ((get_time() * 2.2).sin() as f32 + 1.0) * 0.5;
            for i in 1..=4 {
                let g = i as f32 * (3.0 + pulse * 2.0);
                let a = 0.07 * (1.0 - i as f32 / 5.0) * (0.6 + pulse * 0.4);
                rrect(pr.x - g, pr.y - g, pr.w + g * 2.0, pr.h + g * 2.0, 12.0 + g, Color::new(ACCENT.r, ACCENT.g, ACCENT.b, a));
            }
        }
        let label = if st.busy {
            "WORKING..."
        } else if st.account.is_none() {
            "LOGIN TO PLAY"
        } else {
            "PLAY"
        };
        if self.button(label, pr, Btn::Primary, idle && ready) {
            match (st.account.clone(), inst) {
                (Some(account), Some(inst)) => start_play(self.shared.clone(), account, inst, st.perf_mods, st.hud_mods, st.ram_mb),
                _ => start_login(self.shared.clone()),
            }
        }
    }

    /// Status line + progress bar.
    fn draw_status(&self, st: &State, x: f32, y: f32, w: f32) {
        if let Some(e) = &st.error {
            let e = self.fit(e, 14.0, w, false);
            self.text(&e, x, y, 14.0, ERR, false);
        } else if !st.status.is_empty() {
            let s = self.fit(&st.status, 14.0, w, false);
            self.text(&s, x, y, 14.0, MUTED, false);
        }
        if st.busy && st.error.is_none() {
            let by = y + 10.0;
            rrect(x, by, w, 6.0, 3.0, PANEL2);
            match st.progress {
                Some(p) => grad_rrect(x, by, (w * p.clamp(0.0, 1.0)).max(6.0), 6.0, 3.0, PINK, ACCENT),
                None => {
                    let seg = w * 0.25;
                    let t = (get_time() as f32 * 0.6).fract();
                    grad_rrect(x + (w - seg) * t, by, seg, 6.0, 3.0, PINK, ACCENT);
                }
            }
        }
    }

    // ----- home: instance + news on the left, friends on the right -----

    fn draw_home(&mut self, st: &State, x: f32, top: f32, w: f32, h: f32) {
        let fw = if w > 1100.0 { 310.0 } else { 260.0 };
        let mw = w - fw - GAP;

        let inst_h = 190.0;
        let news_h: f32 = CHANGELOG.iter().map(|e| news_card_height(e) + 14.0).sum();
        let credits_h = 168.0;
        let total_h = inst_h + 16.0 + news_h + 52.0 + credits_h + 8.0;
        let max_scroll = (total_h - h).max(0.0);

        // smooth scrolling: mouse wheel over the left side, Page Up / Page Down / Home / End
        if self.hovered(Rect::new(x, top, mw, h)) && self.wheel != 0.0 {
            let notches = if self.wheel.abs() > 20.0 { self.wheel / 120.0 } else { self.wheel };
            let notches = if notches.abs() < 1.0 { notches.signum() } else { notches };
            self.home_target -= notches * 140.0;
        }
        if !self.blocked && self.focus == Focus::None {
            if is_key_pressed(KeyCode::PageDown) {
                self.home_target += h * 0.8;
            }
            if is_key_pressed(KeyCode::PageUp) {
                self.home_target -= h * 0.8;
            }
            if is_key_pressed(KeyCode::End) {
                self.home_target = max_scroll;
            }
            if is_key_pressed(KeyCode::Home) {
                self.home_target = 0.0;
            }
        }
        self.home_target = self.home_target.clamp(0.0, max_scroll);
        let dt = get_frame_time().min(0.05);
        self.home_scroll += (self.home_target - self.home_scroll) * (dt * 14.0).min(1.0);
        if (self.home_target - self.home_scroll).abs() < 0.5 {
            self.home_scroll = self.home_target;
        }
        let y = top - self.home_scroll;

        self.draw_instance_card(st, x, y, mw, inst_h);

        // ----- launcher news -----
        let mut sy = y + inst_h + 16.0;
        self.text("Launcher news", x + 4.0, sy + 6.0, 22.0, TEXT, true);
        let nw = self.tw("Launcher news", 22.0, true);
        self.text("What's new in OverDrive Client", x + 14.0 + nw, sy + 5.0, 13.0, MUTED, false);
        sy += 22.0;
        for (i, entry) in CHANGELOG.iter().enumerate() {
            let ch = news_card_height(entry);
            card(x, sy, mw, ch, 14.0, PANEL);
            let bw = self.tw(entry.version, 13.0, true) + 22.0;
            if i == 0 {
                grad_rrect(x + 22.0, sy + 20.0, bw, 24.0, 12.0, PINK, ACCENT);
            } else {
                rrect(x + 22.0, sy + 20.0, bw, 24.0, 12.0, PANEL3);
            }
            self.text(entry.version, x + 33.0, sy + 37.0, 13.0, TEXT, true);
            if i == 0 {
                self.text("LATEST", x + 32.0 + bw, sy + 37.0, 11.0, PINK, true);
            }
            self.text_right(entry.date, x + mw - 22.0, sy + 37.0, 13.0, MUTED, false);
            self.text(entry.title, x + 22.0, sy + 72.0, 19.0, TEXT, true);
            for (j, item) in entry.items.iter().enumerate() {
                let iy = sy + 98.0 + j as f32 * 24.0;
                draw_circle(x + 30.0, iy - 5.0, 3.0, PINK);
                let item = self.fit(item, 14.0, mw - 70.0, false);
                self.text(&item, x + 42.0, iy, 14.0, TEXT, false);
            }
            sy += ch + 14.0;
        }

        // ----- credits -----
        sy += 24.0;
        self.text("Credits", x + 4.0, sy + 6.0, 22.0, TEXT, true);
        sy += 22.0;
        card(x, sy, mw, credits_h - 28.0, 14.0, PANEL);
        let rows = [
            ("Made by", "Choo0py and Pomlo_"),
            ("Launcher", concat!("OverDrive Client v", env!("CARGO_PKG_VERSION"), ", written in Rust")),
            ("Content", "Modrinth, Fabric, Iris and AppleSkin"),
            ("Minecraft", "Mojang Studios. OverDrive is not affiliated with Mojang or Microsoft."),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            let ry = sy + 34.0 + i as f32 * 26.0;
            self.text(k, x + 22.0, ry, 14.0, MUTED, true);
            let v = self.fit(v, 14.0, mw - 150.0, false);
            self.text(&v, x + 120.0, ry, 14.0, TEXT, false);
        }

        // scrollbar between the two columns
        if max_scroll > 0.0 {
            let bx = x + mw + GAP / 2.0 - 2.0;
            rrect(bx, top, 4.0, h, 2.0, PANEL);
            let thumb_h = (h * h / total_h).max(30.0);
            let thumb_y = top + (h - thumb_h) * (self.home_scroll / max_scroll);
            rrect(bx, thumb_y, 4.0, thumb_h, 2.0, ACCENT);
        }

        // friends column stays put (drawn last so it covers anything scrolled under it)
        self.draw_friends(st, x + mw + GAP, top, fw, h);
    }

    fn draw_instance_card(&mut self, st: &State, x: f32, y: f32, w: f32, h: f32) {
        rrect(x + 2.0, y + 6.0, w - 4.0, h, 14.0, SHADOW);
        grad_rrect(x, y, w, h, 14.0, HERO_GLOW, PANEL);
        let idle = !st.busy && !st.running;
        let inst = st.instance().cloned();
        let pic = h - 48.0;
        self.draw_instance_image(inst.as_ref(), x + 24.0, y + 24.0, pic);
        let tx = x + 24.0 + pic + 24.0;

        let pr = Rect::new(x + w - 24.0 - 210.0, y + 24.0, 210.0, 60.0);
        self.play_button(st, pr);

        let name = inst.as_ref().map(|i| i.name.clone()).unwrap_or_else(|| "Loading...".into());
        let name = self.fit(&name, 28.0, pr.x - tx - 20.0, true);
        self.text(&name, tx, y + 56.0, 28.0, TEXT, true);
        let last = st.last_played.clone().unwrap_or_else(|| "Never".into());
        let last = self.fit(&format!("Last played: {last}"), 15.0, pr.x - tx - 20.0, false);
        self.text(&last, tx, y + 84.0, 15.0, MUTED, false);
        if let Some(i) = &inst {
            let info = format!("Minecraft {}   |   {}", i.version, if i.fabric { "Fabric" } else { "Vanilla" });
            self.text(&info, tx, y + 108.0, 14.0, PINK, false);
        }

        let n = st.instances.len();
        let by = y + h - 24.0 - 36.0;
        if self.button("<", Rect::new(tx, by, 36.0, 36.0), Btn::Flat, idle && n > 1) {
            self.select_instance((st.selected + n - 1) % n, st);
        }
        if self.button(">", Rect::new(tx + 42.0, by, 36.0, 36.0), Btn::Flat, idle && n > 1) {
            self.select_instance((st.selected + 1) % n, st);
        }
        if self.button("Edit", Rect::new(tx + 88.0, by, 84.0, 36.0), Btn::Secondary, idle && inst.is_some()) {
            self.open_edit(st, false);
        }
        if self.button("New", Rect::new(tx + 180.0, by, 84.0, 36.0), Btn::Secondary, idle && !st.versions.is_empty()) {
            self.open_edit(st, true);
        }
        let sx = tx + 284.0;
        let sw = x + w - 24.0 - sx;
        if sw > 120.0 {
            self.draw_status(st, sx, by + 16.0, sw);
        }
    }

    fn draw_friends(&mut self, st: &State, x: f32, y: f32, w: f32, h: f32) {
        card(x, y, w, h, 14.0, PANEL);
        self.text("Friends", x + 18.0, y + 36.0, 20.0, TEXT, true);
        let Some(account) = st.account.clone() else {
            let lines = self.wrap("Log in with Microsoft to add friends.", 14.0, w - 36.0, false);
            for (i, l) in lines.iter().enumerate() {
                self.text(l, x + 18.0, y + 70.0 + i as f32 * 20.0, 14.0, MUTED, false);
            }
            return;
        };
        let soc = st.social.clone();

        // add friend (bottom)
        let by = y + h - 16.0 - 40.0;
        let ar = Rect::new(x + 14.0, by, w - 28.0 - 66.0, 40.0);
        let typed = self.friend_name.clone();
        self.text_box(ar, &typed, "Add friend (name)", Focus::AddFriend);
        let enter = self.focus == Focus::AddFriend && !self.blocked && is_key_pressed(KeyCode::Enter);
        let name = typed.trim().to_string();
        if (self.button("Add", Rect::new(ar.x + ar.w + 6.0, by, 60.0, 40.0), Btn::Primary, !name.is_empty()) || enter) && !name.is_empty() {
            let msg = format!("Friend request sent to {name}");
            start_social(self.shared.clone(), Some(account.clone()), Some(("/friends/add".into(), json!({ "name": name }))), msg);
            self.friend_name.clear();
        }
        if !st.social_status.is_empty() {
            let s = self.fit(&st.social_status, 12.0, w - 28.0, false);
            self.text(&s, x + 16.0, by - 10.0, 12.0, if st.social_error { ERR } else { PINK }, false);
        }

        let Some(soc) = soc else {
            let msg = if st.social_busy { "Loading friends..." } else { "Couldn't load friends yet." };
            self.text(msg, x + 18.0, y + 70.0, 14.0, MUTED, false);
            return;
        };
        let online = soc.friends.iter().filter(|f| f.online()).count();
        self.text(&format!("{online} of {} online", soc.friends.len()), x + 18.0, y + 56.0, 12.0, MUTED, false);

        enum Row {
            Label(String),
            Incoming(social::Person),
            Friend(social::Person),
            Outgoing(social::Person),
        }
        let mut rows = Vec::new();
        if !soc.incoming.is_empty() {
            rows.push(Row::Label(format!("REQUESTS ({})", soc.incoming.len())));
            rows.extend(soc.incoming.iter().cloned().map(Row::Incoming));
        }
        if !soc.friends.is_empty() {
            rows.push(Row::Label(format!("FRIENDS ({})", soc.friends.len())));
            rows.extend(soc.friends.iter().cloned().map(Row::Friend));
        }
        if !soc.outgoing.is_empty() {
            rows.push(Row::Label("SENT".to_string()));
            rows.extend(soc.outgoing.iter().cloned().map(Row::Outgoing));
        }

        let list_top = y + 70.0;
        let list_bottom = by - 26.0;
        let row_h = 50.0;
        let visible = (((list_bottom - list_top) / row_h).floor() as usize).max(1);
        let max_scroll = rows.len().saturating_sub(visible);
        self.friends_scroll = self.scroll_list(Rect::new(x, list_top, w, list_bottom - list_top), self.friends_scroll, max_scroll);

        // up / down arrows
        if max_scroll > 0 {
            let ur = Rect::new(x + w - 14.0 - 28.0 - 32.0, y + 16.0, 28.0, 28.0);
            let dr = Rect::new(x + w - 14.0 - 28.0, y + 16.0, 28.0, 28.0);
            if self.button("", ur, Btn::Flat, self.friends_scroll > 0) {
                self.friends_scroll = self.friends_scroll.saturating_sub(1);
            }
            arrow(ur.x + 14.0, ur.y + 14.0, true, TEXT);
            if self.button("", dr, Btn::Flat, self.friends_scroll < max_scroll) {
                self.friends_scroll = (self.friends_scroll + 1).min(max_scroll);
            }
            arrow(dr.x + 14.0, dr.y + 14.0, false, TEXT);
        }

        if rows.is_empty() {
            let lines = self.wrap(
                "No friends yet. Add someone by their Minecraft name below - they need OverDrive too.",
                14.0,
                w - 36.0,
                false,
            );
            for (i, l) in lines.iter().enumerate() {
                self.text(l, x + 18.0, list_top + 24.0 + i as f32 * 20.0, 14.0, MUTED, false);
            }
        }


        for (i, row) in rows.iter().enumerate().skip(self.friends_scroll).take(visible) {
            let ry = list_top + (i - self.friends_scroll) as f32 * row_h;
            let r = Rect::new(x + 8.0, ry, w - 16.0, row_h - 4.0);
            match row {
                Row::Label(t) => {
                    self.text(t, x + 18.0, ry + 34.0, 11.0, MUTED, true);
                }
                Row::Incoming(p) => {
                    rrect(r.x, r.y, r.w, r.h, 10.0, PANEL2);
                    self.draw_head(&p.uuid, r.x + 8.0, r.y + 7.0, 32.0);
                    let n = self.fit(&p.name, 14.0, r.w - 150.0, true);
                    self.text(&n, r.x + 48.0, r.y + 21.0, 14.0, TEXT, true);
                    self.text("wants to be friends", r.x + 48.0, r.y + 37.0, 11.0, MUTED, false);
                    if self.button("Yes", Rect::new(r.x + r.w - 98.0, r.y + 9.0, 50.0, 28.0), Btn::Primary, true) {
                        let msg = format!("You and {} are friends now", p.name);
                        start_social(self.shared.clone(), Some(account.clone()), Some(("/friends/accept".into(), json!({ "uuid": p.uuid }))), msg);
                    }
                    if self.button("No", Rect::new(r.x + r.w - 44.0, r.y + 9.0, 38.0, 28.0), Btn::Flat, true) {
                        start_social(self.shared.clone(), Some(account.clone()), Some(("/friends/decline".into(), json!({ "uuid": p.uuid }))), String::new());
                    }
                }
                Row::Friend(p) => {
                    let hover = self.hovered(r);
                    if hover {
                        rrect(r.x, r.y, r.w, r.h, 10.0, PANEL2);
                    }
                    self.draw_head(&p.uuid, r.x + 8.0, r.y + 7.0, 32.0);
                    let dot = match p.status.as_str() {
                        "playing" => PINK,
                        "online" => Color::new(0.35, 0.95, 0.55, 1.0),
                        _ => Color::new(0.45, 0.40, 0.55, 1.0),
                    };
                    draw_circle(r.x + 39.0, r.y + 37.0, 6.0, PANEL);
                    draw_circle(r.x + 39.0, r.y + 37.0, 4.0, dot);
                    let buttons_w = if hover { 40.0 } else { 0.0 };
                    let n = self.fit(&p.name, 14.0, r.w - 60.0 - buttons_w, true);
                    self.text(&n, r.x + 52.0, r.y + 21.0, 14.0, if p.online() { TEXT } else { MUTED }, true);
                    let (label, color) = status_label(p);
                    let label = self.fit(&label, 11.0, r.w - 60.0 - buttons_w, false);
                    self.text(&label, r.x + 52.0, r.y + 37.0, 11.0, color, false);
                    if hover {
                        let armed = self.remove_armed.as_deref() == Some(p.uuid.as_str());
                        if armed {
                            if self.button("Remove?", Rect::new(r.x + r.w - 86.0, r.y + 9.0, 80.0, 28.0), Btn::Flat, true) {
                                let msg = format!("Removed {}", p.name);
                                start_social(self.shared.clone(), Some(account.clone()), Some(("/friends/remove".into(), json!({ "uuid": p.uuid }))), msg);
                                self.remove_armed = None;
                            }
                        } else {
                            if self.button("x", Rect::new(r.x + r.w - 34.0, r.y + 9.0, 28.0, 28.0), Btn::Flat, true) {
                                self.remove_armed = Some(p.uuid.clone());
                            }
                        }
                    } else if self.remove_armed.as_deref() == Some(p.uuid.as_str()) {
                        self.remove_armed = None;
                    }
                }
                Row::Outgoing(p) => {
                    self.draw_head(&p.uuid, r.x + 8.0, r.y + 7.0, 32.0);
                    let n = self.fit(&p.name, 14.0, r.w - 140.0, true);
                    self.text(&n, r.x + 48.0, r.y + 21.0, 14.0, MUTED, true);
                    self.text("Request sent", r.x + 48.0, r.y + 37.0, 11.0, MUTED, false);
                    if self.button("Cancel", Rect::new(r.x + r.w - 72.0, r.y + 9.0, 66.0, 28.0), Btn::Flat, true) {
                        start_social(self.shared.clone(), Some(account.clone()), Some(("/friends/cancel".into(), json!({ "uuid": p.uuid }))), String::new());
                    }
                }
            }
        }
        self.scrollbar(x + w - 8.0, list_top, list_bottom - list_top, self.friends_scroll, visible, rows.len());
    }

    // ----- instance: picture, name, Play, settings, and what's installed -----

    fn draw_instances(&mut self, st: &State, x: f32, y: f32, w: f32, h: f32) {
        let Some(inst) = st.instance().cloned() else {
            card(x, y, w, h, 14.0, PANEL);
            self.text("Loading instances...", x + 22.0, y + 40.0, 16.0, MUTED, false);
            return;
        };
        let idle = !st.busy && !st.running;
        let dir = instances::dir(&inst.id);
        let hh = 164.0;

        // the ... menu sits on top of the page: keep clicks under it from reaching the page
        let dots = Rect::new(x + w - 20.0 - 40.0, y + 20.0, 40.0, 56.0);
        let menu = Rect::new(dots.x + dots.w - 210.0, dots.y + dots.h + 6.0, 210.0, 3.0 * 46.0 + 12.0);
        let was_blocked = self.blocked;
        if self.inst_menu && menu.contains(self.mouse) {
            self.blocked = true;
        }

        rrect(x + 2.0, y + 6.0, w - 4.0, hh, 14.0, SHADOW);
        grad_rrect(x, y, w, hh, 14.0, HERO_GLOW, PANEL);
        let pic = hh - 40.0;
        self.draw_instance_image(Some(&inst), x + 20.0, y + 20.0, pic);
        let tx = x + 20.0 + pic + 22.0;

        let gear = Rect::new(dots.x - 10.0 - 56.0, y + 20.0, 56.0, 56.0);
        let pr = Rect::new(gear.x - 12.0 - 190.0, y + 20.0, 190.0, 56.0);
        self.play_button(st, pr);
        if self.button("", gear, Btn::Secondary, idle) {
            self.open_edit(st, false);
        }
        icon_gear(gear.x + gear.w / 2.0, gear.y + gear.h / 2.0, if idle { TEXT } else { MUTED });
        if self.button("", dots, Btn::Secondary, true) {
            self.inst_menu = !self.inst_menu;
        }
        for i in 0..3 {
            draw_circle(dots.x + dots.w / 2.0, dots.y + 18.0 + i as f32 * 10.0, 2.6, TEXT);
        }

        let name = self.fit(&inst.name, 26.0, pr.x - tx - 16.0, true);
        self.text(&name, tx, y + 52.0, 26.0, TEXT, true);
        let last = st.last_played.clone().unwrap_or_else(|| "Never".into());
        let last = self.fit(&format!("Last played: {last}"), 15.0, pr.x - tx - 16.0, false);
        self.text(&last, tx, y + 80.0, 15.0, MUTED, false);
        let info = format!("Minecraft {}   |   {}", inst.version, if inst.fabric { "Fabric" } else { "Vanilla" });
        self.text(&info, tx, y + 104.0, 14.0, PINK, false);
        let n = st.instances.len();
        if self.button("<", Rect::new(tx, y + hh - 20.0 - 32.0, 32.0, 32.0), Btn::Flat, idle && n > 1) {
            self.select_instance((st.selected + n - 1) % n, st);
        }
        if self.button(">", Rect::new(tx + 38.0, y + hh - 20.0 - 32.0, 32.0, 32.0), Btn::Flat, idle && n > 1) {
            self.select_instance((st.selected + 1) % n, st);
        }
        self.text(&format!("{} of {}", st.selected + 1, n), tx + 82.0, y + hh - 30.0, 13.0, MUTED, false);
        let sw = x + w - 20.0 - (tx + 150.0);
        if sw > 120.0 {
            self.draw_status(st, tx + 150.0, y + hh - 34.0, sw);
        }

        // ----- what's installed -----
        let cy = y + hh + GAP;
        let ch = h - hh - GAP;
        card(x, cy, w, ch, 14.0, PANEL);
        let kind = self.kind;
        let tab_w = ((w - 40.0 - 400.0 - 30.0) / 4.0).clamp(100.0, 170.0);
        for (i, k) in Kind::ALL.iter().enumerate() {
            let r = Rect::new(x + 20.0 + i as f32 * (tab_w + 10.0), cy + 18.0, tab_w, 40.0);
            if self.toggle(k.label(), r, *k == kind, true) {
                self.kind = *k;
                self.installed_scroll = 0;
            }
        }
        let bx = x + w - 20.0;
        if self.button("Open folder", Rect::new(bx - 130.0, cy + 18.0, 130.0, 40.0), Btn::Flat, true) {
            let path = if kind == Kind::DataPack { dir.join("saves") } else { mods::folder(&dir, kind, None) };
            open_folder(&path);
        }
        let can_add = !(kind.needs_fabric() && !inst.fabric);
        if self.button("Upload", Rect::new(bx - 130.0 - 10.0 - 110.0, cy + 18.0, 110.0, 40.0), Btn::Secondary, can_add && !st.mods_busy) {
            start_upload(self.shared.clone(), kind, dir.clone(), inst.version.clone());
        }
        if self.button("+ Add more", Rect::new(bx - 130.0 - 10.0 - 110.0 - 10.0 - 140.0, cy + 18.0, 140.0, 40.0), Btn::Primary, can_add) {
            self.open_page(Page::Mods, st);
        }

        let list_top = cy + 76.0;
        let list_bottom = cy + ch - 34.0;
        if !can_add {
            rrect(x + 20.0, list_top, w - 40.0, 110.0, 12.0, PANEL2);
            self.text(&format!("{} need Fabric", kind.label()), x + 42.0, list_top + 40.0, 20.0, TEXT, true);
            self.text("This instance uses Vanilla. Switch it to Fabric to add these.", x + 42.0, list_top + 66.0, 14.0, MUTED, false);
            if self.button("Switch to Fabric", Rect::new(x + w - 42.0 - 180.0, list_top + 34.0, 180.0, 42.0), Btn::Primary, !st.running) {
                let id = inst.id.clone();
                update(&self.shared, |s| {
                    if let Some(i) = s.instances.iter_mut().find(|i| i.id == id) {
                        i.fabric = true;
                    }
                    instances::save(&s.instances);
                    save_settings(s);
                });
            }
        } else {
            let mine: Vec<&mods::InstalledMod> = st.installed.iter().filter(|m| m.kind() == kind).collect();
            let cols = if w > 900.0 { 2 } else { 1 };
            let gap = 12.0;
            let cw = (w - 40.0 - gap * (cols as f32 - 1.0)) / cols as f32;
            let rh = 58.0;
            let rows_visible = (((list_bottom - list_top + 8.0) / (rh + 8.0)).floor() as usize).max(1);
            let total_rows = mine.len().div_ceil(cols);
            let max_scroll = total_rows.saturating_sub(rows_visible);
            self.installed_scroll = self.scroll_list(Rect::new(x, list_top, w, list_bottom - list_top), self.installed_scroll, max_scroll);
            if mine.is_empty() {
                self.text(&format!("No {} in this instance yet.", kind.label().to_lowercase()), x + 22.0, list_top + 24.0, 16.0, TEXT, true);
                self.text("Press + Add more to get some from Modrinth, or Upload your own files.", x + 22.0, list_top + 48.0, 14.0, MUTED, false);
            }
            for (i, m) in mine.iter().enumerate() {
                let row = i / cols;
                if row < self.installed_scroll || row >= self.installed_scroll + rows_visible {
                    continue;
                }
                let rx = x + 20.0 + (i % cols) as f32 * (cw + gap);
                let ry = list_top + (row - self.installed_scroll) as f32 * (rh + 8.0);
                rrect(rx, ry, cw, rh, 10.0, PANEL2);
                self.draw_icon(m.icon_url.as_deref(), &m.title, rx + 8.0, ry + 8.0, 42.0);
                let title = self.fit(&m.title, 15.0, cw - 160.0, true);
                self.text(&title, rx + 60.0, ry + 26.0, 15.0, TEXT, true);
                let note = match (&m.world, m.is_local()) {
                    (Some(world), _) => format!("World: {world}"),
                    (None, true) => "Your file".to_string(),
                    (None, false) => "From Modrinth".to_string(),
                };
                let note = self.fit(&note, 12.0, cw - 160.0, false);
                self.text(&note, rx + 60.0, ry + 44.0, 12.0, MUTED, false);
                if self.button("Remove", Rect::new(rx + cw - 92.0, ry + 13.0, 82.0, 32.0), Btn::Flat, !st.mods_busy) {
                    let list = mods::remove(&dir, m);
                    let title = m.title.clone();
                    update(&self.shared, |s| {
                        s.mods_status = format!("Removed {title}");
                        s.mods_status_error = false;
                        s.installed = list;
                    });
                }
            }
            self.scrollbar(x + w - 10.0, list_top, list_bottom - list_top, self.installed_scroll, rows_visible, total_rows);
        }
        if !st.mods_status.is_empty() {
            let s = self.fit(&st.mods_status, 13.0, w - 44.0, false);
            self.text(&s, x + 22.0, cy + ch - 12.0, 13.0, if st.mods_status_error { ERR } else { MUTED }, false);
        }

        // the ... menu
        self.blocked = was_blocked;
        if self.inst_menu {
            card(menu.x, menu.y, menu.w, menu.h, 12.0, Color::new(0.17, 0.12, 0.27, 0.98));
            let items = ["New instance", "Edit instance", "Open instance folder"];
            for (i, label) in items.iter().enumerate() {
                let r = Rect::new(menu.x + 6.0, menu.y + 6.0 + i as f32 * 46.0, menu.w - 12.0, 40.0);
                if self.button(label, r, Btn::Flat, idle || i == 2) {
                    self.inst_menu = false;
                    match i {
                        0 => self.open_edit(st, true),
                        1 => self.open_edit(st, false),
                        _ => open_folder(&dir),
                    }
                }
            }
            if self.clicked && !menu.contains(self.mouse) && !dots.contains(self.mouse) {
                self.inst_menu = false;
            }
        }
    }

    // ----- mods / texture packs / shaders / data packs (Modrinth or CurseForge) -----

    fn draw_mods(&mut self, st: &State, x: f32, y: f32, w: f32, h: f32) {
        card(x, y, w, h, 14.0, PANEL);
        let Some(inst) = st.instance().cloned() else {
            self.text("Loading instances...", x + 22.0, y + 40.0, 16.0, MUTED, false);
            return;
        };
        let dir = instances::dir(&inst.id);
        let version = inst.version.clone();
        let kind = self.kind;
        let source = self.source;

        // Modrinth | CurseForge
        let mut sx = x + 22.0;
        for src in [mods::Source::Modrinth, mods::Source::CurseForge] {
            let label = src.label();
            let bw = self.tw(label, 15.0, true) + 50.0;
            let r = Rect::new(sx, y + 16.0, bw, 38.0);
            let active = src == source;
            let hover = self.hovered(r) && !st.mods_busy;
            if active {
                rrect(r.x, r.y, r.w, r.h, 10.0, PANEL3);
            } else if hover {
                rrect(r.x, r.y, r.w, r.h, 10.0, PANEL2);
            }
            let dot = match src {
                mods::Source::Modrinth => Color::new(0.11, 0.85, 0.42, 1.0),
                mods::Source::CurseForge => Color::new(0.95, 0.39, 0.21, 1.0),
            };
            let c = if active { dot } else { Color::new(dot.r, dot.g, dot.b, 0.45) };
            draw_circle(r.x + 20.0, r.y + 19.0, 9.0, c);
            draw_circle(r.x + 20.0, r.y + 19.0, 4.0, if active { PANEL3 } else { PANEL });
            self.text(label, r.x + 36.0, r.y + 25.0, 15.0, if active { TEXT } else { MUTED }, true);
            if self.hit(hover && !active) {
                self.source = src;
                self.refresh_content(st);
            }
            sx += bw + 6.0;
        }
        let sub = format!(
            "Adding to {}  -  Minecraft {}  -  {}",
            inst.name,
            inst.version,
            if inst.fabric { "Fabric" } else { "Vanilla" }
        );
        let sub = self.fit(&sub, 13.0, x + w - 22.0 - sx - 20.0, false);
        self.text_right(&sub, x + w - 22.0, y + 40.0, 13.0, MUTED, false);

        // tabs with icons + search
        let ty = y + 66.0;
        let tab_w = ((w - 44.0 - 16.0 - 110.0 - 260.0 - 30.0) / 4.0).clamp(118.0, 170.0);
        for (i, k) in Kind::ALL.iter().enumerate() {
            let r = Rect::new(x + 22.0 + i as f32 * (tab_w + 10.0), ty, tab_w, 42.0);
            let active = *k == kind;
            let hover = self.hovered(r) && !st.mods_busy;
            if active {
                grad_rrect(r.x, r.y, r.w, r.h, 10.0, PINK, ACCENT);
            } else {
                rrect(r.x, r.y, r.w, r.h, 10.0, if hover { PANEL3 } else { PANEL2 });
            }
            let c = if active { WHITE } else if hover { TEXT } else { MUTED };
            let label = k.label();
            let lw = self.tw(label, 14.0, true);
            let cx = r.x + (r.w - lw - 26.0) / 2.0;
            kind_icon(*k, cx + 9.0, r.y + 21.0, c);
            self.text(label, cx + 26.0, r.y + 26.0, 14.0, c, true);
            if self.hit(hover && !active) {
                self.kind = *k;
                self.refresh_content(st);
            }
        }
        let tx = x + 22.0 + 4.0 * (tab_w + 10.0) + 6.0;
        let sr = Rect::new(tx, ty, x + w - 22.0 - 110.0 - 10.0 - tx, 42.0);
        let search_text = self.search_text.clone();
        self.text_box(sr, &search_text, &format!("Search {}...", kind.label().to_lowercase()), Focus::Search);
        let enter = self.focus == Focus::Search && !self.blocked && is_key_pressed(KeyCode::Enter);
        let go = self.button("Search", Rect::new(sr.x + sr.w + 10.0, ty, 110.0, 42.0), Btn::Primary, !st.mods_busy);
        if (go || enter) && !st.mods_busy {
            self.search_query = self.search_text.clone();
            self.results_scroll = 0;
            start_search(self.shared.clone(), source, st.cf_key.clone(), kind, self.search_query.clone(), version.clone(), 0);
        }

        let gy = ty + 58.0;
        if kind.needs_fabric() && !inst.fabric {
            rrect(x + 22.0, gy, w - 44.0, 120.0, 12.0, PANEL2);
            self.text(&format!("{} need Fabric", kind.label()), x + 44.0, gy + 40.0, 20.0, TEXT, true);
            self.text(
                &format!("\"{}\" uses Vanilla. Switch it to Fabric to add {}.", inst.name, kind.label().to_lowercase()),
                x + 44.0,
                gy + 66.0,
                14.0,
                MUTED,
                false,
            );
            if self.button("Switch to Fabric", Rect::new(x + w - 44.0 - 180.0, gy + 40.0, 180.0, 42.0), Btn::Primary, !st.running) {
                let id = inst.id.clone();
                update(&self.shared, |s| {
                    if let Some(i) = s.instances.iter_mut().find(|i| i.id == id) {
                        i.fabric = true;
                    }
                    instances::save(&s.instances);
                    save_settings(s);
                });
                let mut st2 = st.clone();
                if let Some(i) = st2.instances.get_mut(st2.selected) {
                    i.fabric = true;
                }
                self.refresh_content(&st2);
            }
            return;
        }
        // cards
        let same = st.results_kind == Some(kind) && st.results_source == Some(source);
        let results: &[mods::Hit] = if same { &st.search_results } else { &[] };
        let gb = y + h - 62.0;
        let gap = 16.0;
        let cols = (((w - 44.0 + gap) / (290.0 + gap)).floor() as usize).max(1);
        let cw = (w - 44.0 - gap * (cols as f32 - 1.0)) / cols as f32;
        let card_h = 232.0;
        let rows_visible = (((gb - gy + gap) / (card_h + gap)).floor() as usize).max(1);
        let total_rows = results.len().div_ceil(cols);
        let max_scroll = total_rows.saturating_sub(rows_visible);
        self.results_scroll = self.scroll_list(Rect::new(x, gy, w, gb - gy), self.results_scroll, max_scroll);
        for (i, hit) in results.iter().enumerate() {
            let row = i / cols;
            if row < self.results_scroll || row >= self.results_scroll + rows_visible {
                continue;
            }
            let cx = x + 22.0 + (i % cols) as f32 * (cw + gap);
            let cy = gy + (row - self.results_scroll) as f32 * (card_h + gap);
            let installed = kind != Kind::DataPack && st.installed.iter().any(|m| m.project_id == hit.id);
            self.mod_card(st, hit, Rect::new(cx, cy, cw, card_h), installed, &dir, &version, kind, source);
        }
        if results.is_empty() {
            let msg = if st.mods_busy {
                format!("Loading from {}...", source.label())
            } else {
                "Nothing found. Try another search.".to_string()
            };
            self.text(&msg, x + 24.0, gy + 30.0, 15.0, MUTED, false);
        }
        self.scrollbar(x + w - 10.0, gy, gb - gy, self.results_scroll, rows_visible, total_rows);

        // status + <- Page ->
        if !st.mods_status.is_empty() {
            let status = self.fit(&st.mods_status, 13.0, w * 0.3, false);
            self.text(&status, x + 24.0, y + h - 28.0, 13.0, if st.mods_status_error { ERR } else { MUTED }, false);
        }
        let page_size = mods::PAGE_SIZE;
        let total = if same { st.search_total } else { 0 };
        let offset = if same { st.search_offset } else { 0 };
        let page = offset / page_size + 1;
        let pages = total.div_ceil(page_size).max(1);
        let py = y + h - 50.0;
        let mid = x + w / 2.0;
        if self.button("<", Rect::new(mid - 120.0, py, 44.0, 36.0), Btn::Secondary, offset > 0 && !st.mods_busy) {
            self.results_scroll = 0;
            start_search(self.shared.clone(), source, st.cf_key.clone(), kind, self.search_query.clone(), version.clone(), offset - page_size);
        }
        self.text_center(&format!("Page {page} of {pages}"), mid, py + 24.0, 15.0, TEXT, true);
        let has_next = offset + page_size < total;
        if self.button(">", Rect::new(mid + 76.0, py, 44.0, 36.0), Btn::Secondary, has_next && !st.mods_busy) {
            self.results_scroll = 0;
            start_search(self.shared.clone(), source, st.cf_key.clone(), kind, self.search_query.clone(), version.clone(), offset + page_size);
        }
    }

    /// A Modrinth-style card: blurred banner with the icon, name, author, text, downloads, button.
    #[allow(clippy::too_many_arguments)]
    fn mod_card(&mut self, st: &State, hit: &mods::Hit, r: Rect, installed: bool, dir: &Path, version: &str, kind: Kind, source: mods::Source) {
        let hover = self.hovered(r);
        rrect(r.x + 1.0, r.y + 4.0, r.w - 2.0, r.h, 14.0, SHADOW);
        rrect(r.x, r.y, r.w, r.h, 14.0, if hover { PANEL3 } else { PANEL2 });
        // banner
        let bh = 92.0;
        let tint = hit
            .color
            .map(|c| Color::from_rgba(((c >> 16) & 255) as u8, ((c >> 8) & 255) as u8, (c & 255) as u8, 255))
            .unwrap_or(ACCENT);
        grad_rrect(r.x, r.y, r.w, bh, 14.0, mix(tint, PANEL, 0.55), mix(tint, PANEL, 0.8));
        draw_rectangle(r.x, r.y + bh - 14.0, r.w, 14.0, mix(tint, PANEL, 0.8));
        if let Some(url) = &hit.icon_url {
            if let Some(tex) = self.icons.get(url) {
                // big, soft copy of the icon behind (blurry because it's stretched)
                draw_texture_ex(
                    tex,
                    r.x,
                    r.y,
                    Color::new(1.0, 1.0, 1.0, 0.28),
                    DrawTextureParams {
                        dest_size: Some(vec2(r.w, bh)),
                        source: Some(Rect::new(0.0, 40.0, 128.0, 48.0)),
                        ..Default::default()
                    },
                );
            }
        }
        draw_rectangle(r.x, r.y + bh - 1.0, r.w, 1.0, Color::new(0.0, 0.0, 0.0, 0.25));
        self.draw_icon(hit.icon_url.as_deref(), &hit.title, r.x + r.w / 2.0 - 32.0, r.y + bh / 2.0 - 32.0, 64.0);

        // text
        let tx = r.x + 16.0;
        let title = self.fit(&hit.title, 18.0, r.w - 32.0, true);
        self.text(&title, tx, r.y + bh + 30.0, 18.0, TEXT, true);
        if !hit.author.is_empty() {
            let by = self.fit(&format!("by {}", hit.author), 13.0, r.w - 32.0, false);
            self.text(&by, tx, r.y + bh + 50.0, 13.0, MUTED, false);
        }
        let lines = self.wrap(&hit.description, 13.0, r.w - 32.0, false);
        for (j, l) in lines.iter().take(2).enumerate() {
            let l = if j == 1 && lines.len() > 2 { self.fit(&format!("{l}..."), 13.0, r.w - 32.0, false) } else { l.clone() };
            self.text(&l, tx, r.y + bh + 74.0 + j as f32 * 18.0, 13.0, mix(TEXT, MUTED, 0.4), false);
        }
        // bottom row
        let by = r.y + r.h - 34.0;
        icon_download(tx + 6.0, by + 14.0, MUTED);
        let downloads = if hit.downloads >= 1_000_000 {
            format!("{:.1}M", hit.downloads as f64 / 1_000_000.0)
        } else if hit.downloads >= 1_000 {
            format!("{}K", hit.downloads / 1_000)
        } else {
            hit.downloads.to_string()
        };
        self.text(&downloads, tx + 18.0, by + 19.0, 13.0, MUTED, false);
        let label = if installed {
            "Installed"
        } else if kind == Kind::DataPack {
            "Add"
        } else {
            "Install"
        };
        let br = Rect::new(r.x + r.w - 16.0 - 104.0, by, 104.0, 28.0);
        if installed {
            rrect(br.x, br.y, br.w, br.h, 14.0, Color::new(ACCENT.r, ACCENT.g, ACCENT.b, 0.18));
            self.text_center("Installed", br.x + br.w / 2.0, br.y + 19.0, 13.0, PINK, true);
        } else if self.button(label, br, Btn::Primary, !st.mods_busy) {
            if kind == Kind::DataPack {
                update(&self.shared, |s| s.pending_datapack = Some(PendingPack::Hit(hit.clone())));
                self.world_scroll = 0;
            } else {
                start_install(self.shared.clone(), st.cf_key.clone(), kind, hit.clone(), dir.to_path_buf(), version.to_string(), None);
            }
        }
        let _ = source;
    }

    // ----- shop -----

    fn draw_shop(&mut self, st: &State, x: f32, y: f32, w: f32, h: f32) {
        card(x, y, w, h, 14.0, PANEL);
        self.text("Shop", x + 22.0, y + 40.0, 26.0, TEXT, true);
        let tw = self.tw("Shop", 26.0, true);
        self.text("Support OverDrive and unlock badges and name colours", x + 36.0 + tw, y + 39.0, 14.0, MUTED, false);

        // balance (top right)
        if let Some(me) = &st.shop_me {
            let label = format!("{} coins", me.coins);
            let bw = self.tw(&label, 18.0, true) + 56.0;
            rrect(x + w - 22.0 - bw, y + 14.0, bw, 42.0, 21.0, PANEL2);
            coin(x + w - 22.0 - bw + 22.0, y + 35.0, 11.0);
            self.text(&label, x + w - 22.0 - bw + 42.0, y + 42.0, 18.0, TEXT, true);
        }

        let inner_x = x + 22.0;
        let inner_w = w - 44.0;

        if !shop::configured() {
            let py = y + 80.0;
            rrect(inner_x, py, inner_w, 170.0, 12.0, PANEL2);
            self.text("The shop isn't connected yet", inner_x + 22.0, py + 40.0, 20.0, TEXT, true);
            let lines = [
                "To sell coins and Supporter you need a Tebex store and the OverDrive shop server.",
                "Follow SHOP-SETUP.md in the OverDriveClient-Rust folder, then put your two links",
                "in src\\shop.rs and run Run OverDrive.bat again.",
            ];
            for (i, l) in lines.iter().enumerate() {
                self.text(l, inner_x + 22.0, py + 72.0 + i as f32 * 22.0, 14.0, MUTED, false);
            }
            if self.button("Open setup guide", Rect::new(inner_x + inner_w - 22.0 - 200.0, py + 20.0, 200.0, 42.0), Btn::Primary, true) {
                if let Ok(exe) = std::env::current_exe() {
                    // target\release\overdrive-client.exe -> project folder
                    if let Some(project) = exe.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
                        open_url(&project.join("SHOP-SETUP.md").display().to_string());
                    }
                }
            }
            return;
        }

        let Some(account) = st.account.clone() else {
            let py = y + 80.0;
            rrect(inner_x, py, inner_w, 120.0, 12.0, PANEL2);
            self.text("Log in to use the shop", inner_x + 22.0, py + 44.0, 20.0, TEXT, true);
            self.text("Your coins and items are saved to your Minecraft account.", inner_x + 22.0, py + 72.0, 14.0, MUTED, false);
            if self.button("Login", Rect::new(inner_x + inner_w - 22.0 - 160.0, py + 38.0, 160.0, 44.0), Btn::Primary, !st.busy) {
                start_login(self.shared.clone());
            }
            return;
        };

        // status line
        let status_y = y + h - 22.0;
        if !st.shop_status.is_empty() {
            let status = self.fit(&st.shop_status, 14.0, inner_w, false);
            self.text(&status, inner_x, status_y, 14.0, if st.shop_error { ERR } else { MUTED }, false);
        }
        if st.shop_waiting {
            let t = (get_time() as f32 * 0.6).fract();
            rrect(inner_x, status_y - 30.0, inner_w, 5.0, 2.5, PANEL2);
            grad_rrect(inner_x + (inner_w - inner_w * 0.25) * t, status_y - 30.0, inner_w * 0.25, 5.0, 2.5, PINK, ACCENT);
        }

        // scrolling area
        let top = y + 72.0;
        let view_h = h - 72.0 - 50.0;
        let coins = st.shop_me.as_ref().map(|m| m.coins).unwrap_or(0);
        let me = st.shop_me.clone().unwrap_or_default();

        let pcols = ((inner_w + 16.0) / (216.0)).floor().max(1.0) as usize;
        let prows = st.shop_packages.len().div_ceil(pcols).max(1);
        let icols = ((inner_w + 16.0) / (196.0)).floor().max(1.0) as usize;
        let irows = st.shop_items.len().div_ceil(icols).max(1);
        let content_h = 40.0 + prows as f32 * 246.0 + 60.0 + irows as f32 * 196.0;
        let max_scroll = (content_h - view_h).max(0.0);
        if self.hovered(Rect::new(x, top, w, view_h)) && self.wheel != 0.0 {
            let notches = if self.wheel.abs() > 20.0 { self.wheel / 120.0 } else { self.wheel };
            let notches = if notches.abs() < 1.0 { notches.signum() } else { notches };
            self.shop_scroll -= notches * 100.0;
        }
        self.shop_scroll = self.shop_scroll.clamp(0.0, max_scroll);
        let visible = |yy: f32, hh: f32| yy + hh > top && yy < top + view_h;
        let mut sy = top - self.shop_scroll;

        // ----- buy with real money -----
        if visible(sy, 30.0) {
            self.text("GET COINS & SUPPORTER", inner_x, sy + 14.0, 12.0, MUTED, true);
            self.text("Paid securely through Tebex", inner_x + 190.0, sy + 14.0, 12.0, PINK, false);
        }
        sy += 30.0;
        if st.shop_packages.is_empty() {
            if visible(sy, 30.0) {
                let msg = if !shop::tebex_ready() {
                    "Coin packs and Supporter are coming soon."
                } else if st.shop_busy {
                    "Loading..."
                } else {
                    "No packages yet. Add some in your Tebex store."
                };
                self.text(msg, inner_x, sy + 24.0, 14.0, MUTED, false);
            }
        }
        for (i, p) in st.shop_packages.iter().enumerate() {
            let (cw, ch) = (200.0, 230.0);
            let cx = inner_x + (i % pcols) as f32 * 216.0;
            let cy = sy + (i / pcols) as f32 * 246.0;
            if !visible(cy, ch) {
                continue;
            }
            let supporter_pack = p.name.to_lowercase().contains("supporter");
            card(cx, cy, cw, ch, 14.0, PANEL2);
            if supporter_pack {
                rrect(cx, cy, cw, 4.0, 2.0, PINK);
            }
            match &p.image {
                Some(url) => self.draw_icon(Some(url), &p.name, cx + 50.0, cy + 18.0, 100.0),
                None => {
                    rrect(cx + 50.0, cy + 18.0, 100.0, 100.0, 14.0, PANEL3);
                    if supporter_pack {
                        self.text_center("S", cx + 100.0, cy + 86.0, 54.0, PINK, true);
                    } else {
                        coin(cx + 100.0, cy + 68.0, 34.0);
                    }
                }
            }
            let name = self.fit(&p.name, 16.0, cw - 20.0, true);
            self.text_center(&name, cx + cw / 2.0, cy + 144.0, 16.0, TEXT, true);
            self.text_center(&p.price, cx + cw / 2.0, cy + 168.0, 15.0, PINK, true);
            let owned = supporter_pack && me.supporter;
            let label = if owned { "You're a Supporter" } else { "Buy" };
            if self.button(label, Rect::new(cx + 14.0, cy + ch - 50.0, cw - 28.0, 38.0), Btn::Primary, !owned && !st.shop_busy) {
                start_shop_checkout(self.shared.clone(), account.clone(), p.clone());
            }
        }
        sy += prows as f32 * 246.0 + 20.0;

        // ----- spend coins -----
        if visible(sy, 30.0) {
            self.text("SPEND COINS", inner_x, sy + 14.0, 12.0, MUTED, true);
        }
        sy += 30.0;
        for (i, item) in st.shop_items.iter().enumerate() {
            let (cw, ch) = (180.0, 180.0);
            let cx = inner_x + (i % icols) as f32 * 196.0;
            let cy = sy + (i / icols) as f32 * 196.0;
            if !visible(cy, ch) {
                continue;
            }
            let color = Color::new(item.color.r, item.color.g, item.color.b, 1.0);
            card(cx, cy, cw, ch, 14.0, PANEL2);
            // preview
            if item.kind == "color" {
                rrect(cx + 14.0, cy + 14.0, cw - 28.0, 56.0, 10.0, PANEL3);
                let name = self.fit(&account.name, 18.0, cw - 40.0, true);
                self.text_center(&name, cx + cw / 2.0, cy + 49.0, 18.0, color, true);
            } else {
                draw_circle(cx + cw / 2.0, cy + 42.0, 26.0, mix(color, BG, 0.55));
                draw_circle(cx + cw / 2.0, cy + 42.0, 18.0, color);
                let letter = item.name.chars().next().unwrap_or('?').to_string();
                self.text_center(&letter, cx + cw / 2.0, cy + 49.0, 18.0, BG, true);
            }
            let name = self.fit(&item.name, 15.0, cw - 20.0, true);
            self.text_center(&name, cx + cw / 2.0, cy + 98.0, 15.0, TEXT, true);

            let owned = me.owned.contains(&item.id);
            let equipped = (item.kind == "badge" && me.badge.as_deref() == Some(item.id.as_str()))
                || (item.kind == "color" && me.color.as_deref() == Some(item.id.as_str()));
            if !owned {
                coin(cx + cw / 2.0 - 30.0, cy + 118.0, 7.0);
                self.text(&format!("{}", item.price), cx + cw / 2.0 - 18.0, cy + 123.0, 14.0, TEXT, true);
            } else {
                self.text_center(if equipped { "Equipped" } else { "Owned" }, cx + cw / 2.0, cy + 123.0, 13.0, PINK, true);
            }
            let br = Rect::new(cx + 14.0, cy + ch - 46.0, cw - 28.0, 34.0);
            if !owned {
                let can = coins >= item.price && !st.shop_busy;
                if self.button(if coins >= item.price { "Buy" } else { "Need more coins" }, br, Btn::Primary, can) {
                    start_shop_buy(self.shared.clone(), account.clone(), item.clone());
                }
            } else if equipped {
                if self.button("Take off", br, Btn::Secondary, !st.shop_busy) {
                    start_shop_equip(self.shared.clone(), account.clone(), item.kind.clone(), None);
                }
            } else if self.button("Equip", br, Btn::Flat, !st.shop_busy) {
                start_shop_equip(self.shared.clone(), account.clone(), item.kind.clone(), Some(item.id.clone()));
            }
        }

        // keep the scrolled content under the header line
        if max_scroll > 0.0 {
            let bx = x + w - 10.0;
            rrect(bx, top, 4.0, view_h, 2.0, PANEL2);
            let thumb_h = (view_h * view_h / content_h).max(30.0);
            let thumb_y = top + (view_h - thumb_h) * (self.shop_scroll / max_scroll);
            rrect(bx, thumb_y, 4.0, thumb_h, 2.0, ACCENT);
        }
    }

    // ----- skins -----

    /// Draws a skin from the front, like the player standing facing you.
    fn draw_skin_figure(tex: &Texture2D, slim: bool, ox: f32, oy: f32, u: f32) {
        let tall = tex.height() >= 64.0;
        let k = tex.width() / 64.0; // HD skins
        let part = |sx: f32, sy: f32, sw: f32, sh: f32, dx: f32, dy: f32, flip: bool| {
            draw_texture_ex(
                tex,
                ox + dx * u,
                oy + dy * u,
                WHITE,
                DrawTextureParams {
                    dest_size: Some(vec2(sw * u, sh * u)),
                    source: Some(Rect::new(sx * k, sy * k, sw * k, sh * k)),
                    flip_x: flip,
                    ..Default::default()
                },
            )
        };
        let a = if slim { 3.0 } else { 4.0 };
        // legs
        part(4.0, 20.0, 4.0, 12.0, 4.0, 20.0, false);
        if tall {
            part(20.0, 52.0, 4.0, 12.0, 8.0, 20.0, false);
        } else {
            part(4.0, 20.0, 4.0, 12.0, 8.0, 20.0, true);
        }
        // body + arms
        part(20.0, 20.0, 8.0, 12.0, 4.0, 8.0, false);
        part(44.0, 20.0, a, 12.0, 4.0 - a, 8.0, false);
        if tall {
            part(36.0, 52.0, a, 12.0, 12.0, 8.0, false);
        } else {
            part(44.0, 20.0, a, 12.0, 12.0, 8.0, true);
        }
        // head
        part(8.0, 8.0, 8.0, 8.0, 4.0, 0.0, false);
        // outer layers
        if tall {
            part(4.0, 36.0, 4.0, 12.0, 4.0, 20.0, false);
            part(4.0, 52.0, 4.0, 12.0, 8.0, 20.0, false);
            part(20.0, 36.0, 8.0, 12.0, 4.0, 8.0, false);
            part(44.0, 36.0, a, 12.0, 4.0 - a, 8.0, false);
            part(52.0, 52.0, a, 12.0, 12.0, 8.0, false);
        }
        part(40.0, 8.0, 8.0, 8.0, 4.0, 0.0, false);
    }

    fn draw_skins(&mut self, st: &State, x: f32, y: f32, w: f32, h: f32) {
        let Some(account) = st.account.clone() else {
            card(x, y, w, h, 14.0, PANEL);
            self.text("Skins", x + 22.0, y + 40.0, 26.0, TEXT, true);
            self.text("Log in with Microsoft to change your skin and cape.", x + 22.0, y + 72.0, 15.0, MUTED, false);
            if self.button("Login", Rect::new(x + 22.0, y + 92.0, 160.0, 42.0), Btn::Primary, !st.busy) {
                start_login(self.shared.clone());
            }
            return;
        };
        let busy = st.skin_busy;
        let ok = !busy && !st.running;
        let profile = st.skin_profile.clone().unwrap_or_default();

        // ---- left: you ----
        let lw = 300.0_f32.min(w * 0.32);
        card(x, y, lw, h, 14.0, PANEL);
        self.text(&account.name, x + 22.0, y + 40.0, 22.0, TEXT, true);
        let model = if profile.slim { "Slim arms (Alex)" } else { "Classic arms (Steve)" };
        self.text(model, x + 22.0, y + 62.0, 13.0, PINK, false);
        let u = ((h - 140.0) / 32.0).min((lw - 60.0) / 16.0).clamp(4.0, 12.0);
        let (fw, fh) = (16.0 * u, 32.0 * u);
        let fx = x + (lw - fw) / 2.0;
        let fy = y + 84.0 + (h - 120.0 - fh) / 2.0;
        glow(fx + fw / 2.0, fy + fh / 2.0, fh * 0.6, ACCENT, 0.16);
        draw_ellipse(fx + fw / 2.0, fy + fh + 6.0, fw * 0.45, 7.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
        match profile.skin_url.as_ref().and_then(|url| self.icons.get(&format!("skin:{url}"))) {
            Some(tex) => App::draw_skin_figure(tex, profile.slim, fx, fy, u),
            None => {
                rrect(fx, fy, fw, fh, 10.0, PANEL2);
                let msg = if busy { "Loading..." } else { "No skin picture" };
                self.text_center(msg, fx + fw / 2.0, fy + fh / 2.0, 14.0, MUTED, false);
            }
        }

        // ---- right: buttons, your skins, capes ----
        let rx = x + lw + GAP;
        let rw = w - lw - GAP;
        card(rx, y, rw, h, 14.0, PANEL);
        self.text("Skins", rx + 22.0, y + 40.0, 22.0, TEXT, true);
        self.text("Click a skin to wear it", rx + 22.0, y + 62.0, 13.0, MUTED, false);

        // top-right buttons: Skin editor, Reset, Classic | Slim
        let mut bx = rx + rw - 22.0;
        bx -= 120.0;
        if self.button("Skin editor", Rect::new(bx, y + 18.0, 120.0, 40.0), Btn::Secondary, true) {
            open_url("https://www.minecraftskins.com/skin-editor/");
        }
        bx -= 10.0 + 110.0;
        if self.button("Reset skin", Rect::new(bx, y + 18.0, 110.0, 40.0), Btn::Secondary, ok) {
            skin_job(self.shared.clone(), Some(account.clone()), "Resetting your skin...", "Skin reset to the default.", |agent, acc| {
                skins::reset_skin(agent, acc)?;
                Ok(true)
            });
        }
        bx -= 10.0 + 200.0;
        rrect(bx, y + 18.0, 200.0, 40.0, 10.0, PANEL2);
        let have_url = profile.skin_url.clone();
        for (i, (label, slim)) in [("Classic", false), ("Slim", true)].iter().enumerate() {
            let r = Rect::new(bx + 4.0 + i as f32 * 96.0, y + 22.0, 96.0, 32.0);
            let active = profile.slim == *slim;
            if self.toggle(label, r, active, ok && have_url.is_some()) {
                let url = have_url.clone().unwrap_or_default();
                let slim = *slim;
                skin_job(self.shared.clone(), Some(account.clone()), "Changing arm style...", "Arm style changed!", move |agent, acc| {
                    skins::set_model(agent, acc, &url, slim)?;
                    Ok(true)
                });
            }
        }

        // capes take the bottom row
        let cape_tile = (100.0, 140.0);
        let cape_area = 34.0 + cape_tile.1 + 12.0;
        let grid_top = y + 84.0;
        let grid_bottom = y + h - 30.0 - cape_area;

        // ---- your skins: Upload + first, then saved ones ----
        let (tw, th, gap) = (104.0, 146.0, 12.0);
        let per_row = (((rw - 44.0 + gap) / (tw + gap)).floor() as usize).max(1);
        let rows_visible = (((grid_bottom - grid_top + gap) / (th + gap)).floor() as usize).max(1);
        let count = st.skin_library.len() + 1;
        let total_rows = count.div_ceil(per_row);
        let max_scroll = total_rows.saturating_sub(rows_visible);
        self.skins_scroll = self.scroll_list(Rect::new(rx, grid_top, rw, grid_bottom - grid_top), self.skins_scroll, max_scroll);
        for i in 0..count {
            let row = i / per_row;
            if row < self.skins_scroll || row >= self.skins_scroll + rows_visible {
                continue;
            }
            let tx = rx + 22.0 + (i % per_row) as f32 * (tw + gap);
            let ty = grid_top + (row - self.skins_scroll) as f32 * (th + gap);
            let r = Rect::new(tx, ty, tw, th);
            let hover = self.hovered(r) && ok;
            if i == 0 {
                // Upload +
                rrect(tx, ty, tw, th, 12.0, if hover { PANEL3 } else { PANEL2 });
                draw_rectangle_lines(tx + 6.0, ty + 6.0, tw - 12.0, th - 12.0, 2.0, Color::new(PINK.r, PINK.g, PINK.b, 0.55));
                self.text_center("+", tx + tw / 2.0, ty + th / 2.0 + 4.0, 44.0, PINK, true);
                self.text_center("Upload", tx + tw / 2.0, ty + th - 22.0, 14.0, TEXT, true);
                if self.hit(hover) {
                    let slim = profile.slim;
                    skin_job(self.shared.clone(), Some(account.clone()), "Choose a skin file...", "Skin changed!", move |agent, acc| {
                        let file = rfd::FileDialog::new().set_title("Choose a skin (64x64 PNG)").add_filter("Skin", &["png"]).pick_file();
                        let Some(file) = file else { return Ok(false) };
                        let png = skins::check_skin(&file)?;
                        skins::upload_skin(agent, acc, &png, slim)?;
                        skins::add_to_library(&png, slim);
                        Ok(true)
                    });
                }
                continue;
            }
            let saved = st.skin_library[i - 1].clone();
            let wearing = st.skin_current.as_deref() == Some(saved.file.as_str());
            rrect(tx, ty, tw, th, 12.0, if hover && !wearing { PANEL3 } else { PANEL2 });
            if wearing {
                draw_rectangle_lines(tx + 1.0, ty + 1.0, tw - 2.0, th - 2.0, 2.0, PINK);
            }
            let su = ((th - 40.0) / 32.0).min((tw - 24.0) / 16.0);
            let (sfw, sfh) = (16.0 * su, 32.0 * su);
            let key = format!("skinlib:{}", saved.file);
            match self.icons.get(&key) {
                Some(tex) => App::draw_skin_figure(tex, saved.slim, tx + (tw - sfw) / 2.0, ty + 10.0, su),
                None => rrect(tx + (tw - sfw) / 2.0, ty + 10.0, sfw, sfh, 6.0, PANEL3),
            }
            let label = if wearing { "Wearing" } else if saved.slim { "Slim" } else { "Classic" };
            self.text_center(label, tx + tw / 2.0, ty + th - 10.0, 12.0, if wearing { PINK } else { MUTED }, wearing);
            // delete (x) on hover
            let del = Rect::new(tx + tw - 28.0, ty + 6.0, 22.0, 22.0);
            let mut deleting = false;
            if hover && !wearing {
                deleting = self.button("x", del, Btn::Flat, true);
                if deleting {
                    skins::remove_from_library(&saved.file);
                    update(&self.shared, |s| s.skin_library = skins::library());
                }
            }
            if !deleting && !wearing && !del.contains(self.mouse) && self.hit(hover) {
                let file = saved.file.clone();
                let slim = saved.slim;
                skin_job(self.shared.clone(), Some(account.clone()), "Changing your skin...", "Skin changed!", move |agent, acc| {
                    let png = std::fs::read(skins::library_dir().join(&file)).map_err(|e| format!("Couldn't read that skin: {e}"))?;
                    skins::upload_skin(agent, acc, &png, slim)?;
                    Ok(true)
                });
            }
        }
        self.scrollbar(rx + rw - 10.0, grid_top, grid_bottom - grid_top, self.skins_scroll, rows_visible, total_rows);

        // ---- capes ----
        let cy = grid_bottom + 10.0;
        draw_line(rx + 22.0, cy - 4.0, rx + rw - 22.0, cy - 4.0, 1.0, PANEL2);
        self.text("Cape", rx + 22.0, cy + 22.0, 18.0, TEXT, true);
        let (ctw, cth) = cape_tile;
        let any_active = profile.capes.iter().any(|c| c.active);
        let mut tiles: Vec<(Option<skins::Cape>, bool)> = vec![(None, !any_active)];
        tiles.extend(profile.capes.iter().cloned().map(|c| {
            let a = c.active;
            (Some(c), a)
        }));
        let ty = cy + 34.0;
        for (i, (cape, active)) in tiles.iter().enumerate() {
            let tx = rx + 22.0 + i as f32 * (ctw + 12.0);
            if tx + ctw > rx + rw - 12.0 {
                break;
            }
            let r = Rect::new(tx, ty, ctw, cth);
            let hover = self.hovered(r) && ok;
            rrect(tx, ty, ctw, cth, 12.0, if hover { PANEL3 } else { PANEL2 });
            if *active {
                draw_rectangle_lines(tx + 1.0, ty + 1.0, ctw - 2.0, cth - 2.0, 2.0, PINK);
            }
            let (pw, ph) = (50.0, 80.0);
            let (px, py) = (tx + (ctw - pw) / 2.0, ty + 12.0);
            match cape {
                Some(c) => match self.icons.get(&format!("cape:{}", c.id)) {
                    Some(tex) => {
                        let k = tex.width() / 64.0;
                        draw_texture_ex(
                            tex,
                            px,
                            py,
                            WHITE,
                            DrawTextureParams {
                                dest_size: Some(vec2(pw, ph)),
                                source: Some(Rect::new(1.0 * k, 1.0 * k, 10.0 * k, 16.0 * k)),
                                ..Default::default()
                            },
                        );
                    }
                    None => rrect(px, py, pw, ph, 6.0, PANEL3),
                },
                None => {
                    rrect(px, py, pw, ph, 6.0, PANEL3);
                    draw_line(px + 10.0, py + 16.0, px + pw - 10.0, py + ph - 16.0, 3.0, MUTED);
                }
            }
            let name = cape.as_ref().map(|c| c.alias.clone()).unwrap_or_else(|| "No cape".into());
            let name = self.fit(&name, 12.0, ctw - 10.0, true);
            self.text_center(&name, tx + ctw / 2.0, ty + cth - 26.0, 12.0, TEXT, true);
            self.text_center(if *active { "Wearing" } else { "Click to wear" }, tx + ctw / 2.0, ty + cth - 10.0, 11.0, if *active { PINK } else { MUTED }, false);
            if self.hit(hover && !*active) {
                let id = cape.as_ref().map(|c| c.id.clone());
                skin_job(self.shared.clone(), Some(account.clone()), "Changing your cape...", "Cape changed!", move |agent, acc| {
                    skins::set_cape(agent, acc, id.as_deref())?;
                    Ok(true)
                });
            }
        }

        if !st.skin_status.is_empty() {
            let s = self.fit(&st.skin_status, 14.0, rw - 44.0, false);
            self.text(&s, rx + 22.0, y + h - 12.0, 14.0, if st.skin_error { ERR } else { PINK }, false);
        }
    }

    // ----- settings -----

    fn draw_settings(&mut self, st: &State, x: f32, y: f32, w: f32, h: f32) {
        card(x, y, w, h, 14.0, PANEL);
        self.text("Settings", x + 22.0, y + 40.0, 26.0, TEXT, true);
        let idle = !st.busy && !st.running;
        let row_h = 72.0;
        let mut ry = y + 62.0;
        let right = x + w - 22.0;

        let row = |app: &App, ry: f32, title: &str, desc: &str| {
            draw_line(x + 22.0, ry, x + w - 22.0, ry, 1.0, PANEL2);
            app.text(title, x + 22.0, ry + 31.0, 16.0, TEXT, true);
            let desc = app.fit(desc, 13.0, w - 330.0, false);
            app.text(&desc, x + 22.0, ry + 51.0, 13.0, MUTED, false);
        };

        row(self, ry, "Memory (RAM)", "How much memory Minecraft can use. 4 GB is good for most mod setups.");
        let gb = st.ram_mb / 1024;
        if self.button("-", Rect::new(right - 170.0, ry + 16.0, 40.0, 40.0), Btn::Flat, idle && st.ram_mb > 1024) {
            update(&self.shared, |s| {
                s.ram_mb = (s.ram_mb - 1024).max(1024);
                save_settings(s);
            });
        }
        self.text_center(&format!("{gb} GB"), right - 85.0, ry + 43.0, 18.0, TEXT, true);
        if self.button("+", Rect::new(right - 40.0, ry + 16.0, 40.0, 40.0), Btn::Flat, idle && st.ram_mb < 16384) {
            update(&self.shared, |s| {
                s.ram_mb = (s.ram_mb + 1024).min(16384);
                save_settings(s);
            });
        }
        ry += row_h;

        row(
            self,
            ry,
            "Max FPS mode",
            "11 speed mods (Sodium, Lithium, ModernFix...), RTX GPU, lean Java, fast settings, higher priority.",
        );
        if self.switch(Rect::new(right - 52.0, ry + 22.0, 52.0, 28.0), st.perf_mods, idle) {
            update(&self.shared, |s| {
                s.perf_mods = !s.perf_mods;
                save_settings(s);
            });
        }
        ry += row_h;

        row(
            self,
            ry,
            "In-game HUD",
            "Your OverDrive menu in-game (Right Shift): FPS, CPS, keystrokes, armour, potions, food and more.",
        );
        if self.switch(Rect::new(right - 52.0, ry + 22.0, 52.0, 28.0), st.hud_mods, idle) {
            update(&self.shared, |s| {
                s.hud_mods = !s.hud_mods;
                save_settings(s);
            });
        }
        ry += row_h;

        row(self, ry, "Click sounds", "A soft click when you press buttons in the launcher.");
        if self.switch(Rect::new(right - 52.0, ry + 22.0, 52.0, 28.0), st.sounds, true) {
            update(&self.shared, |s| {
                s.sounds = !s.sounds;
                save_settings(s);
            });
        }
        ry += row_h;

        row(self, ry, "Own CurseForge key", "Optional. CurseForge already works for everyone - only add a key if you have your own.");
        let masked: String = if st.cf_key.is_empty() {
            String::new()
        } else if self.focus == Focus::CfKey {
            st.cf_key.clone()
        } else {
            let tail: String = st.cf_key.chars().rev().take(4).collect::<Vec<_>>().into_iter().rev().collect();
            format!("{}{}", "*".repeat(st.cf_key.len().saturating_sub(4).min(16)), tail)
        };
        self.text_box(Rect::new(right - 470.0, ry + 16.0, 220.0, 40.0), &masked, "Optional", Focus::CfKey);
        if self.button("Paste", Rect::new(right - 240.0, ry + 16.0, 100.0, 40.0), Btn::Secondary, true) {
            if let Some(text) = read_clipboard() {
                let key: String = text.trim().chars().filter(|c| !c.is_whitespace()).take(120).collect();
                update(&self.shared, |s| {
                    s.cf_key = key;
                    save_settings(s);
                });
            }
        }
        if self.button("Clear", Rect::new(right - 130.0, ry + 16.0, 130.0, 40.0), Btn::Flat, !st.cf_key.is_empty()) {
            update(&self.shared, |s| {
                s.cf_key.clear();
                save_settings(s);
            });
        }
        ry += row_h;

        row(self, ry, "Game folder", "Instances, worlds, mods, screenshots and logs.");
        if self.button("Open", Rect::new(right - 120.0, ry + 16.0, 120.0, 40.0), Btn::Secondary, true) {
            open_folder(&game::data_dir());
        }
        ry += row_h;

        let (who, logged_in) = match &st.account {
            Some(a) => (format!("Logged in as {}", a.name), true),
            None => ("Not logged in".to_string(), false),
        };
        row(self, ry, "Account", &who);
        if logged_in {
            if self.button("Log out", Rect::new(right - 120.0, ry + 16.0, 120.0, 40.0), Btn::Secondary, idle) {
                self.logout();
            }
        } else if self.button("Login", Rect::new(right - 120.0, ry + 16.0, 120.0, 40.0), Btn::Primary, !st.busy) {
            start_login(self.shared.clone());
        }
        ry += row_h;
        draw_line(x + 22.0, ry, x + w - 22.0, ry, 1.0, PANEL2);
    }

    // ----- popups -----

    fn dim() {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.01, 0.005, 0.02, 0.72));
    }

    fn draw_login_overlay(&mut self, st: &State) {
        let Some((link, code)) = &st.login_code else { return };
        let (sw, sh) = (screen_width(), screen_height());
        App::dim();
        let (pw, ph) = (520.0, 330.0);
        let (px, py) = ((sw - pw) / 2.0, (sh - ph) / 2.0);
        card(px, py, pw, ph, 16.0, Color::new(0.16, 0.11, 0.26, 0.97));
        self.text_center("Log in with Microsoft", sw / 2.0, py + 50.0, 24.0, TEXT, true);
        self.text_center("Go to the page that just opened and enter this code:", sw / 2.0, py + 84.0, 14.0, MUTED, false);
        self.text_center(link, sw / 2.0, py + 108.0, 14.0, PINK, false);
        rrect(px + 70.0, py + 128.0, pw - 140.0, 76.0, 12.0, PANEL2);
        self.text_center(code, sw / 2.0, py + 182.0, 44.0, PINK, true);
        self.text_center("Waiting for you to finish logging in...", sw / 2.0, py + 234.0, 13.0, MUTED, false);
        let bw = (pw - 100.0) / 2.0;
        if self.button("Open link again", Rect::new(px + 40.0, py + ph - 70.0, bw, 42.0), Btn::Primary, true) {
            open_url(link);
        }
        if self.button("Cancel", Rect::new(px + 60.0 + bw, py + ph - 70.0, bw, 42.0), Btn::Secondary, true) {
            update(&self.shared, |s| {
                s.login_attempt += 1; // the waiting login is ignored from now on
                s.login_code = None;
                s.busy = false;
                s.status.clear();
            });
        }
    }

    fn draw_edit_dialog(&mut self, st: &State) {
        let Some(mut e) = self.edit.take() else { return };

        // a picture chosen in the Windows "choose file" window
        if let Some(p) = st.picked_image.clone() {
            update(&self.shared, |s| s.picked_image = None);
            e.icon_file = Some(p);
            e.icon_reset = false;
        }

        let (sw, sh) = (screen_width(), screen_height());
        App::dim();
        let (pw, ph) = (620.0, 450.0);
        let (px, py) = ((sw - pw) / 2.0, (sh - ph) / 2.0);
        card(px, py, pw, ph, 16.0, Color::new(0.16, 0.11, 0.26, 0.97));
        self.text(if e.new { "New instance" } else { "Edit instance" }, px + 30.0, py + 48.0, 24.0, TEXT, true);

        // picture
        let (ix, iy, isz) = (px + 30.0, py + 82.0, 160.0);
        let existing = if e.new { None } else { st.instances.iter().find(|i| i.id == e.id).cloned() };
        if let Some(file) = &e.icon_file {
            let key = file_key(file);
            self.draw_icon(Some(&key), &e.name, ix, iy, isz);
        } else if e.icon_reset {
            self.draw_instance_image(None, ix, iy, isz);
        } else {
            self.draw_instance_image(existing.as_ref(), ix, iy, isz);
        }
        if self.button("Change picture", Rect::new(ix, iy + isz + 12.0, isz, 38.0), Btn::Secondary, true) {
            start_pick_image(self.shared.clone());
        }
        let has_picture = e.icon_file.is_some() || (!e.icon_reset && existing.as_ref().and_then(|i| i.icon.as_ref()).is_some());
        if self.button("Use logo", Rect::new(ix, iy + isz + 58.0, isz, 34.0), Btn::Flat, has_picture) {
            e.icon_file = None;
            e.icon_reset = true;
        }

        // name, version, loader
        let rx = px + 220.0;
        let rw = pw - 250.0;
        let mut ry = py + 90.0;
        self.text("NAME", rx, ry, 12.0, MUTED, true);
        ry += 10.0;
        let name = e.name.clone();
        self.edit = Some(e); // text_box changes self.focus, keep the dialog alive meanwhile
        self.text_box(Rect::new(rx, ry, rw, 44.0), &name, "Instance name", Focus::Name);
        let Some(mut e) = self.edit.take() else { return };
        ry += 44.0 + 30.0;

        self.text("VERSION", rx, ry, 12.0, MUTED, true);
        ry += 10.0;
        rrect(rx, ry, rw, 46.0, 10.0, PANEL2);
        let nv = st.versions.len();
        if self.button("<", Rect::new(rx + 4.0, ry + 4.0, 38.0, 38.0), Btn::Flat, e.version_idx + 1 < nv) {
            e.version_idx += 1;
        }
        if self.button(">", Rect::new(rx + rw - 42.0, ry + 4.0, 38.0, 38.0), Btn::Flat, e.version_idx > 0) {
            e.version_idx -= 1;
        }
        let version = st.versions.get(e.version_idx).cloned().unwrap_or_else(|| e.version_fallback.clone());
        let vlabel = if e.version_idx == 0 && nv > 0 { format!("Minecraft {version} (latest)") } else { format!("Minecraft {version}") };
        self.text_center(&vlabel, rx + rw / 2.0, ry + 30.0, 17.0, TEXT, true);
        ry += 46.0 + 30.0;

        self.text("LOADER", rx, ry, 12.0, MUTED, true);
        ry += 10.0;
        let half = (rw - 10.0) / 2.0;
        if self.toggle("Vanilla", Rect::new(rx, ry, half, 40.0), !e.fabric, true) {
            e.fabric = false;
        }
        if self.toggle("Fabric (mods)", Rect::new(rx + half + 10.0, ry, half, 40.0), e.fabric, true) {
            e.fabric = true;
        }

        // bottom buttons
        let by = py + ph - 64.0;
        let mut close = false;
        if !e.new && st.instances.len() > 1 {
            let label = if e.delete_armed { "Click again to remove" } else { "Remove instance" };
            if self.button(label, Rect::new(px + 30.0, by, 200.0, 42.0), Btn::Flat, !st.running) {
                if e.delete_armed {
                    let id = e.id.clone();
                    update(&self.shared, |s| {
                        s.instances.retain(|i| i.id != id);
                        s.selected = 0;
                        instances::save(&s.instances);
                        save_settings(s);
                    });
                    close = true;
                } else {
                    e.delete_armed = true;
                }
            }
        }
        if self.button("Cancel", Rect::new(px + pw - 30.0 - 260.0, by, 120.0, 42.0), Btn::Secondary, true) {
            close = true;
        }
        let can_save = !version.is_empty() && !e.name.trim().is_empty();
        if self.button(if e.new { "Create" } else { "Save" }, Rect::new(px + pw - 30.0 - 130.0, by, 130.0, 42.0), Btn::Primary, can_save) {
            let name = e.name.trim().to_string();
            let (new, id, fabric, icon_file, icon_reset) = (e.new, e.id.clone(), e.fabric, e.icon_file.clone(), e.icon_reset);
            let version = version.clone();
            update(&self.shared, |s| {
                if new {
                    let id = instances::make_id(&name, &s.instances);
                    let mut inst = Instance { id, name, version, fabric, icon: None };
                    let _ = std::fs::create_dir_all(instances::dir(&inst.id));
                    if let Some(f) = &icon_file {
                        let _ = instances::set_icon(&mut inst, f);
                    }
                    s.instances.push(inst);
                    s.selected = s.instances.len() - 1;
                } else if let Some(inst) = s.instances.iter_mut().find(|i| i.id == id) {
                    inst.name = name;
                    inst.version = version;
                    inst.fabric = fabric;
                    if icon_reset {
                        inst.icon = None;
                    }
                    if let Some(f) = &icon_file {
                        let _ = instances::set_icon(inst, f);
                    }
                }
                instances::save(&s.instances);
                save_settings(s);
            });
            close = true;
        }

        if close {
            self.focus = Focus::None;
        } else {
            self.edit = Some(e);
        }
    }

    fn draw_world_picker(&mut self, st: &State) {
        let Some(pending) = st.pending_datapack.clone() else { return };
        let Some(inst) = st.instance().cloned() else { return };
        let dir = instances::dir(&inst.id);
        let worlds = mods::worlds(&dir);

        let (sw, sh) = (screen_width(), screen_height());
        App::dim();
        let (pw, ph) = (480.0, 460.0);
        let (px, py) = ((sw - pw) / 2.0, (sh - ph) / 2.0);
        card(px, py, pw, ph, 16.0, Color::new(0.16, 0.11, 0.26, 0.97));
        self.text("Add to which world?", px + 30.0, py + 48.0, 22.0, TEXT, true);
        let what = match &pending {
            PendingPack::Hit(h) => h.title.clone(),
            PendingPack::Files(f) if f.len() == 1 => f[0].file_name().and_then(|n| n.to_str()).unwrap_or("").to_string(),
            PendingPack::Files(f) => format!("{} data packs", f.len()),
        };
        let what = self.fit(&what, 14.0, pw - 60.0, false);
        self.text(&what, px + 30.0, py + 72.0, 14.0, PINK, false);

        let list_top = py + 92.0;
        let row = 50.0;
        let visible = 5;
        let max_scroll = worlds.len().saturating_sub(visible);
        self.world_scroll = self.scroll_list(Rect::new(px, list_top, pw, row * visible as f32), self.world_scroll, max_scroll);
        let mut chosen: Option<String> = None;
        if worlds.is_empty() {
            self.text(&format!("\"{}\" has no worlds yet.", inst.name), px + 30.0, list_top + 30.0, 15.0, TEXT, false);
            self.text("Play it, make a world, then add the data pack.", px + 30.0, list_top + 54.0, 14.0, MUTED, false);
        }
        for (i, world) in worlds.iter().enumerate().skip(self.world_scroll).take(visible) {
            let ry = list_top + (i - self.world_scroll) as f32 * row;
            if self.button(world, Rect::new(px + 30.0, ry, pw - 60.0, row - 8.0), Btn::Secondary, !st.mods_busy) {
                chosen = Some(world.clone());
            }
        }
        self.scrollbar(px + pw - 20.0, list_top, row * visible as f32 - 8.0, self.world_scroll, visible, worlds.len());

        if self.button("Cancel", Rect::new(px + pw - 30.0 - 130.0, py + ph - 64.0, 130.0, 42.0), Btn::Secondary, true) {
            update(&self.shared, |s| s.pending_datapack = None);
        }

        if let Some(world) = chosen {
            update(&self.shared, |s| s.pending_datapack = None);
            match pending {
                PendingPack::Hit(hit) => {
                    start_install(self.shared.clone(), st.cf_key.clone(), Kind::DataPack, hit, dir, inst.version.clone(), Some(world))
                }
                PendingPack::Files(files) => {
                    start_add_local(self.shared.clone(), Kind::DataPack, dir, inst.version.clone(), files, Some(world))
                }
            }
        }
    }
}

// ===== window =====

fn window_conf() -> Conf {
    Conf {
        window_title: "OverDrive Client".to_owned(),
        window_width: 1180,
        window_height: 720,
        sample_count: 4,
        icon: Some(miniquad::conf::Icon {
            small: *include_bytes!("../assets/icon16.rgba"),
            medium: *include_bytes!("../assets/icon32.rgba"),
            big: *include_bytes!("../assets/icon64.rgba"),
        }),
        ..Default::default()
    }
}

fn load_texture_png(bytes: &[u8]) -> Texture2D {
    match Image::from_file_with_format(bytes, Some(ImageFormat::Png)) {
        Ok(img) => Texture2D::from_image(&img),
        Err(_) => Texture2D::empty(),
    }
}

fn load_font(paths: &[&str]) -> Option<Font> {
    for p in paths {
        if let Ok(bytes) = std::fs::read(p) {
            if let Ok(font) = load_ttf_font_from_bytes(&bytes) {
                return Some(font);
            }
        }
    }
    None
}

#[macroquad::main(window_conf)]
async fn main() {
    let settings = load_settings();
    let list = instances::load();
    let selected = settings
        .selected_instance
        .as_ref()
        .and_then(|id| list.iter().position(|i| &i.id == id))
        .unwrap_or(0);
    let shared: Shared = Arc::new(Mutex::new(State {
        instances: list,
        selected,
        perf_mods: settings.perf_mods,
        hud_mods: settings.hud_mods,
        ram_mb: settings.ram_mb.clamp(1024, 16384),
        sounds: settings.sounds,
        cf_key: settings.curseforge_key.clone(),
        last_played: settings.last_played.clone(),
        ..Default::default()
    }));
    start_load_versions(shared.clone(), settings.version.clone(), settings.fabric);
    start_silent_login(shared.clone());
    start_update_check(shared.clone());

    let mut app = App {
        shared: shared.clone(),
        regular: load_font(&["C:\\Windows\\Fonts\\segoeui.ttf"]),
        bold: load_font(&["C:\\Windows\\Fonts\\seguisb.ttf", "C:\\Windows\\Fonts\\segoeuib.ttf"]),
        logo: load_texture_png(LOGO_PNG),
        gauge: load_texture_png(GAUGE_PNG),
        head: None,
        head_uuid: String::new(),
        icons: HashMap::new(),
        page: Page::Home,
        kind: Kind::Mod,
        source: mods::Source::Modrinth,
        search_text: String::new(),
        search_query: String::new(),
        focus: Focus::None,
        results_scroll: 0,
        installed_scroll: 0,
        world_scroll: 0,
        home_scroll: 0.0,
        home_target: 0.0,
        shop_scroll: 0.0,
        account_menu: false,
        edit: None,
        friend_name: String::new(),
        friends_scroll: 0,
        remove_armed: None,
        inst_menu: false,
        skins_scroll: 0,
        tooltip: None,
        last_social: -1000.0,
        last_presence: -1000.0,
        was_running: false,
        click: load_sound_from_bytes(CLICK_WAV).await.ok(),
        clicked_ui: Cell::new(false),
        content_clip: false,
        debug: false,
        blocked: false,
        mouse: Vec2::ZERO,
        clicked: false,
        wheel: 0.0,
    };

    loop {
        // typing (always drain the key queue)
        while let Some(c) = get_char_pressed() {
            if c.is_control() {
                continue;
            }
            match app.focus {
                Focus::Search if app.search_text.len() < 60 => app.search_text.push(c),
                Focus::AddFriend if app.friend_name.len() < 16 && (c.is_ascii_alphanumeric() || c == '_') => app.friend_name.push(c),
                Focus::CfKey if !c.is_whitespace() => update(&shared, |s| {
                    if s.cf_key.len() < 120 {
                        s.cf_key.push(c);
                        save_settings(s);
                    }
                }),
                Focus::Name => {
                    if let Some(e) = &mut app.edit {
                        if e.name.chars().count() < 32 {
                            e.name.push(c);
                        }
                    }
                }
                _ => {}
            }
        }
        if is_key_pressed(KeyCode::Backspace) {
            match app.focus {
                Focus::Search => {
                    app.search_text.pop();
                }
                Focus::Name => {
                    if let Some(e) = &mut app.edit {
                        e.name.pop();
                    }
                }
                Focus::AddFriend => {
                    app.friend_name.pop();
                }
                Focus::CfKey => update(&shared, |s| {
                    s.cf_key.pop();
                    save_settings(s);
                }),
                Focus::None => {}
            }
        }

        // pictures that finished loading -> textures
        let ready = shared.lock().map(|mut s| std::mem::take(&mut s.icon_queue)).unwrap_or_default();
        for (key, w, h, raw) in ready {
            let tex = Texture2D::from_rgba8(w as u16, h as u16, &raw);
            let pixel_art = key.starts_with("skin:") || key.starts_with("cape:") || key.starts_with("skinlib:");
            tex.set_filter(if pixel_art { FilterMode::Nearest } else { FilterMode::Linear });
            app.icons.insert(key, tex);
        }

        let st = shared.lock().map(|s| s.clone()).unwrap_or_default();
        app.mouse = mouse_position().into();
        app.clicked = is_mouse_button_pressed(MouseButton::Left);
        app.wheel = mouse_wheel().1;

        // skin face for the account box
        if let Some((uuid, bytes)) = &st.head_png {
            if *uuid != app.head_uuid {
                if let Ok(img) = Image::from_file_with_format(bytes, Some(ImageFormat::Png)) {
                    let tex = Texture2D::from_image(&img);
                    tex.set_filter(FilterMode::Nearest);
                    app.head = Some(tex);
                }
                app.head_uuid = uuid.clone();
            }
        }

        // friends: refresh every 45 s, tell friends you're online / playing
        if st.account.is_some() {
            let now = get_time();
            if now - app.last_social > 45.0 {
                app.last_social = now;
                start_social(shared.clone(), st.account.clone(), None, String::new());
            }
            if now - app.last_presence > 480.0 || st.running != app.was_running {
                app.last_presence = now;
                app.was_running = st.running;
                let (status, detail) = if st.running {
                    ("playing", st.instance().map(|i| format!("Minecraft {}", i.version)).unwrap_or_default())
                } else {
                    ("online", String::new())
                };
                start_presence(shared.clone(), st.account.clone(), status, detail);
            }
        }

        let (sw, sh) = (screen_width(), screen_height());
        let menu_rect = Rect::new(sw - 266.0, 58.0, 250.0, 104.0);
        let menu_open = app.account_menu && st.account.is_some();
        let popup = st.login_code.is_some() || app.edit.is_some() || st.pending_datapack.is_some();
        app.blocked = popup || (menu_open && menu_rect.contains(app.mouse));

        draw_background();

        // layout: sidebar | main
        let main_x = SIDE + GAP;
        let main_w = sw - main_x - GAP - 6.0;
        let content_y = TOP + GAP;
        let content_h = sh - content_y - GAP;

        app.content_clip = true;
        match app.page {
            Page::Home => app.draw_home(&st, main_x, content_y, main_w, content_h),
            Page::Instances => app.draw_instances(&st, main_x, content_y, main_w, content_h),
            Page::Mods => app.draw_mods(&st, main_x, content_y, main_w, content_h),
            Page::Skins => app.draw_skins(&st, main_x, content_y, main_w, content_h),
            Page::Shop => app.draw_shop(&st, main_x, content_y, main_w, content_h),
            Page::Settings => app.draw_settings(&st, main_x, content_y, main_w, content_h),
        }
        app.content_clip = false;
        app.draw_sidebar(&st);
        app.draw_topbar(&st);

        if menu_open && !popup {
            app.blocked = false;
            app.draw_account_menu(&st, menu_rect);
        }
        // only the top popup takes clicks
        app.blocked = false;
        if st.login_code.is_some() {
            app.draw_login_overlay(&st);
        } else if app.edit.is_some() {
            app.draw_edit_dialog(&st);
        } else if st.pending_datapack.is_some() {
            app.draw_world_picker(&st);
        }

        // sidebar tooltip
        if let Some((label, tx, ty)) = app.tooltip.take() {
            let tw = app.tw(&label, 14.0, true) + 20.0;
            card(tx, ty - 15.0, tw, 30.0, 8.0, Color::new(0.17, 0.12, 0.27, 0.97));
            app.text(&label, tx + 10.0, ty + 5.0, 14.0, TEXT, true);
        }

        // F3: small debug readout (mouse position, window size, display scaling)
        if is_key_pressed(KeyCode::F3) {
            app.debug = !app.debug;
        }
        if app.debug {
            let info = format!(
                "mouse {:.0},{:.0}  window {:.0}x{:.0}  dpi {:.2}",
                app.mouse.x,
                app.mouse.y,
                sw,
                sh,
                screen_dpi_scale()
            );
            draw_rectangle(0.0, sh - 26.0, 420.0, 26.0, Color::new(0.0, 0.0, 0.0, 0.8));
            app.text(&info, 8.0, sh - 8.0, 15.0, WHITE, false);
        }

        // soft click for any button pressed this frame
        if app.clicked_ui.replace(false) && st.sounds {
            if let Some(sound) = &app.click {
                play_sound(sound, PlaySoundParams { looped: false, volume: 0.55 });
            }
        }

        // while Minecraft runs, the launcher draws slowly so the game gets the CPU and GPU
        if st.running {
            std::thread::sleep(std::time::Duration::from_millis(80));
        }
        next_frame().await;
    }
}
