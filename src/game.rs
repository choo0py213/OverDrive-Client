//! Downloads real Minecraft: Java Edition from Mojang (game, libraries, assets
//! and the right Java) and launches it with your account.

use crate::auth::Account;
use serde_json::Value;
use std::collections::HashMap;
use std::fs::{self, File};
use std::io;
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use ureq::Agent;

const VERSION_MANIFEST: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";
const JAVA_RUNTIMES: &str =
    "https://launchermeta.mojang.com/v1/products/java-runtime/2ec0cc96c44e5a76b9c8b7c39df7210883d12871/all.json";
const ASSET_SERVER: &str = "https://resources.download.minecraft.net";
const DOWNLOAD_THREADS: usize = 8;

/// Progress callback: (status text, progress 0..1 or None).
pub type Report<'a> = &'a (dyn Fn(String, Option<f32>) + Sync);

/// Everything lives in %APPDATA%\.overdrive (like .minecraft, but separate).
pub fn data_dir() -> PathBuf {
    let appdata = std::env::var("APPDATA").unwrap_or_else(|_| ".".into());
    PathBuf::from(appdata).join(".overdrive")
}

struct Job {
    url: String,
    path: PathBuf,
    size: Option<u64>,
}

/// All full releases, newest first.
pub fn list_releases(agent: &Agent) -> Result<Vec<String>, String> {
    let manifest = get_json(agent, VERSION_MANIFEST)?;
    let list = manifest["versions"]
        .as_array()
        .ok_or("The version list is empty")?
        .iter()
        .filter(|v| v["type"].as_str() == Some("release"))
        .filter_map(|v| v["id"].as_str().map(|s| s.to_string()))
        .collect::<Vec<_>>();
    if list.is_empty() {
        return Err("The version list is empty".into());
    }
    Ok(list)
}

/// Downloads one file (used for mods).
pub fn download_file(agent: &Agent, url: &str, path: &std::path::Path, size: Option<u64>) -> Result<(), String> {
    download(agent, &Job { url: url.to_string(), path: path.to_path_buf(), size })
}

/// "group:artifact:version[:classifier]" -> "group/path/artifact/version/artifact-version[-classifier].jar"
fn maven_path(name: &str) -> Option<String> {
    let parts: Vec<&str> = name.split(':').collect();
    if parts.len() < 3 {
        return None;
    }
    let (group, artifact, version) = (parts[0].replace('.', "/"), parts[1], parts[2]);
    let file = match parts.get(3) {
        Some(classifier) => format!("{artifact}-{version}-{classifier}.jar"),
        None => format!("{artifact}-{version}.jar"),
    };
    Some(format!("{group}/{artifact}/{version}/{file}"))
}

/// "group:artifact:version[:classifier]" -> "group:artifact[:classifier]" (to spot duplicates)
fn library_key(name: &str) -> String {
    let parts: Vec<&str> = name.split(':').collect();
    match parts.len() {
        0..=2 => name.to_string(),
        3 => format!("{}:{}", parts[0], parts[1]),
        _ => format!("{}:{}:{}", parts[0], parts[1], parts[3]),
    }
}

fn get_json(agent: &Agent, url: &str) -> Result<Value, String> {
    agent
        .get(url)
        .call()
        .map_err(|e| format!("Couldn't reach {url}: {e}"))?
        .into_json::<Value>()
        .map_err(|e| format!("Bad data from {url}: {e}"))
}

fn download(agent: &Agent, job: &Job) -> Result<(), String> {
    // already have it?
    if let Ok(meta) = fs::metadata(&job.path) {
        let ok = match job.size {
            Some(size) => meta.len() == size,
            None => meta.len() > 0,
        };
        if ok {
            return Ok(());
        }
    }
    if let Some(parent) = job.path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Couldn't create {}: {e}", parent.display()))?;
    }

    let tmp = PathBuf::from(format!("{}.part", job.path.display()));
    let mut last = String::new();
    for _ in 0..3 {
        match agent.get(&job.url).call() {
            Ok(resp) => {
                let mut reader = resp.into_reader();
                let result = File::create(&tmp).and_then(|mut f| io::copy(&mut reader, &mut f).map(|_| ()));
                match result {
                    Ok(()) => {
                        fs::rename(&tmp, &job.path)
                            .map_err(|e| format!("Couldn't save {}: {e}", job.path.display()))?;
                        return Ok(());
                    }
                    Err(e) => last = e.to_string(),
                }
            }
            Err(e) => last = e.to_string(),
        }
    }
    Err(format!("Couldn't download {}: {last}", job.url))
}

fn download_all(agent: &Agent, jobs: Vec<Job>, label: &str, report: Report) -> Result<(), String> {
    let total = jobs.len();
    if total == 0 {
        return Ok(());
    }
    let queue = Mutex::new(jobs);
    let done = AtomicUsize::new(0);
    let failed: Mutex<Option<String>> = Mutex::new(None);

    std::thread::scope(|s| {
        for _ in 0..DOWNLOAD_THREADS {
            s.spawn(|| loop {
                if failed.lock().map(|f| f.is_some()).unwrap_or(true) {
                    break;
                }
                let job = queue.lock().ok().and_then(|mut q| q.pop());
                let Some(job) = job else { break };
                if let Err(e) = download(agent, &job) {
                    if let Ok(mut f) = failed.lock() {
                        *f = Some(e);
                    }
                    break;
                }
                let n = done.fetch_add(1, Ordering::Relaxed) + 1;
                if n % 25 == 0 || n == total {
                    report(format!("{label} ({n}/{total})"), Some(n as f32 / total as f32));
                }
            });
        }
    });

    match failed.into_inner().unwrap_or(None) {
        Some(e) => Err(e),
        None => Ok(()),
    }
}

/// Mojang's "rules": decide if a library/argument applies to 64-bit Windows.
fn rules_allow(rules: Option<&Value>) -> bool {
    let Some(rules) = rules.and_then(|r| r.as_array()) else {
        return true;
    };
    let mut allowed = false;
    for rule in rules {
        let mut matches = true;
        if let Some(os) = rule.get("os") {
            if let Some(name) = os.get("name").and_then(|v| v.as_str()) {
                if name != "windows" {
                    matches = false;
                }
            }
            if let Some(arch) = os.get("arch").and_then(|v| v.as_str()) {
                if arch != "x86_64" && arch != "amd64" {
                    matches = false;
                }
            }
        }
        if rule.get("features").is_some() {
            matches = false; // demo mode, custom resolution, quick play...
        }
        if matches {
            allowed = rule["action"].as_str() == Some("allow");
        }
    }
    allowed
}

fn flatten_args(list: &Value) -> Vec<String> {
    let mut out = Vec::new();
    let Some(items) = list.as_array() else {
        return out;
    };
    for item in items {
        if let Some(s) = item.as_str() {
            out.push(s.to_string());
            continue;
        }
        if !rules_allow(item.get("rules")) {
            continue;
        }
        match &item["value"] {
            Value::String(s) => out.push(s.clone()),
            Value::Array(values) => {
                for v in values {
                    if let Some(s) = v.as_str() {
                        out.push(s.to_string());
                    }
                }
            }
            _ => {}
        }
    }
    out
}

/// Unzips the native DLLs old Minecraft versions need.
fn extract_natives(jar: &std::path::Path, dir: &std::path::Path) -> Result<(), String> {
    let file = File::open(jar).map_err(|e| format!("Couldn't open {}: {e}", jar.display()))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("Couldn't read {}: {e}", jar.display()))?;
    for i in 0..zip.len() {
        let mut entry = zip.by_index(i).map_err(|e| e.to_string())?;
        if entry.is_dir() {
            continue;
        }
        let Some(name) = entry.enclosed_name() else { continue };
        if name.starts_with("META-INF") {
            continue;
        }
        let out = dir.join(name);
        if out.exists() {
            continue;
        }
        if let Some(parent) = out.parent() {
            let _ = fs::create_dir_all(parent);
        }
        let mut f = File::create(&out).map_err(|e| e.to_string())?;
        io::copy(&mut entry, &mut f).map_err(|e| e.to_string())?;
    }
    Ok(())
}

/// Downloads whatever is missing and starts Minecraft. Returns the game process.
pub fn launch(
    agent: &Agent,
    account: &Account,
    version_id: &str,
    fabric: bool,
    ram_mb: u32,
    game_dir: &std::path::Path,
    report: Report,
) -> Result<Child, String> {
    let base = data_dir();
    let libraries_dir = base.join("libraries");
    let assets_dir = base.join("assets");
    let game_dir = game_dir.to_path_buf();
    fs::create_dir_all(game_dir.join("mods")).map_err(|e| e.to_string())?;
    let version_id = version_id.to_string();

    // ----- version -----
    report(format!("Getting Minecraft {version_id}..."), None);
    let manifest = get_json(agent, VERSION_MANIFEST)?;
    let version_url = manifest["versions"]
        .as_array()
        .and_then(|list| list.iter().find(|v| v["id"].as_str() == Some(version_id.as_str())))
        .and_then(|v| v["url"].as_str())
        .ok_or_else(|| format!("Couldn't find Minecraft {version_id}"))?
        .to_string();

    let version_dir = base.join("versions").join(&version_id);
    fs::create_dir_all(&version_dir).map_err(|e| e.to_string())?;
    let version = get_json(agent, &version_url)?;
    let _ = fs::write(version_dir.join(format!("{version_id}.json")), version.to_string());

    let mut jobs = Vec::new();

    // ----- game jar -----
    let client_jar = version_dir.join(format!("{version_id}.jar"));
    let client = &version["downloads"]["client"];
    jobs.push(Job {
        url: client["url"].as_str().ok_or("No game download in version file")?.to_string(),
        path: client_jar.clone(),
        size: client["size"].as_u64(),
    });

    // ----- libraries -----
    let mut vanilla_libs: Vec<(String, PathBuf)> = Vec::new();
    let mut native_jars: Vec<PathBuf> = Vec::new();
    if let Some(libs) = version["libraries"].as_array() {
        for lib in libs {
            if !rules_allow(lib.get("rules")) {
                continue;
            }
            let name = lib["name"].as_str().unwrap_or("");
            if name.ends_with(":natives-windows-x86") || name.ends_with(":natives-windows-arm64") {
                continue;
            }
            // old versions (before 1.19): native DLLs come in a separate jar we have to unzip
            if let Some(classifier) = lib["natives"]["windows"].as_str() {
                let classifier = classifier.replace("${arch}", "64");
                let native = &lib["downloads"]["classifiers"][classifier.as_str()];
                if let (Some(path), Some(url)) = (native["path"].as_str(), native["url"].as_str()) {
                    let full = libraries_dir.join(path);
                    native_jars.push(full.clone());
                    jobs.push(Job { url: url.to_string(), path: full, size: native["size"].as_u64() });
                }
            }
            let artifact = &lib["downloads"]["artifact"];
            let (Some(path), Some(url)) = (artifact["path"].as_str(), artifact["url"].as_str()) else {
                continue;
            };
            let full = libraries_dir.join(path);
            vanilla_libs.push((library_key(name), full.clone()));
            jobs.push(Job { url: url.to_string(), path: full, size: artifact["size"].as_u64() });
        }
    }

    // ----- Fabric (mod loader) -----
    let mut main_class = version["mainClass"].as_str().ok_or("No main class in version file")?.to_string();
    let mut fabric_libs: Vec<(String, PathBuf)> = Vec::new();
    let mut fabric_jvm: Vec<String> = Vec::new();
    let mut fabric_game: Vec<String> = Vec::new();
    if fabric {
        report("Getting Fabric...".into(), None);
        let loaders = get_json(agent, &format!("https://meta.fabricmc.net/v2/versions/loader/{version_id}"))?;
        let loader_list = loaders.as_array().cloned().unwrap_or_default();
        let loader = loader_list
            .iter()
            .find(|l| l["loader"]["stable"].as_bool() == Some(true))
            .or_else(|| loader_list.first())
            .and_then(|l| l["loader"]["version"].as_str())
            .ok_or_else(|| format!("Fabric doesn't support Minecraft {version_id} yet. Pick another version or use Vanilla."))?
            .to_string();
        let profile = get_json(
            agent,
            &format!("https://meta.fabricmc.net/v2/versions/loader/{version_id}/{loader}/profile/json"),
        )?;
        if let Some(m) = profile["mainClass"].as_str() {
            main_class = m.to_string();
        }
        if let Some(libs) = profile["libraries"].as_array() {
            for lib in libs {
                let Some(name) = lib["name"].as_str() else { continue };
                let Some(path) = maven_path(name) else { continue };
                let repo = lib["url"].as_str().unwrap_or("https://maven.fabricmc.net/");
                let repo = if repo.ends_with('/') { repo.to_string() } else { format!("{repo}/") };
                let full = libraries_dir.join(&path);
                fabric_libs.push((library_key(name), full.clone()));
                jobs.push(Job { url: format!("{repo}{path}"), path: full, size: lib["size"].as_u64() });
            }
        }
        fabric_jvm = flatten_args(&profile["arguments"]["jvm"]);
        fabric_game = flatten_args(&profile["arguments"]["game"]);
    }

    // Fabric's libraries win if both have the same one
    let mut classpath: Vec<PathBuf> = fabric_libs.iter().map(|(_, p)| p.clone()).collect();
    for (key, path) in &vanilla_libs {
        if !fabric_libs.iter().any(|(k, _)| k == key) {
            classpath.push(path.clone());
        }
    }
    classpath.push(client_jar.clone());

    // ----- assets (sounds, languages, textures...) -----
    report("Checking game assets...".into(), None);
    let asset_index_id = version["assetIndex"]["id"].as_str().ok_or("No asset index")?.to_string();
    let asset_index_url = version["assetIndex"]["url"].as_str().ok_or("No asset index link")?;
    let index = get_json(agent, asset_index_url)?;
    let index_dir = assets_dir.join("indexes");
    fs::create_dir_all(&index_dir).map_err(|e| e.to_string())?;
    fs::write(index_dir.join(format!("{asset_index_id}.json")), index.to_string()).map_err(|e| e.to_string())?;
    if let Some(objects) = index["objects"].as_object() {
        for obj in objects.values() {
            let Some(hash) = obj["hash"].as_str() else { continue };
            if hash.len() < 2 {
                continue;
            }
            let prefix = &hash[..2];
            jobs.push(Job {
                url: format!("{ASSET_SERVER}/{prefix}/{hash}"),
                path: assets_dir.join("objects").join(prefix).join(hash),
                size: obj["size"].as_u64(),
            });
        }
    }

    // ----- Java (Mojang's own runtime, the version this Minecraft needs) -----
    report("Checking Java...".into(), None);
    let component = version["javaVersion"]["component"]
        .as_str()
        .unwrap_or("java-runtime-delta")
        .to_string();
    let runtime_dir = base.join("runtime").join(&component);
    let runtimes = get_json(agent, JAVA_RUNTIMES)?;
    let runtime_manifest_url = runtimes["windows-x64"][component.as_str()][0]["manifest"]["url"]
        .as_str()
        .ok_or_else(|| format!("Mojang has no Java called {component} for Windows"))?
        .to_string();
    let runtime_manifest = get_json(agent, &runtime_manifest_url)?;
    if let Some(files) = runtime_manifest["files"].as_object() {
        for (rel, info) in files {
            match info["type"].as_str() {
                Some("directory") => {
                    let _ = fs::create_dir_all(runtime_dir.join(rel));
                }
                Some("file") => {
                    let raw = &info["downloads"]["raw"];
                    if let Some(url) = raw["url"].as_str() {
                        jobs.push(Job { url: url.to_string(), path: runtime_dir.join(rel), size: raw["size"].as_u64() });
                    }
                }
                _ => {}
            }
        }
    }

    // ----- download everything missing -----
    download_all(agent, jobs, &format!("Downloading Minecraft {version_id}"), report)?;

    let java = runtime_dir.join("bin").join("javaw.exe");
    if !java.exists() {
        return Err(format!("Java didn't install correctly ({})", java.display()));
    }
    let natives_dir = version_dir.join("natives");
    fs::create_dir_all(&natives_dir).map_err(|e| e.to_string())?;
    for jar in &native_jars {
        extract_natives(jar, &natives_dir)?;
    }

    // ----- arguments -----
    let cp = classpath.iter().map(|p| p.display().to_string()).collect::<Vec<_>>().join(";");
    let mut vars: HashMap<&str, String> = HashMap::new();
    vars.insert("natives_directory", natives_dir.display().to_string());
    vars.insert("launcher_name", "OverDrive".into());
    vars.insert("launcher_version", env!("CARGO_PKG_VERSION").into());
    vars.insert("classpath", cp);
    vars.insert("classpath_separator", ";".into());
    vars.insert("library_directory", libraries_dir.display().to_string());
    vars.insert("auth_player_name", account.name.clone());
    vars.insert("version_name", version_id.clone());
    vars.insert("game_directory", game_dir.display().to_string());
    vars.insert("assets_root", assets_dir.display().to_string());
    vars.insert("assets_index_name", asset_index_id.clone());
    vars.insert("auth_uuid", account.uuid.clone());
    vars.insert("auth_access_token", account.access_token.clone());
    vars.insert("clientid", String::new());
    vars.insert("auth_xuid", account.xuid.clone());
    vars.insert("user_type", "msa".into());
    vars.insert("version_type", version["type"].as_str().unwrap_or("release").to_string());
    vars.insert("user_properties", "{}".into());
    vars.insert("auth_session", format!("token:{}:{}", account.access_token, account.uuid));

    let fill = |arg: &str| -> String {
        let mut s = arg.to_string();
        for (key, value) in &vars {
            s = s.replace(&format!("${{{key}}}"), value);
        }
        s
    };

    // new versions list arguments in "arguments", old ones (1.12 and older) in "minecraftArguments"
    let (jvm_args, game_args) = match version["minecraftArguments"].as_str() {
        Some(old) if version["arguments"].is_null() => (
            vec![
                "-Djava.library.path=${natives_directory}".to_string(),
                "-cp".to_string(),
                "${classpath}".to_string(),
            ],
            old.split_whitespace().map(|s| s.to_string()).collect::<Vec<_>>(),
        ),
        _ => (
            flatten_args(&version["arguments"]["jvm"]),
            flatten_args(&version["arguments"]["game"]),
        ),
    };

    // Java tuned for smooth FPS: G1 garbage collector with short pauses, so the game
    // doesn't stutter when it cleans up memory.
    // Starts small (less memory used) and only grows when the game needs it.
    let mut args: Vec<String> = vec![format!("-Xmx{ram_mb}M"), format!("-Xms{}M", (ram_mb / 4).clamp(512, 1024))];
    for flag in [
        "-XX:+IgnoreUnrecognizedVMOptions", // newer flags below are skipped on older Java
        "-XX:+UseCompactObjectHeaders",     // Java 25+: ~10-20% less memory
        "-XX:+UnlockExperimentalVMOptions",
        "-XX:+UseG1GC",
        "-XX:G1NewSizePercent=20",
        "-XX:G1ReservePercent=20",
        "-XX:MaxGCPauseMillis=50",
        "-XX:G1HeapRegionSize=32M",
        "-XX:+ParallelRefProcEnabled",
        "-XX:+DisableExplicitGC",
        "-XX:+UseStringDeduplication",
    ] {
        args.push(flag.to_string());
    }
    args.extend(jvm_args.iter().map(|a| fill(a.as_str())));
    args.extend(fabric_jvm.iter().map(|a| fill(a.as_str())));
    args.push(main_class);
    args.extend(game_args.iter().map(|a| fill(a.as_str())));
    args.extend(fabric_game.iter().map(|a| fill(a.as_str())));

    // ----- start -----
    report(format!("Starting Minecraft {version_id}..."), None);
    let log = File::create(base.join("overdrive-game.log")).map_err(|e| e.to_string())?;
    let log_err = log.try_clone().map_err(|e| e.to_string())?;
    prefer_nvidia_gpu(&java);
    let mut cmd = Command::new(&java);
    cmd.args(&args).current_dir(&game_dir).stdout(Stdio::from(log)).stderr(Stdio::from(log_err));
    #[cfg(windows)]
    {
        // a bit more CPU time for Minecraft than other programs get
        use std::os::windows::process::CommandExt;
        const ABOVE_NORMAL_PRIORITY_CLASS: u32 = 0x0000_8000;
        cmd.creation_flags(ABOVE_NORMAL_PRIORITY_CLASS);
    }
    cmd.spawn().map_err(|e| format!("Couldn't start Java: {e}"))
}

/// Max FPS game settings (options.txt in the instance folder).
/// The first time: a full FPS setup. After that only the frame limit and VSync are kept
/// unlimited / off, so your own changes (render distance, graphics...) stay.
pub fn apply_fps_settings(game_dir: &Path) {
    let file = game_dir.join("options.txt");
    let marker = game_dir.join("overdrive-fps-settings");
    let first_time = !marker.exists();
    let mut want: Vec<(&str, &str)> = vec![("maxFps", "260"), ("enableVsync", "false")];
    if first_time {
        want.extend([
            ("graphicsMode", "0"),         // Fast
            ("renderDistance", "10"),
            ("simulationDistance", "8"),
            ("particles", "1"),            // Decreased
            ("renderClouds", "\"false\""),
            ("entityShadows", "false"),
            ("biomeBlendRadius", "0"),
            ("ao", "false"),               // smooth lighting off
            ("mipmapLevels", "2"),
            ("entityDistanceScaling", "0.75"),
            ("prioritizeChunkUpdates", "0"),
        ]);
    }
    let old = std::fs::read_to_string(&file).unwrap_or_default();
    let mut lines: Vec<String> = old.lines().map(str::to_string).collect();
    for (key, value) in &want {
        let prefix = format!("{key}:");
        match lines.iter_mut().find(|l| l.starts_with(&prefix)) {
            Some(l) => *l = format!("{key}:{value}"),
            None => lines.push(format!("{key}:{value}")),
        }
    }
    let _ = std::fs::create_dir_all(game_dir);
    if std::fs::write(&file, lines.join("\n") + "\n").is_ok() && first_time {
        let _ = std::fs::write(&marker, "OverDrive set the Max FPS settings once. Delete this file to set them again.\n");
    }
}

/// Laptops with an RTX 4050 / 4060 also have a weaker built-in GPU, and Windows often runs
/// Java on the weak one. This tells Windows to always use the high-performance (NVIDIA) GPU
/// for Minecraft's Java - the same as Settings > System > Display > Graphics > High performance.
pub fn prefer_nvidia_gpu(java: &Path) {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        let path = java.to_string_lossy().to_string();
        let mut targets = vec![path.clone()];
        // set it for both java.exe and javaw.exe in the same folder
        if path.to_lowercase().ends_with("javaw.exe") {
            targets.push(path[..path.len() - 9].to_string() + "java.exe");
        } else if path.to_lowercase().ends_with("java.exe") {
            targets.push(path[..path.len() - 8].to_string() + "javaw.exe");
        }
        for exe in targets {
            let _ = Command::new("reg")
                .args([
                    "add",
                    r"HKCU\Software\Microsoft\DirectX\UserGpuPreferences",
                    "/v",
                    &exe,
                    "/t",
                    "REG_SZ",
                    "/d",
                    "GpuPreference=2;",
                    "/f",
                ])
                .creation_flags(CREATE_NO_WINDOW)
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .status();
        }
    }
    #[cfg(not(windows))]
    let _ = java;
}
