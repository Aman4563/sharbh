//! Fails the build when `src/bindings.rs` does not match the WIT contracts in `wit/`.

mod codegen;

use std::error::Error;
use std::path::PathBuf;
use std::{env, fs};

fn main() -> Result<(), Box<dyn Error>> {
    for input in ["wit", "codegen.rs", "src/bindings.rs"] {
        println!("cargo::rerun-if-changed={input}");
    }
    println!("cargo::rerun-if-env-changed=SRX_WIT_BLESS");

    let root = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").ok_or("no CARGO_MANIFEST_DIR")?);
    let mut sources = Vec::new();
    for entry in fs::read_dir(root.join("wit"))? {
        let path = entry?.path();
        if path.extension().is_some_and(|ext| ext == "wit") {
            let bytes = srx_sys::read_regular_file_capped(&path, 4 * 1024 * 1024, "wit source")?;
            let text = String::from_utf8(bytes)?;
            sources.push((path.display().to_string(), text));
        }
    }
    sources.sort();
    let sources: Vec<_> = sources
        .iter()
        .map(|(path, text)| (path.as_str(), text.as_str()))
        .collect();
    let expected = codegen::generate(&sources)?;

    let checked_in = root.join("src/bindings.rs");
    let actual = match fs::symlink_metadata(&checked_in) {
        Ok(_) => {
            let bytes =
                srx_sys::read_regular_file_capped(&checked_in, 16 * 1024 * 1024, "bindings.rs")?;
            String::from_utf8(bytes)?
        }
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => String::new(),
        Err(error) => return Err(error.into()),
    };
    if actual.replace("\r\n", "\n") == expected {
        return Ok(());
    }
    if env::var_os("SRX_WIT_BLESS").is_some() {
        use srx_sys::OsFs;
        let src_dir = srx_sys::ConfinedDir::open(&root.join("src"))?;
        srx_sys::NativeFs.write_atomic_under(&src_dir, "bindings.rs", expected.as_bytes())?;
        return Ok(());
    }
    Err(
        "src/bindings.rs is stale: the WIT contracts in wit/ changed. \
         Run `SRX_WIT_BLESS=1 cargo build -p srx-wit` and commit the result."
            .into(),
    )
}
