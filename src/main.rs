//! OverDrive Client - a Minecraft: Java Edition launcher written in Rust.
//! Login with Microsoft, make instances, add mods / texture packs / shaders / data packs, press Play.

#![windows_subsystem = "windows"]

mod auth;
mod game;
mod instances;
mod mods;
mod rsa_sign;
mod shop;
mod skins;

use instances::Instance;
use macroquad::audio::{load_sound_from_bytes, play_sound, PlaySoundParams, Sound};
use macroquad::models::{draw_mesh, Mesh, Vertex};
use macroquad::prelude::*;
use mods::Kind;
use serde::{Deserialize, Serialize};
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
        version: "v0.7.0",
        date: "Oct 14, 2026",
        title: "Beta 7.0: skins, capes and 28 new in-game things",
        items: &[
            "New Skins page: upload a skin, switch classic / slim arms or reset it",
            "Wear or hide any Minecraft cape you own",
            "28 new things in the in-game OverDrive menu (Right Shift)",
            "Zoom (hold C), Toggle Sprint, Fullbright and a custom crosshair",
            "Menu tabs (HUD, Player, World, Features) with pages",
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

    // skins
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

fn start_search(shared: Shared, kind: Kind, query: String, version: String, offset: u64) {
    update(&shared, |s| {
        s.mods_busy = true;
        s.mods_status = "Searching Modrinth...".into();
        s.mods_status_error = false;
        if s.results_kind != Some(kind) {
            s.search_results.clear();
            s.search_total = 0;
            s.search_offset = 0;
        }
    });
    std::thread::spawn(move || {
        let agent = auth::agent();
        let result = mods::search(&agent, kind, &query, &version, offset);
        update(&shared, |s| {
            s.mods_busy = false;
            match result {
                Ok((hits, total)) => {
                    s.mods_status = if hits.is_empty() {
                        format!("No {} found for Minecraft {version}", kind.label().to_lowercase())
                    } else {
                        format!("{total} found")
                    };
                    s.search_results = hits;
                    s.results_kind = Some(kind);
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

fn start_install(shared: Shared, kind: Kind, hit: mods::Hit, dir: PathBuf, version: String, world: Option<String>) {
    update(&shared, |s| {
        s.mods_busy = true;
        s.mods_status = format!("Installing {}...", hit.title);
        s.mods_status_error = false;
    });
    std::thread::spawn(move || {
        let agent = auth::agent();
        let result = mods::install(&agent, kind, &hit.id, &hit.title, hit.icon_url.clone(), &version, &dir, world.clone());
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
                if let Some(url) = &p.skin_url {
                    if let Some((w, h, raw)) = skins::download_rgba(&agent, url) {
                        pics.push((format!("skin:{url}"), w, h, raw));
                    }
                }
                for c in &p.capes {
                    if let Some((w, h, raw)) = skins::download_rgba(&agent, &c.url) {
                        pics.push((format!("cape:{}", c.id), w, h, raw));
                    }
                }
                update(&shared, |s| {
                    s.skin_profile = Some(p);
                    s.icon_queue.extend(pics);
                    s.skin_busy = false;
                    s.skin_status = done.clone();
                    s.skin_error = false;
                });
            }
            Err(e) => update(&shared, |s| {
                s.skin_busy = false;
                s.skin_status = e;
                s.skin_error = true;
            }),
        }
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

fn icon_home(cx: f32, cy: f32, c: Color) {
    draw_triangle(vec2(cx - 13.0, cy - 1.0), vec2(cx + 13.0, cy - 1.0), vec2(cx, cy - 13.0), c);
    draw_rectangle(cx - 9.0, cy - 1.0, 18.0, 12.0, c);
    draw_rectangle(cx - 3.0, cy + 4.0, 6.0, 7.0, BG);
}

fn icon_instances(cx: f32, cy: f32, c: Color) {
    rrect(cx - 12.0, cy - 12.0, 24.0, 6.0, 2.0, c);
    rrect(cx - 12.0, cy - 3.0, 24.0, 6.0, 2.0, c);
    rrect(cx - 12.0, cy + 6.0, 24.0, 6.0, 2.0, c);
}

fn icon_mods(cx: f32, cy: f32, c: Color) {
    for (dx, dy) in [(-11.0, -11.0), (1.0, -11.0), (-11.0, 1.0), (1.0, 1.0)] {
        rrect(cx + dx, cy + dy, 10.0, 10.0, 3.0, c);
    }
}

fn icon_skin(cx: f32, cy: f32, c: Color) {
    rrect(cx - 5.0, cy - 14.0, 10.0, 10.0, 2.0, c);
    rrect(cx - 6.0, cy - 3.0, 12.0, 11.0, 2.0, c);
    rrect(cx - 11.0, cy - 3.0, 4.0, 10.0, 2.0, c);
    rrect(cx + 7.0, cy - 3.0, 4.0, 10.0, 2.0, c);
    rrect(cx - 6.0, cy + 9.0, 5.0, 6.0, 1.5, c);
    rrect(cx + 1.0, cy + 9.0, 5.0, 6.0, 1.5, c);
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
    search_text: String,
    search_query: String,
    focus: Focus,
    results_scroll: usize,
    installed_scroll: usize,
    instances_scroll: usize,
    world_scroll: usize,
    home_scroll: f32,
    home_target: f32,
    shop_scroll: f32,
    account_menu: bool,
    edit: Option<EditState>,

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
        start_search(self.shared.clone(), self.kind, self.search_query.clone(), inst.version, 0);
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
        if self.button("Settings", Rect::new(menu.x + 8.0, menu.y + 8.0, menu.w - 16.0, 40.0), Btn::Flat, true) {
            self.open_page(Page::Settings, st);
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
        let items = [
            (Page::Home, "Home"),
            (Page::Instances, "Instances"),
            (Page::Mods, "Mods"),
            (Page::Skins, "Skins"),
            (Page::Shop, "Shop"),
            (Page::Settings, "Settings"),
        ];
        for (i, (page, label)) in items.iter().enumerate() {
            let r = Rect::new(8.0, TOP + 14.0 + i as f32 * 74.0, SIDE - 16.0, 64.0);
            let active = self.page == *page;
            let hover = self.hovered(r);
            if active {
                rrect(r.x, r.y, r.w, r.h, 10.0, PANEL2);
                rrect(0.0, r.y + 16.0, 4.0, r.h - 32.0, 2.0, PINK);
            } else if hover {
                rrect(r.x, r.y, r.w, r.h, 10.0, PANEL);
            }
            let c = if active {
                PINK
            } else if hover {
                TEXT
            } else {
                MUTED
            };
            let (cx, cy) = (r.x + r.w / 2.0, r.y + 25.0);
            match page {
                Page::Home => icon_home(cx, cy, c),
                Page::Instances => icon_instances(cx, cy, c),
                Page::Mods => icon_mods(cx, cy, c),
                Page::Skins => icon_skin(cx, cy, c),
                Page::Shop => icon_shop(cx, cy, c),
                Page::Settings => icon_gear(cx, cy, c),
            }
            self.text_center(label, cx, r.y + 55.0, 12.0, c, active);
            if self.hit(hover && !active) {
                self.open_page(*page, st);
            }
        }
    }

    // ----- home (scroll down for launcher news and credits) -----

    fn draw_home(&mut self, st: &State, x: f32, top: f32, w: f32, h: f32) {
        let hero_h = 424.0;
        let news_h: f32 = CHANGELOG.iter().map(|e| news_card_height(e) + 14.0).sum();
        let credits_h = 168.0;
        let total_h = hero_h + 66.0 + news_h + 52.0 + credits_h + 8.0;
        let max_scroll = (total_h - h).max(0.0);

        // smooth scrolling: mouse wheel, Page Up / Page Down / Home / End
        if self.hovered(Rect::new(x, top, w + GAP, h)) && self.wheel != 0.0 {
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

        // hero panel with a soft purple glow on the left
        rrect(x + 2.0, y + 6.0, w - 4.0, hero_h, 14.0, SHADOW);
        grad_rrect(x, y, w, hero_h, 14.0, HERO_GLOW, PANEL);
        let idle = !st.busy && !st.running;
        let inst = st.instance().cloned();
        let ready = inst.is_some() && !st.versions.is_empty();

        // Play / Stop (top right)
        let pr = Rect::new(x + w - 232.0, y + 22.0, 210.0, 60.0);
        if st.running {
            let hover = self.hovered(pr);
            let (a, b) = if hover { (mix(STOP_A, WHITE, 0.15), mix(STOP_B, WHITE, 0.15)) } else { (STOP_A, STOP_B) };
            grad_rrect(pr.x, pr.y, pr.w, pr.h, 12.0, a, b);
            let label = if st.stop_requested { "STOPPING..." } else { "STOP" };
            self.text_center(label, pr.x + pr.w / 2.0, pr.y + 38.0, 22.0, TEXT, true);
            if self.hit(hover && !st.stop_requested) {
                update(&self.shared, |s| s.stop_requested = true);
            }
        } else {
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
                match (st.account.clone(), inst.clone()) {
                    (Some(account), Some(inst)) => start_play(self.shared.clone(), account, inst, st.perf_mods, st.hud_mods, st.ram_mb),
                    _ => start_login(self.shared.clone()),
                }
            }
        }

        // last played (left of the Play button)
        self.text_right("LAST PLAYED", pr.x - 22.0, y + 46.0, 12.0, MUTED, true);
        let last = st.last_played.clone().unwrap_or_else(|| "Nothing yet".to_string());
        let last = self.fit(&last, 19.0, pr.x - x - 300.0, true);
        self.text_right(&last, pr.x - 22.0, y + 72.0, 19.0, TEXT, true);

        // instance picture
        let pic = 220.0;
        self.draw_instance_image(inst.as_ref(), x + 30.0, y + 110.0, pic);

        // instance controls
        let cx = x + 30.0 + pic + 36.0;
        let cw = (pr.x - 28.0 - cx).min(420.0).max(200.0);
        let mut cy = y + 118.0;

        self.text("INSTANCE", cx, cy, 12.0, MUTED, true);
        cy += 10.0;
        rrect(cx, cy, cw, 50.0, 10.0, PANEL2);
        let n = st.instances.len();
        let left = Rect::new(cx + 5.0, cy + 6.0, 38.0, 38.0);
        let right = Rect::new(cx + cw - 43.0, cy + 6.0, 38.0, 38.0);
        if self.button("<", left, Btn::Flat, idle && n > 1) {
            self.select_instance((st.selected + n - 1) % n, st);
        }
        if self.button(">", right, Btn::Flat, idle && n > 1) {
            self.select_instance((st.selected + 1) % n, st);
        }
        let name = inst.as_ref().map(|i| i.name.clone()).unwrap_or_else(|| "Loading...".into());
        let name = self.fit(&name, 19.0, cw - 110.0, true);
        self.text_center(&name, cx + cw / 2.0, cy + 32.0, 19.0, TEXT, true);
        cy += 50.0;
        if let Some(i) = &inst {
            let latest = st.versions.first() == Some(&i.version);
            let info = format!(
                "Minecraft {}{}   |   {}",
                i.version,
                if latest { " (latest)" } else { "" },
                if i.fabric { "Fabric" } else { "Vanilla" }
            );
            self.text(&info, cx + 4.0, cy + 22.0, 14.0, PINK, false);
        }
        cy += 40.0;

        let half = (cw - 10.0) / 2.0;
        if self.button("Edit instance", Rect::new(cx, cy, half, 40.0), Btn::Secondary, idle && inst.is_some()) {
            self.open_edit(st, false);
        }
        if self.button("New instance", Rect::new(cx + half + 10.0, cy, half, 40.0), Btn::Secondary, idle && !st.versions.is_empty()) {
            self.open_edit(st, true);
        }
        cy += 40.0 + 30.0;

        let fabric = inst.as_ref().map(|i| i.fabric).unwrap_or(false);
        self.text("PERFORMANCE", cx, cy, 12.0, MUTED, true);
        cy += 10.0;
        if self.switch(Rect::new(cx, cy + 2.0, 46.0, 26.0), st.perf_mods && fabric, idle && fabric) {
            update(&self.shared, |s| {
                s.perf_mods = !s.perf_mods;
                save_settings(s);
            });
        }
        let (perf_text, perf_color) = if fabric {
            ("Auto-add Sodium, Lithium & more FPS mods", TEXT)
        } else {
            ("Performance mods need Fabric", MUTED)
        };
        let perf_text = self.fit(perf_text, 14.0, cw - 60.0, false);
        self.text(&perf_text, cx + 58.0, cy + 20.0, 14.0, perf_color, false);
        cy += 38.0;
        if self.switch(Rect::new(cx, cy + 2.0, 46.0, 26.0), st.hud_mods && fabric, idle && fabric) {
            update(&self.shared, |s| {
                s.hud_mods = !s.hud_mods;
                save_settings(s);
            });
        }
        let (hud_text, hud_color) = if fabric {
            ("OverDrive menu in-game (Right Shift) + HUD", TEXT)
        } else {
            ("The in-game HUD needs Fabric", MUTED)
        };
        let hud_text = self.fit(hud_text, 14.0, cw - 60.0, false);
        self.text(&hud_text, cx + 58.0, cy + 20.0, 14.0, hud_color, false);

        // quick info cards (right column, under Play)
        let on_off = |b: bool| if b && fabric { "On" } else { "Off" };
        let tiles = [
            ("MEMORY", format!("{} GB", st.ram_mb / 1024), "for Minecraft"),
            ("FPS BOOST", on_off(st.perf_mods).to_string(), "Sodium, Lithium & more"),
            ("OVERDRIVE MENU", on_off(st.hud_mods).to_string(), "Right Shift in-game"),
        ];
        let mut ty = y + 118.0;
        for (label, value, hint) in tiles.iter() {
            let tr = Rect::new(pr.x, ty, pr.w, 72.0);
            rrect(tr.x, tr.y, tr.w, tr.h, 12.0, PANEL2);
            let lit = value != "Off";
            rrect(tr.x, tr.y + 14.0, 4.0, tr.h - 28.0, 2.0, if lit { PINK } else { PANEL3 });
            self.text(label, tr.x + 18.0, tr.y + 24.0, 11.0, MUTED, true);
            self.text(value, tr.x + 18.0, tr.y + 50.0, 20.0, if lit { TEXT } else { MUTED }, true);
            let vw = self.tw(value, 20.0, true);
            let hint = self.fit(hint, 12.0, tr.w - vw - 34.0, false);
            self.text(&hint, tr.x + 26.0 + vw, tr.y + 49.0, 12.0, MUTED, false);
            ty += 82.0;
        }

        // status + progress (bottom of the panel)
        let bottom = y + hero_h;
        if let Some(e) = &st.error {
            let lines = self.wrap(e, 14.0, w - 48.0, false);
            let n = lines.len().min(2);
            for (i, line) in lines.iter().take(2).enumerate() {
                let line = if i == 1 && lines.len() > 2 {
                    self.fit(&format!("{line} ..."), 14.0, w - 48.0, false)
                } else {
                    line.clone()
                };
                self.text(&line, x + 24.0, bottom - 22.0 - (n - 1 - i) as f32 * 18.0, 14.0, ERR, false);
            }
        } else if !st.status.is_empty() {
            let status = self.fit(&st.status, 14.0, w - 48.0, false);
            self.text(&status, x + 24.0, bottom - 30.0, 14.0, MUTED, false);
        }
        if st.busy && st.error.is_none() {
            let bx = x + 24.0;
            let bw = w - 48.0;
            let by = bottom - 18.0;
            rrect(bx, by, bw, 6.0, 3.0, PANEL2);
            match st.progress {
                Some(p) => grad_rrect(bx, by, (bw * p.clamp(0.0, 1.0)).max(6.0), 6.0, 3.0, PINK, ACCENT),
                None => {
                    let seg = bw * 0.25;
                    let t = (get_time() as f32 * 0.6).fract();
                    grad_rrect(bx + (bw - seg) * t, by, seg, 6.0, 3.0, PINK, ACCENT);
                }
            }
        }

        // scroll hint
        if max_scroll > 0.0 && self.home_scroll < 4.0 {
            let pulse = ((get_time() * 3.0).sin() as f32 * 3.0).round();
            self.text_center("Scroll for news & credits", x + w / 2.0, y + hero_h + 30.0 + pulse, 13.0, MUTED, false);
        }

        // ----- launcher news -----
        let mut sy = y + hero_h + 52.0;
        self.text("Launcher news", x + 4.0, sy + 6.0, 22.0, TEXT, true);
        let nw = self.tw("Launcher news", 22.0, true);
        self.text("What's new in OverDrive Client", x + 14.0 + nw, sy + 5.0, 13.0, MUTED, false);
        sy += 22.0;
        for (i, entry) in CHANGELOG.iter().enumerate() {
            let ch = news_card_height(entry);
            card(x, sy, w, ch, 14.0, PANEL);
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
            self.text_right(entry.date, x + w - 22.0, sy + 37.0, 13.0, MUTED, false);
            self.text(entry.title, x + 22.0, sy + 72.0, 19.0, TEXT, true);
            for (j, item) in entry.items.iter().enumerate() {
                let iy = sy + 98.0 + j as f32 * 24.0;
                draw_circle(x + 30.0, iy - 5.0, 3.0, PINK);
                let item = self.fit(item, 14.0, w - 70.0, false);
                self.text(&item, x + 42.0, iy, 14.0, TEXT, false);
            }
            sy += ch + 14.0;
        }

        // ----- credits -----
        sy += 24.0;
        self.text("Credits", x + 4.0, sy + 6.0, 22.0, TEXT, true);
        sy += 22.0;
        card(x, sy, w, credits_h - 28.0, 14.0, PANEL);
        let rows = [
            ("Made by", "Choo0py and Pomlo_"),
            ("Launcher", concat!("OverDrive Client v", env!("CARGO_PKG_VERSION"), ", written in Rust")),
            ("Content", "Modrinth, Fabric, Iris and AppleSkin"),
            ("Minecraft", "Mojang Studios. OverDrive is not affiliated with Mojang or Microsoft."),
        ];
        for (i, (k, v)) in rows.iter().enumerate() {
            let ry = sy + 34.0 + i as f32 * 26.0;
            self.text(k, x + 22.0, ry, 14.0, MUTED, true);
            let v = self.fit(v, 14.0, w - 150.0, false);
            self.text(&v, x + 120.0, ry, 14.0, TEXT, false);
        }

        // scrollbar on the right edge
        if max_scroll > 0.0 {
            let bx = x + w + 6.0;
            rrect(bx, top, 4.0, h, 2.0, PANEL);
            let thumb_h = (h * h / total_h).max(30.0);
            let thumb_y = top + (h - thumb_h) * (self.home_scroll / max_scroll);
            rrect(bx, thumb_y, 4.0, thumb_h, 2.0, ACCENT);
        }
    }

    // ----- instances -----

    fn draw_instances(&mut self, st: &State, x: f32, y: f32, w: f32, h: f32) {
        card(x, y, w, h, 14.0, PANEL);
        self.text("Instances", x + 22.0, y + 40.0, 26.0, TEXT, true);
        let tw = self.tw("Instances", 26.0, true);
        self.text("Each one has its own version, mods and worlds", x + 36.0 + tw, y + 39.0, 14.0, MUTED, false);
        let idle = !st.busy && !st.running;
        if self.button("+  New instance", Rect::new(x + w - 22.0 - 180.0, y + 16.0, 180.0, 42.0), Btn::Primary, idle && !st.versions.is_empty()) {
            self.open_edit(st, true);
        }

        let (cw, chh, gap) = (200.0, 250.0, 16.0);
        let gx = x + 22.0;
        let gy = y + 80.0;
        let cols = (((w - 44.0 + gap) / (cw + gap)).floor() as usize).max(1);
        let rows_visible = (((h - 96.0 + gap) / (chh + gap)).floor() as usize).max(1);
        let total_rows = st.instances.len().div_ceil(cols);
        let max_scroll = total_rows.saturating_sub(rows_visible);
        self.instances_scroll = self.scroll_list(Rect::new(x, y, w, h), self.instances_scroll, max_scroll);

        for (i, inst) in st.instances.iter().enumerate() {
            let row = i / cols;
            if row < self.instances_scroll || row >= self.instances_scroll + rows_visible {
                continue;
            }
            let col = i % cols;
            let cx = gx + col as f32 * (cw + gap);
            let cy = gy + (row - self.instances_scroll) as f32 * (chh + gap);
            let r = Rect::new(cx, cy, cw, chh);
            let selected = i == st.selected;
            let hover = self.hovered(r);
            card(cx, cy, cw, chh, 14.0, if hover { PANEL3 } else { PANEL2 });
            if selected {
                // pink outline for the selected one
                rrect(cx, cy, cw, 4.0, 2.0, PINK);
            }
            self.draw_instance_image(Some(inst), cx + 30.0, cy + 20.0, 140.0);
            let name = self.fit(&inst.name, 17.0, cw - 24.0, true);
            self.text_center(&name, cx + cw / 2.0, cy + 186.0, 17.0, TEXT, true);
            let info = format!("{}  |  {}", inst.version, if inst.fabric { "Fabric" } else { "Vanilla" });
            self.text_center(&info, cx + cw / 2.0, cy + 206.0, 13.0, MUTED, false);

            let edit_r = Rect::new(cx + 12.0, cy + chh - 36.0, (cw - 34.0) / 2.0, 28.0);
            let sel_r = Rect::new(cx + 22.0 + (cw - 34.0) / 2.0, cy + chh - 36.0, (cw - 34.0) / 2.0, 28.0);
            if self.button("Edit", edit_r, Btn::Flat, idle) {
                self.select_instance(i, st);
                let mut st2 = st.clone();
                st2.selected = i;
                self.open_edit(&st2, false);
            } else if selected {
                self.button("Selected", sel_r, Btn::Secondary, false);
            } else if self.button("Select", sel_r, Btn::Primary, idle) {
                self.select_instance(i, st);
            }
        }
        self.scrollbar(x + w - 10.0, gy, h - 96.0, self.instances_scroll, rows_visible, total_rows);
    }

    // ----- mods / texture packs / shaders / data packs -----

    fn draw_mods(&mut self, st: &State, x: f32, y: f32, w: f32, h: f32) {
        card(x, y, w, h, 14.0, PANEL);
        let Some(inst) = st.instance().cloned() else {
            self.text("Loading instances...", x + 22.0, y + 40.0, 16.0, MUTED, false);
            return;
        };
        let dir = instances::dir(&inst.id);
        let version = inst.version.clone();
        let kind = self.kind;

        // header
        self.draw_instance_image(Some(&inst), x + 22.0, y + 16.0, 44.0);
        let title = self.fit(&inst.name, 22.0, w * 0.35, true);
        self.text(&title, x + 78.0, y + 36.0, 22.0, TEXT, true);
        let sub = format!("Minecraft {}  |  {}", inst.version, if inst.fabric { "Fabric" } else { "Vanilla" });
        self.text(&sub, x + 78.0, y + 56.0, 13.0, MUTED, false);
        if !st.mods_status.is_empty() {
            let status = self.fit(&st.mods_status, 14.0, w * 0.42, false);
            self.text_right(&status, x + w - 22.0, y + 44.0, 14.0, if st.mods_status_error { ERR } else { MUTED }, false);
        }

        // tabs
        let tab_y = y + 78.0;
        let tab_w = ((w - 44.0 - 30.0) / 4.0).min(190.0);
        for (i, k) in Kind::ALL.iter().enumerate() {
            let r = Rect::new(x + 22.0 + i as f32 * (tab_w + 10.0), tab_y, tab_w, 40.0);
            if self.toggle(k.label(), r, *k == kind, !st.mods_busy) {
                self.kind = *k;
                self.refresh_content(st);
            }
        }

        // mods and shaders need Fabric
        if kind.needs_fabric() && !inst.fabric {
            let ny = tab_y + 70.0;
            rrect(x + 22.0, ny, w - 44.0, 120.0, 12.0, PANEL2);
            self.text(
                &format!("{} need Fabric", kind.label()),
                x + 44.0,
                ny + 40.0,
                20.0,
                TEXT,
                true,
            );
            self.text(
                &format!("\"{}\" uses Vanilla. Switch it to Fabric to add {}.", inst.name, kind.label().to_lowercase()),
                x + 44.0,
                ny + 66.0,
                14.0,
                MUTED,
                false,
            );
            if self.button("Switch to Fabric", Rect::new(x + w - 44.0 - 180.0, ny + 40.0, 180.0, 42.0), Btn::Primary, !st.running) {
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

        // search + upload
        let sy = tab_y + 54.0;
        let sr = Rect::new(x + 22.0, sy, w - 44.0 - 130.0 - 140.0, 44.0);
        let search_text = self.search_text.clone();
        self.text_box(sr, &search_text, &format!("Search {}...", kind.label().to_lowercase()), Focus::Search);
        let enter = self.focus == Focus::Search && !self.blocked && is_key_pressed(KeyCode::Enter);
        let go = self.button("Search", Rect::new(sr.x + sr.w + 10.0, sy, 120.0, 44.0), Btn::Primary, !st.mods_busy);
        if (go || enter) && !st.mods_busy {
            self.search_query = self.search_text.clone();
            self.results_scroll = 0;
            start_search(self.shared.clone(), kind, self.search_query.clone(), version.clone(), 0);
        }
        if self.button("Upload", Rect::new(sr.x + sr.w + 140.0, sy, 130.0, 44.0), Btn::Secondary, !st.mods_busy) {
            start_upload(self.shared.clone(), kind, dir.clone(), version.clone());
        }

        // columns
        let top = sy + 62.0;
        let bottom = y + h - 62.0;
        let lx = x + 22.0;
        let lw = ((w - 66.0) * 0.62).floor();
        let rx = lx + lw + 22.0;
        let rw = x + w - 22.0 - rx;
        let list_top = top + 12.0;

        // ----- results -----
        self.text("FROM MODRINTH", lx, top, 12.0, MUTED, true);
        let results: &[mods::Hit] = if st.results_kind == Some(kind) { &st.search_results } else { &[] };
        let stride = 72.0;
        let row_h = 64.0;
        let visible = ((bottom - list_top + 8.0) / stride).floor().max(1.0) as usize;
        let max_scroll = results.len().saturating_sub(visible);
        self.results_scroll = self.scroll_list(Rect::new(lx, list_top, lw, bottom - list_top), self.results_scroll, max_scroll);
        for (i, hit) in results.iter().enumerate().skip(self.results_scroll).take(visible) {
            let ry = list_top + (i - self.results_scroll) as f32 * stride;
            let row_w = lw - 12.0;
            rrect(lx, ry, row_w, row_h, 10.0, PANEL2);
            self.draw_icon(hit.icon_url.as_deref(), &hit.title, lx + 8.0, ry + 8.0, 48.0);

            let btn = Rect::new(lx + row_w - 112.0, ry + 15.0, 100.0, 34.0);
            let tx = lx + 68.0;
            let max_w = btn.x - tx - 12.0;
            let title = self.fit(&hit.title, 16.0, max_w * 0.62, true);
            self.text(&title, tx, ry + 28.0, 16.0, TEXT, true);
            let downloads = if hit.downloads >= 1_000_000 {
                format!("{}M downloads", hit.downloads / 1_000_000)
            } else {
                format!("{}K downloads", hit.downloads / 1_000)
            };
            let title_w = self.tw(&title, 16.0, true);
            self.text(&downloads, tx + title_w + 10.0, ry + 28.0, 12.0, MUTED, false);
            let desc = self.fit(&hit.description, 13.0, max_w, false);
            self.text(&desc, tx, ry + 48.0, 13.0, MUTED, false);

            // data packs can be added to more than one world, so they never show "Installed"
            let installed = kind != Kind::DataPack && st.installed.iter().any(|m| m.project_id == hit.id);
            let label = if installed {
                "Installed"
            } else if kind == Kind::DataPack {
                "Add"
            } else {
                "Install"
            };
            let style = if installed { Btn::Secondary } else { Btn::Primary };
            if self.button(label, btn, style, !installed && !st.mods_busy) {
                if kind == Kind::DataPack {
                    update(&self.shared, |s| s.pending_datapack = Some(PendingPack::Hit(hit.clone())));
                    self.world_scroll = 0;
                } else {
                    start_install(self.shared.clone(), kind, hit.clone(), dir.clone(), version.clone(), None);
                }
            }
        }
        if results.is_empty() && st.mods_busy {
            self.text("Loading...", lx, list_top + 24.0, 14.0, MUTED, false);
        }
        self.scrollbar(lx + lw - 6.0, list_top, bottom - list_top - 8.0, self.results_scroll, visible, results.len());

        // pages: < Back   Page 1 of 9   Next >
        let page_size = mods::PAGE_SIZE;
        let total = if st.results_kind == Some(kind) { st.search_total } else { 0 };
        let offset = if st.results_kind == Some(kind) { st.search_offset } else { 0 };
        let page = offset / page_size + 1;
        let pages = total.div_ceil(page_size).max(1);
        let py = bottom + 10.0;
        if self.button("<  Back", Rect::new(lx, py, 110.0, 38.0), Btn::Secondary, offset > 0 && !st.mods_busy) {
            self.results_scroll = 0;
            start_search(self.shared.clone(), kind, self.search_query.clone(), version.clone(), offset - page_size);
        }
        self.text_center(&format!("Page {page} of {pages}"), lx + (lw - 12.0) / 2.0, py + 25.0, 14.0, MUTED, true);
        let has_next = offset + page_size < total;
        if self.button("Next  >", Rect::new(lx + lw - 12.0 - 110.0, py, 110.0, 38.0), Btn::Secondary, has_next && !st.mods_busy) {
            self.results_scroll = 0;
            start_search(self.shared.clone(), kind, self.search_query.clone(), version.clone(), offset + page_size);
        }

        // ----- installed -----
        let mine: Vec<&mods::InstalledMod> = st.installed.iter().filter(|m| m.kind() == kind).collect();
        self.text(&format!("IN THIS INSTANCE ({})", mine.len()), rx, top, 12.0, MUTED, true);
        let istride = 54.0;
        let ivisible = ((bottom - list_top + 6.0) / istride).floor().max(1.0) as usize;
        let imax = mine.len().saturating_sub(ivisible);
        self.installed_scroll = self.scroll_list(Rect::new(rx, list_top, rw, bottom - list_top), self.installed_scroll, imax);
        if mine.is_empty() {
            self.text(&format!("No {} yet.", kind.label().to_lowercase()), rx, list_top + 24.0, 14.0, MUTED, false);
            self.text("Install from the list or press Upload.", rx, list_top + 44.0, 14.0, MUTED, false);
        }
        for (i, m) in mine.iter().enumerate().skip(self.installed_scroll).take(ivisible) {
            let ry = list_top + (i - self.installed_scroll) as f32 * istride;
            let row_w = rw - 12.0;
            rrect(rx, ry, row_w, 48.0, 10.0, PANEL2);
            self.draw_icon(m.icon_url.as_deref(), &m.title, rx + 6.0, ry + 6.0, 36.0);
            let title = self.fit(&m.title, 14.0, row_w - 140.0, true);
            self.text(&title, rx + 52.0, ry + 22.0, 14.0, TEXT, true);
            let note = match (&m.world, m.is_local()) {
                (Some(world), _) => format!("World: {world}"),
                (None, true) => "Your file".to_string(),
                (None, false) => "Modrinth".to_string(),
            };
            let note = self.fit(&note, 12.0, row_w - 140.0, false);
            self.text(&note, rx + 52.0, ry + 39.0, 12.0, MUTED, false);
            if self.button("Remove", Rect::new(rx + row_w - 84.0, ry + 9.0, 76.0, 30.0), Btn::Flat, !st.mods_busy) {
                let list = mods::remove(&dir, m);
                let title = m.title.clone();
                update(&self.shared, |s| {
                    s.mods_status = format!("Removed {title}");
                    s.mods_status_error = false;
                    s.installed = list;
                });
            }
        }
        self.scrollbar(rx + rw - 6.0, list_top, bottom - list_top - 8.0, self.installed_scroll, ivisible, mine.len());
        let folder_label = if kind == Kind::DataPack { "Open worlds folder" } else { "Open folder" };
        if self.button(folder_label, Rect::new(rx, py, rw - 12.0, 38.0), Btn::Secondary, true) {
            let path = if kind == Kind::DataPack { dir.join("saves") } else { mods::folder(&dir, kind, None) };
            open_folder(&path);
        }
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
        let profile = st.skin_profile.clone().unwrap_or_default();

        // ---- left: your skin ----
        let lw = 300.0_f32.min(w * 0.36);
        card(x, y, lw, h, 14.0, PANEL);
        self.text("Your skin", x + 22.0, y + 40.0, 22.0, TEXT, true);
        self.text(&account.name, x + 22.0, y + 62.0, 14.0, PINK, true);
        let u = ((h - 170.0) / 32.0).min((lw - 60.0) / 16.0).clamp(4.0, 11.0);
        let (fw, fh) = (16.0 * u, 32.0 * u);
        let fx = x + (lw - fw) / 2.0;
        let fy = y + 84.0 + (h - 170.0 - fh) / 2.0;
        draw_ellipse(fx + fw / 2.0, fy + fh + 6.0, fw * 0.45, 7.0, 0.0, Color::new(0.0, 0.0, 0.0, 0.35));
        match profile.skin_url.as_ref().and_then(|url| self.icons.get(&format!("skin:{url}"))) {
            Some(tex) => App::draw_skin_figure(tex, profile.slim, fx, fy, u),
            None => {
                rrect(fx, fy, fw, fh, 10.0, PANEL2);
                let msg = if busy { "Loading..." } else { "No skin picture" };
                self.text_center(msg, fx + fw / 2.0, fy + fh / 2.0, 14.0, MUTED, false);
            }
        }
        let model = if profile.slim { "Slim arms (Alex)" } else { "Classic arms (Steve)" };
        self.text_center(model, x + lw / 2.0, y + h - 30.0, 13.0, MUTED, false);

        // ---- right: change skin + capes ----
        let rx = x + lw + GAP;
        let rw = w - lw - GAP;
        card(rx, y, rw, h, 14.0, PANEL);
        let mut cy = y + 40.0;
        self.text("Change skin", rx + 22.0, cy, 22.0, TEXT, true);
        cy += 20.0;
        self.text("Use a 64x64 PNG skin, or make one in the Skin editor, download it, then Upload skin. It shows next time you join a world.", rx + 22.0, cy + 4.0, 13.0, MUTED, false);
        cy += 22.0;

        let ok = !busy && !st.running;
        if self.button("Upload skin...", Rect::new(rx + 22.0, cy, 170.0, 42.0), Btn::Primary, ok) {
            let slim = profile.slim;
            skin_job(self.shared.clone(), Some(account.clone()), "Choose a skin file...", "Skin changed!", move |agent, acc| {
                let file = rfd::FileDialog::new().set_title("Choose a skin (64x64 PNG)").add_filter("Skin", &["png"]).pick_file();
                let Some(file) = file else { return Ok(false) };
                let png = skins::check_skin(&file)?;
                skins::upload_skin(agent, acc, &png, slim)?;
                Ok(true)
            });
        }
        // classic / slim
        let sx = rx + 22.0 + 170.0 + 12.0;
        rrect(sx, cy, 220.0, 42.0, 10.0, PANEL2);
        let have_url = profile.skin_url.clone();
        for (i, (label, slim)) in [("Classic arms", false), ("Slim arms", true)].iter().enumerate() {
            let r = Rect::new(sx + 4.0 + i as f32 * 106.0, cy + 4.0, 106.0, 34.0);
            let active = profile.slim == *slim;
            let style = if active { Btn::Primary } else { Btn::Flat };
            if self.button(label, r, style, ok && !active && have_url.is_some()) {
                let url = have_url.clone().unwrap_or_default();
                let slim = *slim;
                skin_job(self.shared.clone(), Some(account.clone()), "Changing arm style...", "Arm style changed!", move |agent, acc| {
                    skins::set_model(agent, acc, &url, slim)?;
                    Ok(true)
                });
            }
        }
        if self.button("Skin editor", Rect::new(sx + 232.0 + 130.0 + 12.0, cy, 140.0, 42.0), Btn::Secondary, true) {
            open_url("https://www.minecraftskins.com/skin-editor/");
        }
        if self.button("Reset skin", Rect::new(sx + 232.0, cy, 130.0, 42.0), Btn::Secondary, ok) {
            skin_job(self.shared.clone(), Some(account.clone()), "Resetting your skin...", "Skin reset to the default.", |agent, acc| {
                skins::reset_skin(agent, acc)?;
                Ok(true)
            });
        }
        cy += 42.0 + 34.0;

        // capes
        draw_line(rx + 22.0, cy - 16.0, rx + rw - 22.0, cy - 16.0, 1.0, PANEL2);
        self.text("Cape", rx + 22.0, cy + 8.0, 22.0, TEXT, true);
        cy += 26.0;
        let (tw, th) = (112.0, 156.0);
        let per_row = (((rw - 44.0 + 12.0) / (tw + 12.0)).floor() as usize).max(1);
        let any_active = profile.capes.iter().any(|c| c.active);
        let mut tiles: Vec<(Option<skins::Cape>, bool)> = vec![(None, !any_active)];
        tiles.extend(profile.capes.iter().cloned().map(|c| {
            let a = c.active;
            (Some(c), a)
        }));
        for (i, (cape, active)) in tiles.iter().enumerate() {
            let tx = rx + 22.0 + (i % per_row) as f32 * (tw + 12.0);
            let ty = cy + (i / per_row) as f32 * (th + 12.0);
            if ty + th > y + h - 40.0 {
                break;
            }
            let r = Rect::new(tx, ty, tw, th);
            let hover = self.hovered(r) && ok;
            rrect(tx, ty, tw, th, 12.0, if hover { PANEL3 } else { PANEL2 });
            if *active {
                draw_rectangle_lines(tx + 1.0, ty + 1.0, tw - 2.0, th - 2.0, 2.0, PINK);
            }
            let (pw, ph) = (60.0, 96.0);
            let (px, py) = (tx + (tw - pw) / 2.0, ty + 14.0);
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
                    draw_line(px + 12.0, py + 20.0, px + pw - 12.0, py + ph - 20.0, 3.0, MUTED);
                }
            }
            let name = cape.as_ref().map(|c| c.alias.clone()).unwrap_or_else(|| "No cape".into());
            let name = self.fit(&name, 13.0, tw - 12.0, true);
            self.text_center(&name, tx + tw / 2.0, ty + th - 26.0, 13.0, TEXT, true);
            self.text_center(if *active { "Wearing" } else { "Click to wear" }, tx + tw / 2.0, ty + th - 10.0, 11.0, if *active { PINK } else { MUTED }, false);
            if self.hit(hover && !*active) {
                let id = cape.as_ref().map(|c| c.id.clone());
                skin_job(self.shared.clone(), Some(account.clone()), "Changing your cape...", "Cape changed!", move |agent, acc| {
                    skins::set_cape(agent, acc, id.as_deref())?;
                    Ok(true)
                });
            }
        }
        if profile.capes.is_empty() && !busy && st.skin_profile.is_some() {
            let ty = cy + th + 18.0;
            self.text("You don't own any Minecraft capes yet. Capes come from Mojang (Migrator, events, Minecon...).", rx + 22.0, ty, 13.0, MUTED, false);
        }

        // status
        if !st.skin_status.is_empty() {
            let s = self.fit(&st.skin_status, 14.0, rw - 44.0, false);
            self.text(&s, rx + 22.0, y + h - 22.0, 14.0, if st.skin_error { ERR } else { PINK }, false);
        }
        if !busy && self.button("Refresh", Rect::new(rx + rw - 22.0 - 110.0, y + 16.0, 110.0, 36.0), Btn::Flat, true) {
            start_skin_load(self.shared.clone(), Some(account.clone()), String::new());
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
            "Performance mods",
            "Adds Sodium, Lithium, FerriteCore, Entity Culling, ImmediatelyFast, ModernFix and Dynamic FPS to Fabric instances.",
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
                    start_install(self.shared.clone(), Kind::DataPack, hit, dir, inst.version.clone(), Some(world))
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
        search_text: String::new(),
        search_query: String::new(),
        focus: Focus::None,
        results_scroll: 0,
        installed_scroll: 0,
        instances_scroll: 0,
        world_scroll: 0,
        home_scroll: 0.0,
        home_target: 0.0,
        shop_scroll: 0.0,
        account_menu: false,
        edit: None,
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
                Focus::None => {}
            }
        }

        // pictures that finished loading -> textures
        let ready = shared.lock().map(|mut s| std::mem::take(&mut s.icon_queue)).unwrap_or_default();
        for (key, w, h, raw) in ready {
            let tex = Texture2D::from_rgba8(w as u16, h as u16, &raw);
            let pixel_art = key.starts_with("skin:") || key.starts_with("cape:");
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

        next_frame().await;
    }
}
