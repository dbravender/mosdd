// @spec:binding
use std::{env, fs, path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("cargo:rerun-if-changed=sdd.dfy");
    println!("cargo:rerun-if-env-changed=PATH");
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing OUT_DIR")?);
    fs::copy("sdd.dfy", out.join("sdd.dfy"))?;
    let generated = out.join("sdd-rust/src/sdd.rs");
    if generated.try_exists()? {
        fs::remove_file(&generated)?;
    }
    let status = Command::new("dafny")
        .current_dir(&out)
        .args(["translate", "rs", "--enforce-determinism", "sdd.dfy"])
        .status()?;
    if !status.success() {
        return Err("Dafny verification or Rust translation failed".into());
    }
    fs::write(out.join("verified.rs"), "#[allow(clippy::all, clippy::pedantic, clippy::nursery)]\n#[path = \"sdd-rust/src/sdd.rs\"] mod verified;\n")?;
    Ok(())
}
