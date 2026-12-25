// @spec:binding
use std::{env, fs, path::PathBuf, process::Command};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let sources = [
        "sdd.dfy",
        "merge.dfy",
        "lock.dfy",
        "review.dfy",
        "dependencies.dfy",
    ];
    println!("cargo:rerun-if-env-changed=PATH");
    let out = PathBuf::from(env::var_os("OUT_DIR").ok_or("missing OUT_DIR")?);
    for file in sources {
        println!("cargo:rerun-if-changed={file}");
        fs::copy(file, out.join(file))?;
    }
    let generated = out.join("sdd-rust/src/sdd.rs");
    if generated.try_exists()? {
        fs::remove_file(&generated)?;
    }
    let status = Command::new("dafny")
        .current_dir(&out)
        .args(["translate", "rs", "--enforce-determinism"])
        .args(sources)
        .status()?;
    if !status.success() {
        return Err("Dafny verification or Rust translation failed".into());
    }
    fs::write(out.join("verified.rs"), "#[allow(clippy::all, clippy::pedantic, clippy::nursery)]\n#[path = \"sdd-rust/src/sdd.rs\"] mod verified;\n")?;
    Ok(())
}
