#![windows_subsystem = "windows"]
use std::{env, fs, io, path::PathBuf, process::Command};

const VERSION: &str = env!("WHAZZAP_VERSION");

#[link(name = "user32")]
unsafe extern "system" {
    fn MessageBoxW(owner: isize, text: *const u16, caption: *const u16, flags: u32) -> i32;
}

fn dialog(message: &str, flags: u32) -> i32 {
    let title: Vec<u16> = format!("Whazzap {VERSION}\0").encode_utf16().collect();
    let text: Vec<u16> = message.encode_utf16().chain(Some(0)).collect();
    // Both UTF-16 buffers remain valid for the entire synchronous call.
    unsafe { MessageBoxW(0, text.as_ptr(), title.as_ptr(), flags) }
}

fn install(silent: bool) -> io::Result<()> {
    let dir = PathBuf::from(env::var_os("APPDATA").ok_or(io::ErrorKind::NotFound)?)
        .join(r"Microsoft\Windows\Start Menu\Programs\Whazzap");
    let exe = dir.join("Whazzap.exe");
    if !silent
        && dialog(
            "Pasang Whazzap di menu Start dan buka setelah instalasi?\n\nTutup Whazzap terlebih dahulu jika sedang berjalan.",
            0x24,
        ) != 6
    {
        return Ok(());
    }
    fs::create_dir_all(&dir)?;
    let tmp = dir.join(format!("Whazzap-{}.tmp", std::process::id()));
    fs::write(&tmp, include_bytes!("target/release/whazzap.exe"))?;
    if let Err(error) = fs::rename(&tmp, &exe) {
        let _ = fs::remove_file(tmp);
        return Err(error);
    }
    if !silent {
        let mut app = Command::new(&exe).spawn()?;
        std::thread::sleep(std::time::Duration::from_millis(900));
        if let Some(status) = app.try_wait()? {
            return Err(io::Error::other(format!(
                "Whazzap sudah terbuka atau berhenti saat dimulai ({status})."
            )));
        }
    }
    Ok(())
}

fn main() {
    let silent = env::args().any(|arg| arg == "--silent");
    if let Err(error) = install(silent) {
        if !silent {
            dialog(
                &format!(
                    "Whazzap tidak dapat dipasang atau dibuka. Tutup aplikasi yang masih berjalan dan coba lagi.\n\n{error}"
                ),
                0x10,
            );
        }
        std::process::exit(1);
    }
}
