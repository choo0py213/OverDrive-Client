// The GNU Windows toolchain is missing imm32 (needed by the window library),
// so the project ships its own copy in the libs folder.
//
// Also:
// - links res/overdrive.rc (compiled to libs/overdrive-res.o): the app icon, a Windows
//   manifest and the "made by" file details you see in Properties
// - remembers the SHA-256 of the built OverDrive in-game mod, so the launcher only
//   accepts that exact file when it downloads the mod
use std::path::Path;

#[path = "src/rsa_sign.rs"]
#[allow(dead_code)]
mod rsa_sign;

fn main() {
    let dir = std::env::var("CARGO_MANIFEST_DIR").unwrap();
    let target = std::env::var("TARGET").unwrap_or_default();
    if target.ends_with("windows-gnu") {
        println!("cargo:rustc-link-search=native={}/libs", dir);
        let res = Path::new(&dir).join("libs/overdrive-res.o");
        if res.exists() {
            println!("cargo:rustc-link-arg-bins={}", res.display());
        }
    }
    if target.ends_with("windows-msvc") {
        // the Microsoft linker takes the compiled .res file directly
        let res = Path::new(&dir).join("res/overdrive.res");
        if res.exists() {
            println!("cargo:rustc-link-arg-bins={}", res.display());
        }
    }
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-changed=libs/overdrive-res.o");
    println!("cargo:rerun-if-changed=res/overdrive.res");

    // Set by the GitHub build (.github/workflows/release.yml); empty for builds on your PC.
    for var in ["OVERDRIVE_MOD_URL", "OVERDRIVE_BUILD_TAG", "OVERDRIVE_UPDATE_REPO"] {
        println!("cargo:rerun-if-env-changed={var}");
        println!("cargo:rustc-env={var}={}", std::env::var(var).unwrap_or_default());
    }

    let props = std::fs::read_to_string(Path::new(&dir).join("mod/gradle.properties")).unwrap_or_default();
    let version = props
        .lines()
        .find_map(|l| l.strip_prefix("mod_version="))
        .unwrap_or("1.0.0")
        .trim()
        .to_string();
    let jar = Path::new(&dir).join(format!("mod/build/libs/overdrive-{version}.jar"));
    println!("cargo:rerun-if-changed={}", jar.display());
    println!("cargo:rerun-if-changed=mod/gradle.properties");
    let hash = match std::fs::read(&jar) {
        Ok(bytes) => rsa_sign::sha256(&bytes).iter().map(|b| format!("{b:02x}")).collect::<String>(),
        Err(_) => String::new(),
    };
    println!("cargo:rustc-env=OVERDRIVE_MOD_SHA256={hash}");
}
