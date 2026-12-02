// OverDrive Shop server (Cloudflare Worker)
//
// - Tebex sends a webhook here when someone pays -> we add coins / Supporter to their account.
// - The launcher asks here for your balance and spends coins on items.
// - Logging in uses the player's Minecraft "player certificate" (the same key Minecraft
//   signs chat with). Mojang signed that key for the player's UUID; the launcher signs a
//   one-time code with it. We check both signatures right here, so we never have to call
//   Mojang (Mojang blocks Cloudflare) and the Minecraft login itself is never sent here.
//
// Needs (set in Cloudflare):
//   KV namespace bound as  SHOP
//   Secret                 TEBEX_SECRET   (Tebex > Developers > Webhooks > your endpoint's secret)
// Optional:
//   Variable               PACKAGES       JSON to say what each Tebex package gives, e.g.
//                                         {"6123456": {"coins": 500}, "6123457": {"supporter": true}}
//                                         Without it, package names are read: "500 Coins" gives 500 coins,
//                                         a name with "Supporter" gives Supporter.
//   Variable               ITEMS          JSON list of things to buy with coins (replaces the defaults below)

const DEFAULT_ITEMS = [
  { id: "badge-star", name: "Star badge", kind: "badge", price: 250, color: "#ffd166" },
  { id: "badge-flame", name: "Flame badge", kind: "badge", price: 500, color: "#ff7a45" },
  { id: "badge-bolt", name: "Bolt badge", kind: "badge", price: 750, color: "#7ad7ff" },
  { id: "badge-crown", name: "Crown badge", kind: "badge", price: 1000, color: "#f7c948" },
  { id: "color-pink", name: "Pink name", kind: "color", price: 300, color: "#f07cd8" },
  { id: "color-purple", name: "Purple name", kind: "color", price: 300, color: "#b35cf2" },
  { id: "color-aqua", name: "Aqua name", kind: "color", price: 400, color: "#4fe3d0" },
  { id: "color-gold", name: "Gold name", kind: "color", price: 600, color: "#f7c948" },
];

const TEBEX_IPS = ["18.209.80.3", "54.87.231.232"];

// Mojang's public keys for player certificates (from https://api.minecraftservices.com/publickeys)
const MOJANG_CERT_KEYS = [
  "MIICIjANBgkqhkiG9w0BAQEFAAOCAg8AMIICCgKCAgEAylB4B6m5lz7jwrcFz6Fd/fnfUhcvlxsTSn5kIK/2aGG1C3kMy4VjhwlxF6BFUSnfxhNswPjh3ZitkBxEAFY25uzkJFRwHwVA9mdwjashXILtR6OqdLXXFVyUPIURLOSWqGNBtb08EN5fMnG8iFLgEJIBMxs9BvF3s3/FhuHyPKiVTZmXY0WY4ZyYqvoKR+XjaTRPPvBsDa4WI2u1zxXMeHlodT3lnCzVvyOYBLXL6CJgByuOxccJ8hnXfF9yY4F0aeL080Jz/3+EBNG8RO4ByhtBf4Ny8NQ6stWsjfeUIvH7bU/4zCYcYOq4WrInXHqS8qruDmIl7P5XXGcabuzQstPf/h2CRAUpP/PlHXcMlvewjmGU6MfDK+lifScNYwjPxRo4nKTGFZf/0aqHCh/EAsQyLKrOIYRE0lDG3bzBh8ogIMLAugsAfBb6M3mqCqKaTMAf/VAjh5FFJnjS+7bE+bZEV0qwax1CEoPPJL1fIQjOS8zj086gjpGRCtSy9+bTPTfTR/SJ+VUB5G2IeCItkNHpJX2ygojFZ9n5Fnj7R9ZnOM+L8nyIjPu3aePvtcrXlyLhH/hvOfIOjPxOlqW+O5QwSFP4OEcyLAUgDdUgyW36Z5mB285uKW/ighzZsOTevVUG2QwDItObIV6i8RCxFbN2oDHyPaO5j1tTaBNyVt8CAwEAAQ==",
  "MIICIjANBgkqhkiG9w0BAQEFAAOCAg8AMIICCgKCAgEAt4t9NPuu7cktclnaH7eZj0omkLcJHeLz5MKsyJEntHZ0INtuBjSSul3Pp3pBeJN8k3ADdcdBLUN90bcAi7WsQqTx3Ft363q3W7TbM8j2iTEdp/0uVspoRt/DP1tkaWFs/w2WwUv9jbVoBUzfUc4pSTIxRwdjmqjZQfvjwKNDbOx3IhP2H0WXodbISejPi1wBZqNW4m1rnZAXp/EpUguxA8mobCa4vUCBkyFDyXdl69/wUSJHyCPmgcMJ364OlAhIqtwVPShBZObvrK/f0BYk6ShJD3N7TFDatSYsIIdcTKRknaIm91s+EsMrdB9U4Yw+ZJ/pyCB4S3vk8zfDCnb0DWIxYH3/EMzaxl77djmTmMzi/JDITup5z3jfWtRZmrAhU2/+W5IO5hEpo3/bCS9PXIY5xb41Lmp2ZO8dXKtyD66Chchy0W129n8vPl2GIruOdrxsjZAHnneyAb9jm0uaGaphwnEnuecX/qgHY6ZMtayvLLsPst8PO6R1vufMy8WqjK+j7LnC1krL7CPDg0NEhyQTmw5l+NCNjSlvB1juM9V4PARg0bYCOkGXm7ydRCjSSH8CJXZpwnd5cBB5WKAX3KPzutRgMi/LFwNSMZzFuUyXaYOZPpD259yqph1LmGqegEdDriACVU+dVEONFMm8eIuBofe7ljmsAFKW9BINwK0CAwEAAQ==",
];

export default {
  async fetch(request, env) {
    const url = new URL(request.url);
    try {
      if (request.method === "OPTIONS") return cors(new Response(null, { status: 204 }));
      if (url.pathname === "/tebex/webhook" && request.method === "POST") return await tebexWebhook(request, env);
      if (url.pathname === "/items" && request.method === "GET") return json({ items: items(env) });
      if (url.pathname === "/challenge" && request.method === "GET") return await challenge(env);
      if (url.pathname === "/login" && request.method === "POST") return await login(request, env);
      if (url.pathname === "/me" && request.method === "GET") return await me(request, env);
      if (url.pathname === "/buy" && request.method === "POST") return await buy(request, env);
      if (url.pathname === "/equip" && request.method === "POST") return await equip(request, env);
      if (url.pathname === "/social" && request.method === "GET") return await social(request, env);
      if (url.pathname === "/presence" && request.method === "POST") return await presence(request, env);
      if (url.pathname.startsWith("/friends/") && request.method === "POST") return await friends(request, env, url.pathname.slice(9));
      if (url.pathname.startsWith("/party/") && request.method === "POST") return await party(request, env, url.pathname.slice(7));
      if (url.pathname.startsWith("/player/") && request.method === "GET") return await publicPlayer(url, env);
      if (url.pathname.startsWith("/cf/v1/") && request.method === "GET") return await curseforgeApi(url, env);
      if (url.pathname === "/cf/file" && request.method === "GET") return await curseforgeFile(url, env);
      if (url.pathname === "/thanks") return thanks();
      if (url.pathname === "/") return json({ ok: true, name: "OverDrive Shop" });
      return json({ error: "Not found" }, 404);
    } catch (e) {
      return json({ error: "Server error: " + (e && e.message ? e.message : String(e)) }, 500);
    }
  },
};

// ---------- CurseForge (the key stays here, so players never need one) ----------

const CF_API = "https://api.curseforge.com/v1";
// only the read-only calls the launcher uses
const CF_PATHS = [/^\/mods\/search$/, /^\/mods\/\d+$/, /^\/mods\/\d+\/files$/, /^\/mods\/\d+\/files\/\d+$/];

function cfKey(env) {
  return (env.CF_API_KEY || "").trim();
}

async function curseforgeApi(url, env) {
  const key = cfKey(env);
  if (!key) return json({ error: "CurseForge isn't set up on the OverDrive server yet" }, 503);
  const path = url.pathname.slice("/cf/v1".length);
  if (!CF_PATHS.some((r) => r.test(path))) return json({ error: "Not allowed" }, 403);
  const target = CF_API + path + url.search;
  const cache = caches.default;
  const cacheKey = new Request("https://cf-cache.overdrive" + path + url.search);
  const hit = await cache.match(cacheKey);
  if (hit) return hit;
  const r = await fetch(target, { headers: { "x-api-key": key, Accept: "application/json" } });
  const body = await r.text();
  const res = new Response(body, {
    status: r.status,
    headers: { "Content-Type": "application/json", "Cache-Control": "public, max-age=300" },
  });
  if (r.ok) await cache.put(cacheKey, res.clone());
  return res;
}

async function curseforgeFile(url, env) {
  const u = url.searchParams.get("u") || "";
  let target;
  try {
    target = new URL(u);
  } catch {
    return json({ error: "Bad link" }, 400);
  }
  // only CurseForge's own download servers
  if (target.protocol !== "https:" || !/(^|\.)forgecdn\.net$/.test(target.hostname)) return json({ error: "Not allowed" }, 403);
  const key = cfKey(env);
  const r = await fetch(target.toString(), { headers: key ? { "x-api-key": key } : {} });
  if (!r.ok) return json({ error: "CurseForge download failed (" + r.status + ")" }, 502);
  const headers = { "Content-Type": "application/java-archive" };
  const len = r.headers.get("Content-Length");
  if (len) headers["Content-Length"] = len;
  return new Response(r.body, { status: 200, headers });
}

// ---------- helpers ----------

function json(data, status = 200) {
  return cors(new Response(JSON.stringify(data), { status, headers: { "content-type": "application/json" } }));
}

function cors(res) {
  res.headers.set("access-control-allow-origin", "*");
  res.headers.set("access-control-allow-headers", "authorization, content-type");
  return res;
}

function items(env) {
  if (env.ITEMS) {
    try {
      return JSON.parse(env.ITEMS);
    } catch (_) {}
  }
  return DEFAULT_ITEMS;
}

function cleanUuid(id) {
  return String(id || "").replace(/-/g, "").toLowerCase();
}

async function sha256Hex(text) {
  const digest = await crypto.subtle.digest("SHA-256", new TextEncoder().encode(text));
  return [...new Uint8Array(digest)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

async function hmacHex(secret, text) {
  const key = await crypto.subtle.importKey(
    "raw",
    new TextEncoder().encode(secret),
    { name: "HMAC", hash: "SHA-256" },
    false,
    ["sign"]
  );
  const sig = await crypto.subtle.sign("HMAC", key, new TextEncoder().encode(text));
  return [...new Uint8Array(sig)].map((b) => b.toString(16).padStart(2, "0")).join("");
}

function safeEqual(a, b) {
  if (typeof a !== "string" || typeof b !== "string" || a.length !== b.length) return false;
  let diff = 0;
  for (let i = 0; i < a.length; i++) diff |= a.charCodeAt(i) ^ b.charCodeAt(i);
  return diff === 0;
}

async function getUser(env, uuid) {
  const raw = await env.SHOP.get("user:" + uuid);
  const user = raw ? JSON.parse(raw) : {};
  return {
    name: user.name || "",
    coins: user.coins || 0,
    supporter: !!user.supporter,
    owned: user.owned || [],
    badge: user.badge || null,
    color: user.color || null,
    nameCheckedAt: user.nameCheckedAt || 0,
  };
}

async function putUser(env, uuid, user) {
  await env.SHOP.put("user:" + uuid, JSON.stringify(user));
}

function randomHex(bytes) {
  const a = new Uint8Array(bytes);
  crypto.getRandomValues(a);
  return [...a].map((b) => b.toString(16).padStart(2, "0")).join("");
}

// Step 1: a one-time code for the launcher to "join" with (valid 2 minutes).
async function challenge(env) {
  const id = randomHex(16);
  await env.SHOP.put("chal:" + id, "1", { expirationTtl: 120 });
  return json({ id });
}

function b64ToBytes(b64) {
  const bin = atob(String(b64 || "").replace(/-----[^-]+-----/g, "").replace(/\s+/g, ""));
  const out = new Uint8Array(bin.length);
  for (let i = 0; i < bin.length; i++) out[i] = bin.charCodeAt(i);
  return out;
}

function hexToBytes(hex) {
  const out = new Uint8Array(hex.length / 2);
  for (let i = 0; i < out.length; i++) out[i] = parseInt(hex.substr(i * 2, 2), 16);
  return out;
}

// "2026-11-30T19:12:34.418632Z" -> milliseconds (Minecraft cuts it to milliseconds too)
function expiresMillis(text) {
  return Date.parse(String(text || "").replace(/(\.\d{3})\d+/, "$1"));
}

async function rsaVerify(spkiBytes, hash, signature, data) {
  try {
    const key = await crypto.subtle.importKey("spki", spkiBytes, { name: "RSASSA-PKCS1-v1_5", hash }, false, ["verify"]);
    return await crypto.subtle.verify("RSASSA-PKCS1-v1_5", key, signature, data);
  } catch (_) {
    return false;
  }
}

// Step 2: check the player certificate + the signed code, then hand out a shop pass.
async function login(request, env) {
  const body = await request.json().catch(() => ({}));
  const serverId = String(body.serverId || "");
  if (!serverId || !(await env.SHOP.get("chal:" + serverId))) {
    return json({ error: "Login code expired, try again" }, 400);
  }
  await env.SHOP.delete("chal:" + serverId); // each code works once

  const uuid = cleanUuid(body.uuid);
  if (!/^[0-9a-f]{32}$/.test(uuid)) return json({ error: "Bad player id" }, 400);
  const expires = expiresMillis(body.expiresAt);
  if (!expires || expires < Date.now()) return json({ error: "Your Minecraft key ran out, log in again" }, 401);

  // 1. Mojang signed this player's key: uuid (16 bytes) + expiry (8 bytes) + public key
  const publicKey = b64ToBytes(body.publicKey);
  const signed = new Uint8Array(24 + publicKey.length);
  signed.set(hexToBytes(uuid), 0);
  new DataView(signed.buffer).setBigUint64(16, BigInt(expires));
  signed.set(publicKey, 24);
  const keySignature = b64ToBytes(body.keySignature);
  let mojangSigned = false;
  for (const k of MOJANG_CERT_KEYS) {
    if (await rsaVerify(b64ToBytes(k), "SHA-1", keySignature, signed)) {
      mojangSigned = true;
      break;
    }
  }
  if (!mojangSigned) {
    console.log("certificate not signed by Mojang", uuid);
    return json({ error: "Minecraft couldn't confirm your login" }, 401);
  }

  // 2. the launcher really has that key: it signed our one-time code with it
  const message = new TextEncoder().encode("overdrive-shop-login:" + serverId);
  if (!(await rsaVerify(publicKey, "SHA-256", b64ToBytes(body.signature), message))) {
    console.log("code signature wrong", uuid);
    return json({ error: "Minecraft couldn't confirm your login" }, 401);
  }

  const who = { uuid, name: await verifiedName(env, uuid, String(body.name || "").slice(0, 16)) };
  const session = randomHex(32);
  await env.SHOP.put("sess:" + session, JSON.stringify(who), { expirationTtl: 60 * 60 * 24 * 7 });
  return json({ session, ...who });
}

// The launcher sends its name, but only the UUID is proven, so we check the name with a
// public Minecraft name service (Mojang itself blocks Cloudflare). Friends find each other by
// name, so a wrong name must never get into the name list.
async function verifiedName(env, uuid, claimed) {
  const user = await getUser(env, uuid);
  const fresh = user.nameCheckedAt && Date.now() - user.nameCheckedAt < 24 * 3600 * 1000;
  if (fresh && user.name) return user.name;
  let real = null;
  try {
    const r = await fetch("https://playerdb.co/api/player/minecraft/" + uuid, { headers: { "user-agent": "OverDrive-Client" } });
    if (r.ok) {
      const v = await r.json();
      const p = v && v.data && v.data.player;
      if (p && cleanUuid(p.raw_id || p.id) === uuid && /^[A-Za-z0-9_]{1,16}$/.test(p.username || "")) real = p.username;
    }
  } catch (_) {}
  if (!real) return user.name || claimed; // couldn't check: keep what we had, don't index
  if (user.name && user.name.toLowerCase() !== real.toLowerCase()) {
    const old = await env.SHOP.get("name:" + user.name.toLowerCase());
    if (old === uuid) await env.SHOP.delete("name:" + user.name.toLowerCase());
  }
  user.name = real;
  user.nameCheckedAt = Date.now();
  await putUser(env, uuid, user);
  await env.SHOP.put("name:" + real.toLowerCase(), uuid);
  return real;
}

// Who is asking (from their shop pass). Returns { uuid, name } or null.
async function player(request, env) {
  const auth = request.headers.get("authorization") || "";
  const token = auth.startsWith("Bearer ") ? auth.slice(7).trim() : "";
  if (!token) return null;
  const raw = await env.SHOP.get("sess:" + token);
  return raw ? JSON.parse(raw) : null;
}

// ---------- launcher endpoints ----------

async function me(request, env) {
  const who = await player(request, env);
  if (!who) return json({ error: "Not logged in" }, 401);
  const user = await getUser(env, who.uuid);
  if (user.name !== who.name) {
    user.name = who.name;
    await putUser(env, who.uuid, user);
  }
  return json({ uuid: who.uuid, ...user });
}

async function buy(request, env) {
  const who = await player(request, env);
  if (!who) return json({ error: "Not logged in" }, 401);
  const body = await request.json().catch(() => ({}));
  const item = items(env).find((i) => i.id === body.item);
  if (!item) return json({ error: "That item doesn't exist" }, 400);

  const user = await getUser(env, who.uuid);
  if (user.owned.includes(item.id)) return json({ error: "You already own " + item.name }, 400);
  if (user.coins < item.price) return json({ error: "Not enough coins" }, 400);
  user.coins -= item.price;
  user.owned.push(item.id);
  user.name = who.name;
  await putUser(env, who.uuid, user);
  return json({ uuid: who.uuid, ...user });
}

async function equip(request, env) {
  const who = await player(request, env);
  if (!who) return json({ error: "Not logged in" }, 401);
  const body = await request.json().catch(() => ({}));
  const user = await getUser(env, who.uuid);

  if (body.kind === "badge" || body.kind === "color") {
    // unequip
    if (!body.item) {
      user[body.kind] = null;
    } else {
      const item = items(env).find((i) => i.id === body.item && i.kind === body.kind);
      if (!item || !user.owned.includes(item.id)) return json({ error: "You don't own that" }, 400);
      user[body.kind] = item.id;
    }
    await putUser(env, who.uuid, user);
    return json({ uuid: who.uuid, ...user });
  }
  return json({ error: "Nothing to equip" }, 400);
}

// What other players can see (for showing badges in-game later).
async function publicPlayer(url, env) {
  const uuid = cleanUuid(url.pathname.slice("/player/".length));
  const user = await getUser(env, uuid);
  return json({ uuid, supporter: user.supporter, badge: user.badge, color: user.color });
}

function thanks() {
  const html = `<!doctype html><meta charset="utf-8"><title>Thanks!</title>
<body style="margin:0;height:100vh;display:grid;place-items:center;background:#0f0a18;color:#f2ecfa;font-family:Segoe UI,sans-serif">
<div style="text-align:center"><h1 style="color:#f07cd8">Thank you!</h1>
<p>Your purchase is done. Go back to OverDrive Client &ndash; it updates by itself in a few seconds.</p></div></body>`;
  return new Response(html, { headers: { "content-type": "text/html; charset=utf-8" } });
}

// ---------- friends + Party Up ----------
//
// soc:<uuid>    { friends, incoming, outgoing, party, invites }
// party:<id>    { leader, members }
// pres:<uuid>   { status, detail, at }   (gone after 15 minutes)

const MAX_FRIENDS = 200;
const MAX_PARTY = 8;
const ONLINE_FOR = 10 * 60 * 1000;

async function getSoc(env, uuid) {
  const raw = await env.SHOP.get("soc:" + uuid);
  const s = raw ? JSON.parse(raw) : {};
  return {
    friends: s.friends || [],
    incoming: s.incoming || [],
    outgoing: s.outgoing || [],
    party: s.party || null,
    invites: s.invites || [],
  };
}

async function putSoc(env, uuid, s) {
  await env.SHOP.put("soc:" + uuid, JSON.stringify(s));
}

async function getParty(env, id) {
  if (!id) return null;
  const raw = await env.SHOP.get("party:" + id);
  return raw ? JSON.parse(raw) : null;
}

function without(list, x) {
  return list.filter((v) => v !== x);
}

async function personView(env, uuid) {
  const [user, presRaw] = await Promise.all([getUser(env, uuid), env.SHOP.get("pres:" + uuid)]);
  const pres = presRaw ? JSON.parse(presRaw) : null;
  const online = !!(pres && pres.status !== "offline" && Date.now() - pres.at < ONLINE_FOR);
  return {
    uuid,
    name: user.name || "Player",
    status: online ? pres.status : "offline",
    detail: online ? pres.detail || "" : "",
    supporter: user.supporter,
  };
}

async function socialView(env, uuid) {
  const s = await getSoc(env, uuid);
  const friends = await Promise.all(s.friends.map((u) => personView(env, u)));
  const rank = { playing: 0, online: 1, offline: 2 };
  friends.sort((a, b) => rank[a.status] - rank[b.status] || a.name.localeCompare(b.name));
  const incoming = await Promise.all(s.incoming.map((u) => personView(env, u)));
  const outgoing = await Promise.all(s.outgoing.map((u) => personView(env, u)));
  let partyView = null;
  const p = await getParty(env, s.party);
  if (p && p.members.includes(uuid)) {
    partyView = { id: s.party, leader: p.leader, members: await Promise.all(p.members.map((u) => personView(env, u))) };
  }
  const invites = [];
  for (const inv of s.invites) {
    const ip = await getParty(env, inv.party);
    if (ip && !ip.members.includes(uuid)) invites.push({ party: inv.party, from: await personView(env, inv.from) });
  }
  return { me: await personView(env, uuid), friends, incoming, outgoing, party: partyView, invites };
}

async function social(request, env) {
  const who = await player(request, env);
  if (!who) return json({ error: "Not logged in" }, 401);
  return json(await socialView(env, who.uuid));
}

async function presence(request, env) {
  const who = await player(request, env);
  if (!who) return json({ error: "Not logged in" }, 401);
  const body = await request.json().catch(() => ({}));
  const status = ["online", "playing", "offline"].includes(body.status) ? body.status : "online";
  const detail = String(body.detail || "").slice(0, 60);
  await env.SHOP.put("pres:" + who.uuid, JSON.stringify({ status, detail, at: Date.now() }), { expirationTtl: 900 });
  return json(await socialView(env, who.uuid));
}

async function friends(request, env, action) {
  const who = await player(request, env);
  if (!who) return json({ error: "Not logged in" }, 401);
  const body = await request.json().catch(() => ({}));
  const me = who.uuid;
  const mine = await getSoc(env, me);

  if (action === "add") {
    const name = String(body.name || "").trim().toLowerCase();
    if (!/^[a-z0-9_]{1,16}$/.test(name)) return json({ error: "That's not a Minecraft name" }, 400);
    const them = await env.SHOP.get("name:" + name);
    if (!them) return json({ error: "Nobody called that uses OverDrive yet" }, 404);
    if (them === me) return json({ error: "That's you!" }, 400);
    if (mine.friends.includes(them)) return json({ error: "You're already friends" }, 400);
    if (mine.friends.length >= MAX_FRIENDS) return json({ error: "Your friends list is full" }, 400);
    const theirs = await getSoc(env, them);
    if (mine.incoming.includes(them)) {
      // they already asked: you're friends now
      mine.incoming = without(mine.incoming, them);
      theirs.outgoing = without(theirs.outgoing, me);
      mine.friends.push(them);
      if (!theirs.friends.includes(me)) theirs.friends.push(me);
    } else {
      if (!mine.outgoing.includes(them)) mine.outgoing.push(them);
      if (!theirs.incoming.includes(me)) theirs.incoming.push(me);
    }
    await putSoc(env, me, mine);
    await putSoc(env, them, theirs);
    return json(await socialView(env, me));
  }

  const them = cleanUuid(body.uuid);
  if (!/^[0-9a-f]{32}$/.test(them)) return json({ error: "Bad player id" }, 400);
  const theirs = await getSoc(env, them);

  if (action === "accept") {
    if (!mine.incoming.includes(them)) return json({ error: "No request from them" }, 400);
    mine.incoming = without(mine.incoming, them);
    theirs.outgoing = without(theirs.outgoing, me);
    if (!mine.friends.includes(them)) mine.friends.push(them);
    if (!theirs.friends.includes(me)) theirs.friends.push(me);
  } else if (action === "decline") {
    mine.incoming = without(mine.incoming, them);
    theirs.outgoing = without(theirs.outgoing, me);
  } else if (action === "cancel") {
    mine.outgoing = without(mine.outgoing, them);
    theirs.incoming = without(theirs.incoming, me);
  } else if (action === "remove") {
    mine.friends = without(mine.friends, them);
    theirs.friends = without(theirs.friends, me);
  } else {
    return json({ error: "Unknown action" }, 404);
  }
  await putSoc(env, me, mine);
  await putSoc(env, them, theirs);
  return json(await socialView(env, me));
}

async function leaveParty(env, uuid, soc) {
  const p = await getParty(env, soc.party);
  soc.party = null;
  if (!p) return;
  p.members = without(p.members, uuid);
  if (p.members.length <= 1) {
    // a party of one isn't a party
    for (const m of p.members) {
      const ms = await getSoc(env, m);
      ms.party = null;
      await putSoc(env, m, ms);
    }
    await env.SHOP.delete("party:" + p.id);
    return;
  }
  if (p.leader === uuid) p.leader = p.members[0];
  await env.SHOP.put("party:" + p.id, JSON.stringify(p), { expirationTtl: 60 * 60 * 24 * 3 });
}

async function party(request, env, action) {
  const who = await player(request, env);
  if (!who) return json({ error: "Not logged in" }, 401);
  const body = await request.json().catch(() => ({}));
  const me = who.uuid;
  const mine = await getSoc(env, me);

  if (action === "invite") {
    const them = cleanUuid(body.uuid);
    if (!mine.friends.includes(them)) return json({ error: "You can only invite friends" }, 400);
    let p = await getParty(env, mine.party);
    if (!p || !p.members.includes(me)) {
      p = { id: randomHex(8), leader: me, members: [me] };
      mine.party = p.id;
    }
    if (p.members.includes(them)) return json({ error: "They're already in your party" }, 400);
    if (p.members.length >= MAX_PARTY) return json({ error: "Your party is full (8 max)" }, 400);
    await env.SHOP.put("party:" + p.id, JSON.stringify(p), { expirationTtl: 60 * 60 * 24 * 3 });
    await putSoc(env, me, mine);
    const theirs = await getSoc(env, them);
    theirs.invites = theirs.invites.filter((i) => i.from !== me).slice(-19);
    theirs.invites.push({ party: p.id, from: me });
    await putSoc(env, them, theirs);
  } else if (action === "accept") {
    const id = String(body.party || "");
    const inv = mine.invites.find((i) => i.party === id);
    const p = await getParty(env, id);
    mine.invites = mine.invites.filter((i) => i.party !== id);
    if (!inv || !p) {
      await putSoc(env, me, mine);
      return json({ error: "That party has ended" }, 400);
    }
    if (p.members.length >= MAX_PARTY) return json({ error: "That party is full" }, 400);
    if (mine.party && mine.party !== id) await leaveParty(env, me, mine);
    if (!p.members.includes(me)) p.members.push(me);
    mine.party = id;
    await env.SHOP.put("party:" + id, JSON.stringify(p), { expirationTtl: 60 * 60 * 24 * 3 });
    await putSoc(env, me, mine);
  } else if (action === "decline") {
    mine.invites = mine.invites.filter((i) => i.party !== String(body.party || ""));
    await putSoc(env, me, mine);
  } else if (action === "leave") {
    await leaveParty(env, me, mine);
    await putSoc(env, me, mine);
  } else if (action === "kick") {
    const them = cleanUuid(body.uuid);
    const p = await getParty(env, mine.party);
    if (!p || p.leader !== me) return json({ error: "Only the party leader can do that" }, 400);
    const theirs = await getSoc(env, them);
    if (theirs.party === p.id) {
      await leaveParty(env, them, theirs);
      await putSoc(env, them, theirs);
    }
  } else {
    return json({ error: "Unknown action" }, 404);
  }
  return json(await socialView(env, me));
}

// ---------- Tebex ----------

function grantFor(product, env) {
  let table = {};
  if (env.PACKAGES) {
    try {
      table = JSON.parse(env.PACKAGES);
    } catch (_) {}
  }
  const byId = table[String(product.id)];
  if (byId) return { coins: byId.coins || 0, supporter: !!byId.supporter };

  // read the package name: "500 Coins", "1,000 OverDrive Coins", "Supporter"
  const name = String(product.name || "");
  const m = name.match(/(\d[\d,]*)\s*(?:overdrive\s*)?coins?/i);
  return {
    coins: m ? parseInt(m[1].replace(/,/g, ""), 10) : 0,
    supporter: /supporter/i.test(name),
  };
}

async function tebexWebhook(request, env) {
  const raw = await request.text();

  // only accept webhooks really sent by Tebex
  const ip = request.headers.get("cf-connecting-ip") || "";
  if (!TEBEX_IPS.includes(ip)) return json({ error: "Not from Tebex" }, 403);
  if (!env.TEBEX_SECRET) return json({ error: "TEBEX_SECRET is not set" }, 500);
  const expected = await hmacHex(env.TEBEX_SECRET, await sha256Hex(raw));
  if (!safeEqual(expected, (request.headers.get("x-signature") || "").toLowerCase())) {
    return json({ error: "Bad signature" }, 403);
  }

  const hook = JSON.parse(raw);
  if (hook.type === "validation.webhook") return json({ id: hook.id });

  const subject = hook.subject || {};
  const tx = String(subject.transaction_id || "");
  if (!tx) return json({ ok: true });

  if (hook.type === "payment.completed") {
    if (await env.SHOP.get("tx:" + tx)) return json({ ok: true, duplicate: true });
    const fallbackUuid = cleanUuid((subject.custom && subject.custom.uuid) || (subject.customer && subject.customer.username && subject.customer.username.id));
    const given = [];
    for (const product of subject.products || []) {
      const uuid = cleanUuid((product.username && product.username.id) || fallbackUuid);
      if (!uuid) continue;
      const grant = grantFor(product, env);
      const qty = product.quantity || 1;
      const user = await getUser(env, uuid);
      user.coins += grant.coins * qty;
      if (grant.supporter) user.supporter = true;
      await putUser(env, uuid, user);
      given.push({ uuid, coins: grant.coins * qty, supporter: grant.supporter });
    }
    await env.SHOP.put("tx:" + tx, JSON.stringify({ given, at: hook.date }));
    return json({ ok: true });
  }

  // refunds and chargebacks take back what was given
  if (hook.type === "payment.refunded" || hook.type === "payment.dispute.opened" || hook.type === "payment.dispute.lost") {
    const record = await env.SHOP.get("tx:" + tx);
    if (!record) return json({ ok: true });
    const data = JSON.parse(record);
    if (data.reversed) return json({ ok: true });
    for (const g of data.given || []) {
      const user = await getUser(env, g.uuid);
      user.coins = Math.max(0, user.coins - g.coins);
      if (g.supporter) user.supporter = false;
      await putUser(env, g.uuid, user);
    }
    data.reversed = true;
    await env.SHOP.put("tx:" + tx, JSON.stringify(data));
    return json({ ok: true });
  }

  return json({ ok: true });
}
