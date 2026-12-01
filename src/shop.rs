//! OverDrive Shop: buy coins and Supporter with real money (through Tebex),
//! then spend coins on badges and name colours.
//!
//! Fill in the two values below once you've done SHOP-SETUP.md, then rebuild.

use crate::auth::Account;
use serde_json::{json, Value};
use std::sync::Mutex;
use ureq::Agent;

/// Your Cloudflare Worker link, e.g. "https://overdrive-shop.yourname.workers.dev"
pub const SHOP_API: &str = "https://overdrive-shop.ben-hasko02.workers.dev";
/// Your Tebex store's public token (Tebex > Integrations > API Keys > Public token)
pub const TEBEX_TOKEN: &str = "";

const TEBEX: &str = "https://headless.tebex.io/api";

/// The shop server is connected (coins, items).
pub fn configured() -> bool {
    !SHOP_API.is_empty()
}

/// Tebex is connected too (buying coins / Supporter with real money).
pub fn tebex_ready() -> bool {
    !TEBEX_TOKEN.is_empty()
}

/// Something you buy with real money (a Tebex package).
#[derive(Clone)]
pub struct Package {
    pub id: u64,
    pub name: String,
    pub price: String,
    pub image: Option<String>,
}

/// Something you buy with coins.
#[derive(Clone)]
pub struct Item {
    pub id: String,
    pub name: String,
    pub kind: String, // "badge" or "color"
    pub price: u64,
    pub color: Color3,
}

#[derive(Clone, Copy, Default)]
pub struct Color3 {
    pub r: f32,
    pub g: f32,
    pub b: f32,
}

/// Your shop account.
#[derive(Clone, Default)]
pub struct Me {
    pub coins: u64,
    pub supporter: bool,
    pub owned: Vec<String>,
    pub badge: Option<String>,
    pub color: Option<String>,
}

fn read(result: Result<ureq::Response, ureq::Error>) -> Result<Value, String> {
    match result {
        Ok(r) => r.into_json::<Value>().map_err(|e| format!("Bad reply: {e}")),
        Err(ureq::Error::Status(code, r)) => {
            let v = r.into_json::<Value>().unwrap_or(Value::Null);
            let msg = v["error"]
                .as_str()
                .or(v["detail"].as_str())
                .or(v["message"].as_str())
                .unwrap_or("Something went wrong")
                .to_string();
            Err(format!("{msg} ({code})"))
        }
        Err(e) => Err(format!("No connection: {e}")),
    }
}

fn parse_hex(hex: &str) -> Color3 {
    let h = hex.trim_start_matches('#');
    let p = |i: usize| u8::from_str_radix(h.get(i..i + 2).unwrap_or("ff"), 16).unwrap_or(255) as f32 / 255.0;
    Color3 { r: p(0), g: p(2), b: p(4) }
}

fn parse_me(v: &Value) -> Me {
    Me {
        coins: v["coins"].as_u64().unwrap_or(0),
        supporter: v["supporter"].as_bool().unwrap_or(false),
        owned: v["owned"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| x.as_str().map(|s| s.to_string())).collect())
            .unwrap_or_default(),
        badge: v["badge"].as_str().map(|s| s.to_string()),
        color: v["color"].as_str().map(|s| s.to_string()),
    }
}

/// Coin packs and Supporter from your Tebex store.
pub fn packages(agent: &Agent) -> Result<Vec<Package>, String> {
    if !tebex_ready() {
        return Ok(Vec::new());
    }
    let v = read(agent.get(&format!("{TEBEX}/accounts/{TEBEX_TOKEN}/packages")).call())?;
    let list = v["data"].as_array().cloned().unwrap_or_default();
    Ok(list
        .iter()
        .filter_map(|p| {
            let price = p["total_price"].as_f64().or(p["base_price"].as_f64()).unwrap_or(0.0);
            let currency = p["currency"].as_str().unwrap_or("USD");
            let symbol = match currency {
                "USD" | "CAD" | "AUD" => "$",
                "EUR" => "€",
                "GBP" => "£",
                _ => "",
            };
            let price = if symbol.is_empty() { format!("{price:.2} {currency}") } else { format!("{symbol}{price:.2}") };
            Some(Package {
                id: p["id"].as_u64()?,
                name: p["name"].as_str().unwrap_or("?").to_string(),
                price,
                image: p["image"].as_str().filter(|s| !s.is_empty()).map(|s| s.to_string()),
            })
        })
        .collect())
}

/// Things to buy with coins (from the shop server).
pub fn items(agent: &Agent) -> Result<Vec<Item>, String> {
    let v = read(agent.get(&format!("{SHOP_API}/items")).call())?;
    Ok(v["items"]
        .as_array()
        .map(|list| {
            list.iter()
                .filter_map(|i| {
                    Some(Item {
                        id: i["id"].as_str()?.to_string(),
                        name: i["name"].as_str().unwrap_or("?").to_string(),
                        kind: i["kind"].as_str().unwrap_or("badge").to_string(),
                        price: i["price"].as_u64().unwrap_or(0),
                        color: parse_hex(i["color"].as_str().unwrap_or("#f07cd8")),
                    })
                })
                .collect()
        })
        .unwrap_or_default())
}

// ===== shop login =====
// Every Minecraft account has a "player certificate": a key that Mojang signed for your UUID
// (it's what Minecraft signs chat with). We sign a one-time code from the shop with that key,
// and the shop server checks both signatures itself. The Minecraft login itself never goes
// to the shop server.

static SESSION: Mutex<Option<(String, String)>> = Mutex::new(None); // (player uuid, shop pass)

fn shop_login(agent: &Agent, account: &Account) -> Result<String, String> {
    let challenge = read(agent.get(&format!("{SHOP_API}/challenge")).call())?;
    let server_id = challenge["id"].as_str().ok_or("The shop didn't send a login code")?.to_string();

    // our player certificate from Mojang
    let cert = match agent
        .post("https://api.minecraftservices.com/player/certificates")
        .set("Authorization", &format!("Bearer {}", account.access_token))
        .send_string("")
    {
        Ok(r) => r.into_json::<Value>().map_err(|e| format!("Bad answer from Mojang: {e}"))?,
        Err(ureq::Error::Status(401, _)) => return Err("Your Minecraft login ran out. Log out and in again.".into()),
        Err(ureq::Error::Status(code, _)) => return Err(format!("Mojang didn't give your player key ({code}). Try again in a minute.")),
        Err(e) => return Err(format!("No connection: {e}")),
    };
    let private_key = cert["keyPair"]["privateKey"].as_str().ok_or("Mojang didn't send your player key")?;
    let public_key = cert["keyPair"]["publicKey"].as_str().ok_or("Mojang didn't send your player key")?;
    let key_signature = cert["publicKeySignatureV2"].as_str().ok_or("Mojang didn't send your key signature")?;
    let expires_at = cert["expiresAt"].as_str().ok_or("Mojang didn't send your key date")?;

    let message = format!("overdrive-shop-login:{server_id}");
    let signature = crate::rsa_sign::sign_sha256(private_key, message.as_bytes())?;

    let v = read(agent.post(&format!("{SHOP_API}/login")).send_json(json!({
        "name": account.name,
        "uuid": account.uuid,
        "publicKey": public_key,
        "keySignature": key_signature,
        "expiresAt": expires_at,
        "signature": crate::rsa_sign::b64_encode(&signature),
        "serverId": server_id,
    })))?;
    let pass = v["session"].as_str().ok_or("The shop didn't send a pass")?.to_string();
    if let Ok(mut s) = SESSION.lock() {
        *s = Some((account.uuid.clone(), pass.clone()));
    }
    Ok(pass)
}

fn pass_for(agent: &Agent, account: &Account, fresh: bool) -> Result<String, String> {
    if !fresh {
        if let Ok(s) = SESSION.lock() {
            if let Some((uuid, pass)) = s.as_ref() {
                if *uuid == account.uuid {
                    return Ok(pass.clone());
                }
            }
        }
    }
    shop_login(agent, account)
}

/// Runs a shop request with our pass; if the pass ran out, logs in again once.
pub(crate) fn with_pass(agent: &Agent, account: &Account, call: impl Fn(&str) -> Result<ureq::Response, ureq::Error>) -> Result<Value, String> {
    let pass = pass_for(agent, account, false)?;
    match call(pass.as_str()) {
        Err(ureq::Error::Status(401, _)) => {
            let pass = pass_for(agent, account, true)?;
            read(call(pass.as_str()))
        }
        other => read(other),
    }
}

pub fn me(agent: &Agent, account: &Account) -> Result<Me, String> {
    let v = with_pass(agent, account, |pass| {
        agent.get(&format!("{SHOP_API}/me")).set("Authorization", &format!("Bearer {pass}")).call()
    })?;
    Ok(parse_me(&v))
}

pub fn buy_item(agent: &Agent, account: &Account, item: &str) -> Result<Me, String> {
    let v = with_pass(agent, account, |pass| {
        agent
            .post(&format!("{SHOP_API}/buy"))
            .set("Authorization", &format!("Bearer {pass}"))
            .send_json(json!({ "item": item }))
    })?;
    Ok(parse_me(&v))
}

/// Shows (or hides, with None) a badge / name colour you own.
pub fn equip(agent: &Agent, account: &Account, kind: &str, item: Option<&str>) -> Result<Me, String> {
    let v = with_pass(agent, account, |pass| {
        agent
            .post(&format!("{SHOP_API}/equip"))
            .set("Authorization", &format!("Bearer {pass}"))
            .send_json(json!({ "kind": kind, "item": item }))
    })?;
    Ok(parse_me(&v))
}

/// Makes a Tebex basket with this package and returns the checkout link (opens in the browser).
pub fn checkout(agent: &Agent, username: &str, uuid: &str, package_id: u64) -> Result<String, String> {
    let basket = read(
        agent.post(&format!("{TEBEX}/accounts/{TEBEX_TOKEN}/baskets")).send_json(json!({
            "username": username,
            "complete_url": format!("{SHOP_API}/thanks"),
            "cancel_url": format!("{SHOP_API}/thanks"),
            "complete_auto_redirect": true,
            "custom": { "uuid": uuid },
        })),
    )?;
    let ident = basket["data"]["ident"].as_str().ok_or("Tebex didn't make a basket")?.to_string();
    let body = json!({ "package_id": package_id.to_string(), "quantity": 1 });

    // add the package (Tebex has used both of these addresses)
    let added = read(
        agent
            .post(&format!("{TEBEX}/accounts/{TEBEX_TOKEN}/baskets/{ident}/packages"))
            .send_json(body.clone()),
    )
    .or_else(|_| read(agent.post(&format!("{TEBEX}/baskets/{ident}/packages")).send_json(body)))?;

    added["data"]["links"]["checkout"]
        .as_str()
        .or(basket["data"]["links"]["checkout"].as_str())
        .map(|s| s.to_string())
        .ok_or_else(|| "Tebex didn't give a checkout link".to_string())
}
