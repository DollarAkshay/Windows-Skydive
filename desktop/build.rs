// Cargo runs this file at build time. Only portable builds need the HCU files here.
fn main() {
    tauri_build::build();
    #[cfg(feature = "portable")]
    embed_runtime();
}

#[cfg(feature = "portable")]
fn embed_runtime() {
    use flate2::{Compression, write::GzEncoder};
    use sha2::{Digest, Sha256};
    use std::{env, fs, io::Write, path::PathBuf};

    println!("cargo:rerun-if-env-changed=HCU_RUNTIME_DIR");
    let bin = env::var_os("HCU_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("../bin"));
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    // Generate runtime.rs for portable.rs. Each entry pairs compressed bytes with
    // the hash of the original file so extraction can be checked on the target PC.
    let mut manifest = String::from("static FILES: &[(&str, &[u8], [u8; 32])] = &[\n");
    let mut bundle = Sha256::new();

    for name in [
        "computer-use.exe",
        "computer-use-windows-provider.exe",
        "computer-use-input-ack.dll",
        "HCU-LICENSE.txt",
    ] {
        let path = if name == "HCU-LICENSE.txt" {
            PathBuf::from(name)
        } else {
            bin.join(name)
        };
        println!("cargo:rerun-if-changed={}", path.display());
        let data =
            fs::read(&path).unwrap_or_else(|e| panic!("Cannot package {}: {e}", path.display()));
        let hash = Sha256::digest(&data);
        bundle.update(hash.as_slice());
        let mut gz = GzEncoder::new(
            fs::File::create(out.join(format!("{name}.gz"))).unwrap(),
            Compression::fast(),
        );
        gz.write_all(&data).unwrap();
        gz.finish().unwrap();
        manifest.push_str(&format!(
            "({name:?},include_bytes!(concat!(env!(\"OUT_DIR\"),\"/{name}.gz\")),{:?}),\n",
            hash.as_slice()
        ));
    }
    manifest.push_str(&format!(
        "];\nconst BUNDLE: &str = \"{}\";\n",
        bundle
            .finalize()
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect::<String>()
    ));
    fs::write(out.join("runtime.rs"), manifest).unwrap();
}
