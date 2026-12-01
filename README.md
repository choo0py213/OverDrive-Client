# OverDrive Client

A fast Minecraft: Java Edition launcher written in Rust, with its own in-game menu.

**[Download for Windows](../../releases/latest/download/OverDrive-Client-Windows.zip)** · [All releases](../../releases)

- Microsoft login, any Minecraft version, Fabric
- Automatic FPS boost (Sodium, Lithium, FerriteCore, Entity Culling and more)
- OverDrive in-game menu: press **Right Shift**. 39 HUD parts and features (FPS, CPS, keystrokes, armour, potions, compass, zoom, toggle sprint, fullbright...). Minecraft 1.21.11
- Mods, shaders, texture packs and data packs from Modrinth
- Instances, skins and capes

## How it's built

Every push to `main` runs `.github/workflows/release.yml`, which:

1. builds the in-game mod (`mod/`, Fabric + Java 25 toolchain, targets Java 21)
2. builds the launcher for Windows (`src/`, Rust) with the mod's SHA-256 built in
3. publishes a release with `OverDrive-Client-Windows.zip` and the mod jar
4. deploys the website in `site/` to GitHub Pages

On your own PC: `Run OverDrive.bat` builds and starts the launcher, `Build OverDrive Mod.bat` builds the mod,
and `Publish to GitHub.bat` uploads everything (GitHub then does the steps above).

Made by **Choo0py** and **Pomlo_**. Not affiliated with Mojang or Microsoft.
