# Setting up the OverDrive Shop

The shop has three parts:

1. **Tebex** takes the real money (cards, PayPal and more), handles tax and refunds, and pays you.
2. **The OverDrive shop server** (a free Cloudflare Worker) remembers everyone's coins, Supporter status and items.
3. **The launcher** shows the Shop page, opens Tebex checkout, and spends coins.

> **Before you start:** Tebex and Cloudflare accounts that handle payments must be owned by an adult (18+).
> If you're under 18, a parent or guardian needs to create the Tebex account and receive the payouts.
>
> **Minecraft's rules:** You can sell cosmetics (badges, name colours, capes) and Supporter perks.
> Don't sell anything that gives a gameplay advantage, don't sell random rewards (loot boxes),
> and coins can't be turned back into real money. Read Mojang's "Minecraft Usage Guidelines" before you open the shop.

---

## 1. Make the Tebex store

1. Sign up at **tebex.io** and create a webstore. Pick **Minecraft: Java Edition** as the game.
2. Create a category (for example **Coins**) and add packages. The package **name** decides what the buyer gets:
   - `500 Coins`, `1,200 Coins`, `2,500 OverDrive Coins` &rarr; that many coins
   - `Supporter` &rarr; the Supporter tag
   
   Packages don't need any game-server commands. Prices are up to you.
3. Find your store's **Public Token** in the Tebex creator panel (it's with your API keys / integrations).
   You'll put it in the launcher in step 4.

## 2. Put the shop server online (free)

1. Sign up at **cloudflare.com** (free plan is enough).
2. Go to **Workers & Pages** &rarr; **Create** &rarr; **Create Worker**. Name it `overdrive-shop` and click **Deploy**.
3. Click **Edit code**, delete what's there, paste everything from `server\worker.js`, and click **Deploy**.
4. Go to **Storage & Databases** &rarr; **KV** &rarr; **Create** a namespace called `overdrive-shop`.
5. Open your Worker &rarr; **Settings** &rarr; **Bindings** &rarr; **Add** &rarr; **KV namespace**.
   Variable name: `SHOP`. Namespace: `overdrive-shop`. Save and deploy.
6. Copy your Worker's link. It looks like `https://overdrive-shop.yourname.workers.dev`.
   Opening it in a browser should show `{"ok":true,"name":"OverDrive Shop"}`.

## 3. Tell Tebex about the server (webhook)

1. In Tebex go to **Developers** &rarr; **Webhooks** &rarr; **Endpoints** and add:
   `https://overdrive-shop.yourname.workers.dev/tebex/webhook`
   Turn on these events: `payment.completed`, `payment.refunded`, `payment.dispute.opened`, `payment.dispute.lost`.
2. Copy the endpoint's **secret**.
3. In Cloudflare open your Worker &rarr; **Settings** &rarr; **Variables and Secrets** &rarr; **Add** &rarr; type **Secret**.
   Name: `TEBEX_SECRET`. Value: the secret you copied. Deploy.
4. Back in Tebex, click **Validate** next to the endpoint. It should turn green.

## 4. Connect the launcher

Open `src\shop.rs` and fill in the two lines at the top:

```rust
pub const SHOP_API: &str = "https://overdrive-shop.yourname.workers.dev";
pub const TEBEX_TOKEN: &str = "your-public-token";
```

Then run **Run OverDrive.bat**. The **Shop** page now shows your packages.
(Or just send both values to Claude and it will put them in for you.)

## 5. Test it

1. In the launcher open **Shop** and buy your cheapest package.
2. Pay in the browser window that opens. Within a few seconds the coins appear in the launcher's top bar.
3. In Tebex, refund that payment. The coins are taken back automatically.

---

## Changing what you can buy with coins

The coin items (badges and name colours) are set in `server\worker.js` (`DEFAULT_ITEMS`).
To change them without editing code, add a Cloudflare variable called `ITEMS` with a list like:

```json
[
  { "id": "badge-star", "name": "Star badge", "kind": "badge", "price": 250, "color": "#ffd166" },
  { "id": "color-pink", "name": "Pink name", "kind": "color", "price": 300, "color": "#f07cd8" }
]
```

`kind` is `badge` or `color`. Don't change the `id` of something people already bought.

## If a package name can't say what it gives

Add a Cloudflare variable called `PACKAGES` that maps Tebex package IDs to what they give:

```json
{ "6123456": { "coins": 500 }, "6123457": { "supporter": true } }
```

## How it stays safe

- Card details only ever go to Tebex.
- The server only accepts payment messages that come from Tebex's addresses **and** carry the right signature.
- The same payment can't be counted twice.
- The launcher proves who you are with your real Minecraft login, so nobody can spend someone else's coins.
- Refunds and chargebacks take the coins and Supporter back.
