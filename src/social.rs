//! Friends and Party Up (through the OverDrive server, same login as the shop).

use crate::auth::Account;
use crate::shop::{with_pass, SHOP_API};
use serde_json::{json, Value};
use ureq::Agent;

#[derive(Clone, Default, Debug)]
pub struct Person {
    pub uuid: String,
    pub name: String,
    /// "online", "playing" or "offline"
    pub status: String,
    pub detail: String,
}

impl Person {
    pub fn online(&self) -> bool {
        self.status != "offline"
    }
}

#[derive(Clone, Default, Debug)]
pub struct Party {
    #[allow(dead_code)]
    pub id: String,
    pub leader: String,
    pub members: Vec<Person>,
}

#[derive(Clone, Default, Debug)]
pub struct Invite {
    pub party: String,
    pub from: Person,
}

#[derive(Clone, Default, Debug)]
pub struct Social {
    pub friends: Vec<Person>,
    pub incoming: Vec<Person>,
    pub outgoing: Vec<Person>,
    pub party: Option<Party>,
    pub invites: Vec<Invite>,
}

fn person(v: &Value) -> Person {
    Person {
        uuid: v["uuid"].as_str().unwrap_or_default().to_string(),
        name: v["name"].as_str().unwrap_or("Player").to_string(),
        status: v["status"].as_str().unwrap_or("offline").to_string(),
        detail: v["detail"].as_str().unwrap_or_default().to_string(),
    }
}

fn people(v: &Value) -> Vec<Person> {
    v.as_array().map(|a| a.iter().map(person).collect()).unwrap_or_default()
}

fn parse(v: &Value) -> Social {
    Social {
        friends: people(&v["friends"]),
        incoming: people(&v["incoming"]),
        outgoing: people(&v["outgoing"]),
        party: v["party"].as_object().map(|_| Party {
            id: v["party"]["id"].as_str().unwrap_or_default().to_string(),
            leader: v["party"]["leader"].as_str().unwrap_or_default().to_string(),
            members: people(&v["party"]["members"]),
        }),
        invites: v["invites"]
            .as_array()
            .map(|a| {
                a.iter()
                    .map(|i| Invite { party: i["party"].as_str().unwrap_or_default().to_string(), from: person(&i["from"]) })
                    .collect()
            })
            .unwrap_or_default(),
    }
}

pub fn load(agent: &Agent, account: &Account) -> Result<Social, String> {
    with_pass(agent, account, |pass| agent.get(&format!("{SHOP_API}/social")).set("Authorization", &format!("Bearer {pass}")).call()).map(|v| parse(&v))
}

/// Tells friends you're online / playing (and gets the latest list back).
pub fn presence(agent: &Agent, account: &Account, status: &str, detail: &str) -> Result<Social, String> {
    post(agent, account, "/presence", json!({ "status": status, "detail": detail }))
}

/// path like "/friends/add" or "/party/invite"
pub fn post(agent: &Agent, account: &Account, path: &str, body: Value) -> Result<Social, String> {
    with_pass(agent, account, |pass| {
        agent
            .post(&format!("{SHOP_API}{path}"))
            .set("Authorization", &format!("Bearer {pass}"))
            .send_json(body.clone())
    })
    .map(|v| parse(&v))
}
