//! Microsoft -> Xbox Live -> Minecraft login.
//! Uses Microsoft's "device code" login: you get a short code, type it in at
//! microsoft.com/link, and the launcher picks up the login by itself.

use serde::{Deserialize, Serialize};
use serde_json::{json, Value};
use std::fs;
use std::path::PathBuf;
use std::time::{Duration, Instant};

/// Public Microsoft app IDs used by Minecraft launchers (tried in order).
const CLIENT_IDS: [&str; 2] = ["00000000402b5328", "00000000441cc96b"];
const SCOPE: &str = "service::user.auth.xboxlive.com::MBI_SSL";
const DEVICE_CODE_URL: &str = "https://login.live.com/oauth20_connect.srf";
const TOKEN_URL: &str = "https://login.live.com/oauth20_token.srf";

/// What's saved on disk so you stay logged in.
#[derive(Clone, Serialize, Deserialize)]
pub struct Saved {
    pub client_id: String,
    pub refresh_token: String,
    pub name: String,
}

/// A logged-in Minecraft account, ready to play.
#[derive(Clone, Default)]
pub struct Account {
    pub name: String,
    pub uuid: String,
    pub access_token: String,
    pub xuid: String,
}

pub struct DeviceCode {
    pub client_id: String,
    pub user_code: String,
    pub device_code: String,
    pub verification_uri: String,
    pub interval: u64,
    pub expires_in: u64,
}

pub fn agent() -> ureq::Agent {
    let tls = native_tls::TlsConnector::new().expect("Windows TLS isn't available");
    ureq::AgentBuilder::new()
        .tls_connector(std::sync::Arc::new(tls))
        .timeout_connect(Duration::from_secs(15))
        .timeout_read(Duration::from_secs(60))
        .user_agent(concat!("OverDriveClient/", env!("CARGO_PKG_VERSION")))
        .build()
}

/// Turns any HTTP reply (including 4xx/5xx) into (status, json).
pub fn read(result: Result<ureq::Response, ureq::Error>) -> Result<(u16, Value), String> {
    match result {
        Ok(resp) => {
            let status = resp.status();
            let body = resp.into_json::<Value>().unwrap_or(Value::Null);
            Ok((status, body))
        }
        Err(ureq::Error::Status(code, resp)) => {
            let body = resp.into_json::<Value>().unwrap_or(Value::Null);
            Ok((code, body))
        }
        Err(e) => Err(format!("No connection: {e}")),
    }
}

fn get_str(v: &Value, key: &str) -> Result<String, String> {
    v[key]
        .as_str()
        .map(|s| s.to_string())
        .ok_or_else(|| format!("Missing '{key}' in reply: {v}"))
}

// ===== Microsoft =====

pub fn start_device_login(agent: &ureq::Agent) -> Result<DeviceCode, String> {
    let mut last = String::new();
    for id in CLIENT_IDS {
        let (code, v) = read(agent.post(DEVICE_CODE_URL).send_form(&[
            ("client_id", id),
            ("scope", SCOPE),
            ("response_type", "device_code"),
        ]))?;
        if code == 200 {
            if let (Some(user_code), Some(device_code)) = (v["user_code"].as_str(), v["device_code"].as_str()) {
                return Ok(DeviceCode {
                    client_id: id.to_string(),
                    user_code: user_code.to_string(),
                    device_code: device_code.to_string(),
                    verification_uri: v["verification_uri"]
                        .as_str()
                        .unwrap_or("https://www.microsoft.com/link")
                        .to_string(),
                    interval: v["interval"].as_u64().unwrap_or(5),
                    expires_in: v["expires_in"].as_u64().unwrap_or(900),
                });
            }
        }
        last = format!("{code} {v}");
    }
    Err(format!("Microsoft didn't give a login code ({last})"))
}

/// Waits until you finish logging in in the browser. Returns (access token, refresh token).
pub fn poll_device_login(agent: &ureq::Agent, dc: &DeviceCode) -> Result<(String, String), String> {
    let deadline = Instant::now() + Duration::from_secs(dc.expires_in);
    let mut interval = dc.interval.max(1);
    loop {
        std::thread::sleep(Duration::from_secs(interval));
        if Instant::now() > deadline {
            return Err("The login code expired. Press Login to try again.".into());
        }
        let (code, v) = read(agent.post(TOKEN_URL).send_form(&[
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
            ("client_id", dc.client_id.as_str()),
            ("device_code", dc.device_code.as_str()),
        ]))?;
        if code == 200 {
            let access = get_str(&v, "access_token")?;
            let refresh = v["refresh_token"].as_str().unwrap_or("").to_string();
            return Ok((access, refresh));
        }
        match v["error"].as_str().unwrap_or("") {
            "authorization_pending" => {}
            "slow_down" => interval += 5,
            "authorization_declined" => return Err("Login was cancelled.".into()),
            "expired_token" => return Err("The login code expired. Press Login to try again.".into()),
            _ => return Err(format!("Microsoft login failed ({code}): {v}")),
        }
    }
}

/// Uses the saved refresh token to log in without the browser.
pub fn refresh(agent: &ureq::Agent, saved: &Saved) -> Result<(String, String), String> {
    let (code, v) = read(agent.post(TOKEN_URL).send_form(&[
        ("grant_type", "refresh_token"),
        ("client_id", saved.client_id.as_str()),
        ("refresh_token", saved.refresh_token.as_str()),
        ("scope", SCOPE),
    ]))?;
    if code != 200 {
        return Err(format!("Saved login has expired ({code})"));
    }
    let access = get_str(&v, "access_token")?;
    let refresh = v["refresh_token"].as_str().unwrap_or(&saved.refresh_token).to_string();
    Ok((access, refresh))
}

// ===== Xbox Live + Minecraft =====

pub fn minecraft_login(agent: &ureq::Agent, ms_token: &str) -> Result<Account, String> {
    // 1. Xbox Live user token
    let mut xbl = None;
    let mut last = String::new();
    for prefix in ["d=", "t=", ""] {
        let body = json!({
            "Properties": {
                "AuthMethod": "RPS",
                "SiteName": "user.auth.xboxlive.com",
                "RpsTicket": format!("{prefix}{ms_token}")
            },
            "RelyingParty": "http://auth.xboxlive.com",
            "TokenType": "JWT"
        });
        let (code, v) = read(
            agent
                .post("https://user.auth.xboxlive.com/user/authenticate")
                .set("Accept", "application/json")
                .send_json(body),
        )?;
        if code == 200 {
            xbl = Some(v);
            break;
        }
        last = format!("{code} {v}");
    }
    let xbl = xbl.ok_or_else(|| format!("Xbox Live sign-in failed ({last})"))?;
    let xbl_token = get_str(&xbl, "Token")?;
    let uhs = xbl["DisplayClaims"]["xui"][0]["uhs"]
        .as_str()
        .ok_or("Xbox Live reply is missing the user hash")?
        .to_string();

    // 2. XSTS token for Minecraft
    let (code, v) = read(
        agent
            .post("https://xsts.auth.xboxlive.com/xsts/authorize")
            .set("Accept", "application/json")
            .send_json(json!({
                "Properties": { "SandboxId": "RETAIL", "UserTokens": [xbl_token] },
                "RelyingParty": "rp://api.minecraftservices.com/",
                "TokenType": "JWT"
            })),
    )?;
    if code != 200 {
        let why = match v["XErr"].as_u64() {
            Some(2148916233) => "This Microsoft account doesn't have an Xbox profile yet. Log in once at minecraft.net, then try again.",
            Some(2148916235) => "Xbox Live isn't available in your country.",
            Some(2148916236) | Some(2148916237) => "This account needs adult verification on xbox.com first.",
            Some(2148916238) => "This is a child account. An adult has to add it to a Microsoft family first.",
            _ => "Xbox Live couldn't log you in.",
        };
        return Err(format!("{why} ({code} {v})"));
    }
    let xsts = get_str(&v, "Token")?;
    let xuid = v["DisplayClaims"]["xui"][0]["xid"].as_str().unwrap_or("0").to_string();

    // 3. Minecraft token
    let (code, v) = read(
        agent
            .post("https://api.minecraftservices.com/authentication/login_with_xbox")
            .set("Accept", "application/json")
            .send_json(json!({ "identityToken": format!("XBL3.0 x={uhs};{xsts}") })),
    )?;
    if code != 200 {
        return Err(format!("Minecraft login failed ({code}): {v}"));
    }
    let mc_token = get_str(&v, "access_token")?;

    // 4. Profile (name + UUID). 404 = doesn't own Java Edition.
    let (code, v) = read(
        agent
            .get("https://api.minecraftservices.com/minecraft/profile")
            .set("Authorization", &format!("Bearer {mc_token}"))
            .call(),
    )?;
    if code == 404 {
        return Err("This Microsoft account doesn't own Minecraft: Java Edition.".into());
    }
    if code != 200 {
        return Err(format!("Couldn't load your Minecraft profile ({code}): {v}"));
    }

    Ok(Account {
        name: get_str(&v, "name")?,
        uuid: get_str(&v, "id")?,
        access_token: mc_token,
        xuid,
    })
}

// ===== Remember me =====

fn saved_path() -> PathBuf {
    crate::game::data_dir().join("account.json")
}

pub fn load_saved() -> Option<Saved> {
    let text = fs::read_to_string(saved_path()).ok()?;
    serde_json::from_str(&text).ok()
}

pub fn save(saved: &Saved) {
    let path = saved_path();
    if let Some(dir) = path.parent() {
        let _ = fs::create_dir_all(dir);
    }
    if let Ok(text) = serde_json::to_string_pretty(saved) {
        let _ = fs::write(path, text);
    }
}

pub fn forget() {
    let _ = fs::remove_file(saved_path());
}
