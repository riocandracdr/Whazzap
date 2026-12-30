use std::{env, fs, io};
pub fn init() -> io::Result<fs::File> {
    let path =
        std::path::PathBuf::from(env::var_os("LOCALAPPDATA").ok_or(io::ErrorKind::NotFound)?)
            .join("Whazzap");
    fs::create_dir_all(&path)?;
    env::set_current_dir(path)?;
    let lock = fs::File::create("owner.lock")?;
    lock.try_lock()?;
    Ok(lock)
}
pub fn erase() -> bool {
    match fs::remove_dir_all("session") {
        Ok(()) => true,
        Err(e) => e.kind() == io::ErrorKind::NotFound,
    }
}
pub fn save_media(id: &str, ext: &str, bytes: &[u8]) -> Option<String> {
    let clean: String = id
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || matches!(c, '-' | '_') {
                c
            } else {
                '_'
            }
        })
        .collect();
    let ext = match ext {
        "png" | "webp" => ext,
        _ => "jpg",
    };
    if clean.is_empty() {
        return None;
    }
    fs::create_dir_all("session/media").ok()?;
    let name = format!("{clean}.{ext}");
    let sealed = protect(bytes.to_vec(), true)?;
    let tmp = format!("session/media/{name}.tmp");
    let target = format!("session/media/{name}");
    fs::write(&tmp, sealed).ok()?;
    fs::rename(&tmp, &target).ok()?;
    Some(format!("session/media/{name}"))
}
pub fn load_media(path: &str) -> Option<Vec<u8>> {
    let name = path.strip_prefix("session/media/")?;
    if name.is_empty() || name.contains(['/', '\\']) || name.contains("..") {
        return None;
    }
    protect(fs::read(format!("session/media/{name}")).ok()?, false)
}

use crate::domain::Chat;
use windows::Win32::{
    Foundation::{HLOCAL, LocalFree},
    Security::Cryptography::*,
};
fn protect(mut bytes: Vec<u8>, seal: bool) -> Option<Vec<u8>> {
    let input = CRYPT_INTEGER_BLOB {
        cbData: bytes.len().try_into().ok()?,
        pbData: bytes.as_mut_ptr(),
    };
    let mut output = CRYPT_INTEGER_BLOB::default();
    // DPAPI owns the output allocation until LocalFree. Input remains alive throughout.
    unsafe {
        if seal {
            CryptProtectData(
                &input,
                windows::core::PCWSTR::null(),
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
            .ok()?
        } else {
            CryptUnprotectData(
                &input,
                None,
                None,
                None,
                None,
                CRYPTPROTECT_UI_FORBIDDEN,
                &mut output,
            )
            .ok()?
        }
        if output.pbData.is_null() {
            return None;
        }
        let copy = std::slice::from_raw_parts(output.pbData, output.cbData as usize).to_vec();
        let _ = LocalFree(Some(HLOCAL(output.pbData.cast())));
        Some(copy)
    }
}
pub fn load(owner: &str) -> Option<Vec<Chat>> {
    let raw = protect(fs::read("session/history.bin").ok()?, false)?;
    let (account, chats): (String, Vec<Chat>) = serde_json::from_slice(&raw).ok()?;
    (account == owner).then_some(chats)
}
pub fn save(account: &str, chats: &[Chat]) -> Option<()> {
    let data = protect(serde_json::to_vec(&(account, chats)).ok()?, true)?;
    fs::write("session/history.tmp", data).ok()?;
    fs::rename("session/history.tmp", "session/history.bin").ok()
}
#[cfg(test)]
#[test]
fn protected_roundtrip() {
    let data = b"offline sample".to_vec();
    let blob = protect(data.clone(), true).unwrap();
    assert_ne!(blob, data);
    assert_eq!(protect(blob, false).unwrap(), data);
}
