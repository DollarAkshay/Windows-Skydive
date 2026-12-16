use flate2::read::GzDecoder;
use sha2::{Digest, Sha256};
use std::{
    fs, io,
    path::{Path, PathBuf},
};

include!(concat!(env!("OUT_DIR"), "/runtime.rs"));

fn matches_hash(path: &Path, expected: &[u8; 32]) -> io::Result<bool> {
    let mut file = match fs::File::open(path) {
        Ok(file) => file,
        Err(e) if e.kind() == io::ErrorKind::NotFound => return Ok(false),
        Err(e) => return Err(e),
    };
    let mut hash = Sha256::new();
    use std::io::Read;
    let mut block = [0u8; 65536];
    loop {
        let count = file.read(&mut block)?;
        if count == 0 {
            break;
        }
        hash.update(&block[..count]);
    }
    Ok(hash.finalize().as_slice() == expected)
}

pub fn prepare() -> io::Result<PathBuf> {
    let base =
        std::env::var_os("LOCALAPPDATA").ok_or_else(|| io::Error::other("Missing LOCALAPPDATA"))?;
    let dir = PathBuf::from(base)
        .join("Windows-Skydive")
        .join("runtime")
        .join(BUNDLE);
    fs::create_dir_all(&dir)?;
    for &(name, compressed, ref expected) in FILES {
        let path = dir.join(name);
        if matches_hash(&path, expected)? {
            continue;
        }
        // Publish only complete files. An interrupted write never becomes an executable.
        let temp = dir.join(format!("{name}.{}.tmp", std::process::id()));
        let mut file = fs::File::create_new(&temp)?;
        io::copy(&mut GzDecoder::new(compressed), &mut file)?;
        file.sync_all()?;
        drop(file);
        if !matches_hash(&temp, expected)? {
            return Err(io::Error::other(format!(
                "Integrity check failed for {name}"
            )));
        }
        fs::rename(temp, path)?;
    }
    Ok(dir)
}
