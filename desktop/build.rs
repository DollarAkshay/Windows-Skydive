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
    let bin = env::var_os("HCU_RUNTIME_DIR").map(PathBuf::from);
    let archive = PathBuf::from("../bin/hcu.zip");
    let tar = PathBuf::from(env::var_os("SystemRoot").unwrap()).join("System32/tar.exe");
    let entries: Vec<String> = if let Some(dir) = &bin {
        println!("cargo:rerun-if-changed={}", dir.display());
        fs::read_dir(dir)
            .unwrap()
            .map(|entry| entry.unwrap().file_name().into_string().unwrap())
            .collect()
    } else {
        println!("cargo:rerun-if-changed={}", archive.display());
        assert!(
            archive.is_file(),
            "Copy hcu.zip to bin or set HCU_RUNTIME_DIR"
        );
        let listing = std::process::Command::new(&tar)
            .arg("-tf")
            .arg(&archive)
            .output()
            .expect("Cannot run Windows tar.exe");
        assert!(listing.status.success(), "Cannot list hcu.zip");
        String::from_utf8(listing.stdout)
            .unwrap()
            .lines()
            .map(str::to_owned)
            .collect()
    };
    let mut text_files = entries.iter().filter(|name| name.ends_with(".txt"));
    let text_file = text_files.next().expect("Missing HCU text file");
    assert!(
        text_files.next().is_none()
            && text_file.starts_with(|c: char| c.is_ascii_alphanumeric())
            && text_file
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-".contains(&b)),
        "Expected one plain text filename at the HCU root"
    );
    let out = PathBuf::from(env::var_os("OUT_DIR").unwrap());

    // Generate runtime.rs for portable.rs. Each entry pairs compressed bytes with
    // the hash of the original file so extraction can be checked on the target PC.
    let mut manifest = String::from("static FILES: &[(&str, &[u8], [u8; 32])] = &[\n");
    let mut bundle = Sha256::new();

    for name in [
        "computer-use.exe",
        "computer-use-windows-provider.exe",
        "computer-use-input-ack.dll",
        text_file.as_str(),
    ] {
        let data = if let Some(bin) = &bin {
            let path = bin.join(name);
            println!("cargo:rerun-if-changed={}", path.display());
            fs::read(&path).unwrap_or_else(|e| panic!("Cannot package {}: {e}", path.display()))
        } else {
            // Windows tar streams only this member to stdout. No archive paths are written to disk.
            let output = std::process::Command::new(&tar)
                .arg("-xOf")
                .arg(&archive)
                .arg(name)
                .output()
                .expect("Cannot run Windows tar.exe");
            assert!(
                output.status.success() && !output.stdout.is_empty(),
                "Cannot unpack {name}: {}",
                String::from_utf8_lossy(&output.stderr)
            );
            output.stdout
        };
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
