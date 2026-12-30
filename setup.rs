use std::{env, fs, io, path::PathBuf};
fn main() -> io::Result<()> {
    let dir = PathBuf::from(env::var_os("APPDATA").ok_or(io::ErrorKind::NotFound)?)
        .join(r"Microsoft\Windows\Start Menu\Programs\Whazzap");
    println!(
        "Whazzap {} | Klien tidak resmi\nPasang di {}? [y/N]",
        env!("WHAZZAP_VERSION"),
        dir.display()
    );
    let mut answer = String::new();
    io::stdin().read_line(&mut answer)?;
    if !answer.trim().eq_ignore_ascii_case("y") {
        return Ok(());
    }
    fs::create_dir_all(&dir)?;
    let tmp = dir.join("Whazzap.tmp");
    fs::write(&tmp, include_bytes!("target/release/whazzap.exe"))?;
    fs::rename(tmp, dir.join("Whazzap.exe"))?;
    println!("Buka Whazzap lewat Start.");
    Ok(())
}
