<div align="center">
  <img src="assets/whazzap.png" width="104" alt="Logo Whazzap">
  <h1>Whazzap</h1>
  <p>Klien WhatsApp pihak ketiga untuk Windows 11, dibangun dengan Rust dan Iced.</p>
  <p>
    <a href="https://github.com/riocandracdr/Whazzap/actions/workflows/windows.yml"><img src="https://github.com/riocandracdr/Whazzap/actions/workflows/windows.yml/badge.svg" alt="Build Windows"></a>
    <img src="https://img.shields.io/badge/Windows-11%20x64-0078D4" alt="Windows 11 x64">
    <img src="https://img.shields.io/badge/Rust-2024-CE422B" alt="Rust 2024">
    <img src="https://img.shields.io/github/v/release/riocandracdr/Whazzap?color=005F36" alt="Versi terbaru">
  </p>
  <p><a href="https://riocandracdr.github.io/Whazzap/">Website</a> · <a href="https://github.com/riocandracdr/Whazzap/releases/latest">Unduh versi terbaru</a> · <a href="#mulai-cepat">Mulai cepat</a> · <a href="#fitur">Fitur</a> · <a href="#privasi">Privasi</a> · <a href="CHANGELOG.md">Changelog</a></p>
</div>

Whazzap menampilkan percakapan WhatsApp di jendela Windows dengan tema terang dan gelap, pencarian isi chat, serta notifikasi yang menyembunyikan isi pesan. Antarmukanya menggunakan Iced dan perender Tiny Skia. Koneksi perangkat memakai [whatsapp-rust 0.9.0](https://github.com/oxidezap/whatsapp-rust).

> **Whazzap masih dalam pengembangan awal.** Beberapa fitur bisa belum stabil. Whazzap tidak berafiliasi dengan WhatsApp atau Meta. Penggunaan klien pihak ketiga dapat melanggar ketentuan layanan dan menyebabkan pembatasan akun.

## Fitur

| Area | Dukungan |
| --- | --- |
| Chat pribadi | Pairing QR, kirim dan terima teks, tanda terima, draf per chat, filter belum dibaca |
| Kontak | Nama dan foto dari WhatsApp jika tersedia, panel info kontak, pencarian |
| Riwayat | Sinkronisasi awal dari ponsel, permintaan 50 pesan sebelumnya per chat, cache lokal |
| Grup | Daftar grup dan percakapan grup. Pengiriman teks dan suara sudah diuji |
| Media | Gambar, rekaman suara, pemutaran audio dan status foto/video melalui FFplay |
| Panggilan | Panggilan langsung suara/video dan tautan panggilan. Memerlukan perangkat audio yang aktif |
| Windows | Tema, toast, pemulihan sesi, sambung ulang otomatis, logout dan penghapusan data lokal |

Pengujian langsung panggilan masih terbatas karena mikrofon tidak terdeteksi pada mesin uji. Penerimaan pesan grup dan pemutaran status media dari akun lain masih perlu diverifikasi. [Catatan pengujian](VERIFICATION.md)

## Mulai cepat

Gunakan Windows 11 x64, Rust stable MSVC 1.95 atau lebih baru, Visual Studio C++ Build Tools dengan Windows SDK, dan CMake di PATH. Untuk fitur media, pasang FFmpeg dengan FFplay, libopus dan libx264.

```powershell
git clone https://github.com/riocandracdr/Whazzap.git
Set-Location Whazzap
cargo run --release --locked
```

1. Pilih **Sambungkan perangkat**.
2. Di WhatsApp pada ponsel, buka **Perangkat tertaut → Tautkan perangkat** dan pindai QR.
3. Tunggu sinkronisasi. Titik hijau menandakan koneksi aktif. Arahkan kursor ke titik untuk melihat detail.

Ponsel menentukan riwayat yang tersedia. Untuk mengambil pesan lebih lama, buka chat dan pilih **Muat 50 pesan sebelumnya**.

### Installer Windows

Jalankan `./release.ps1` di PowerShell 7. Folder `dist/` berisi installer, ZIP, checksum SHA256 dan pemberitahuan lisensi. Bandingkan hash dengan `Get-FileHash` sebelum menjalankan installer. Pilih **Ya** untuk memasang aplikasi di menu Start dan langsung membukanya. Installer belum ditandatangani.

### Rilis otomatis

Push tag stabil dengan format `vMAJOR.MINOR.PATCH` untuk menjalankan build Windows, tes offline dan pemeriksaan instalasi di profil sementara. Versi tag menentukan nama paket serta versi di installer dan halaman Tentang. Setelah semua pemeriksaan lulus, GitHub Actions menerbitkan EXE mandiri, installer EXE, ZIP dan `SHA256SUMS.txt` di GitHub Releases.

Contoh untuk versi berikutnya

```powershell
git tag v0.1.1
git push origin v0.1.1
```

Push ke main, pull request dan pemicu manual hanya menghasilkan artefak Actions. Untuk menguji paket secara lokal, jalankan `./release.ps1 -Version 0.1.1` lalu `./verify-package.ps1 -Version 0.1.1` dalam proses PowerShell terpisah.

### Pintasan

| Tombol | Tindakan |
| --- | --- |
| `Ctrl+1` | Buka chat |
| `Ctrl+Shift+F` | Cari percakapan |
| `Ctrl+F` | Cari pesan dalam chat |
| `Ctrl+Shift+T` | Ganti tema |
| `Ctrl+,` | Pengaturan |

## Privasi

Data berada di `%LOCALAPPDATA%\Whazzap`. Windows DPAPI melindungi cache teks hingga 200 pesan per chat untuk 300 chat. Database sesi SQLite dan gambar lokal mengandalkan izin profil Windows. Riwayat lokal dapat berbeda dari ponsel setelah pesan diubah atau dihapus.

Untuk menghapus sesi, pilih **Pengaturan → Perangkat Tertaut → Keluar dari akun**. Periksa perangkat tertaut di ponsel jika server belum mengonfirmasi pencabutan. Untuk mencopot aplikasi, tutup Whazzap lalu hapus folder Whazzap di `shell:programs` dan `%LOCALAPPDATA%`.

## Pengembangan

```powershell
cargo fmt --check
cargo test --release --locked
```

Tes interaktif dilewati secara default. Beberapa tes menggunakan akun aktif, perangkat audio, kamera atau jaringan. Jalankan hanya tes yang diperlukan dengan akun uji dan persetujuan penerima.

| Lokasi | Peran |
| --- | --- |
| [src/ui.rs](src/ui.rs) | Tampilan Iced dan pengaturan |
| [src/main.rs](src/main.rs) | State aplikasi dan tindakan pengguna |
| [src/connection.rs](src/connection.rs) | Koneksi, sinkronisasi dan media |
| [src/calls.rs](src/calls.rs) | Audio dan video panggilan |
| [src/storage.rs](src/storage.rs) | Cache dan sesi lokal |
| [build.rs](build.rs) | Logo dan ikon Windows |

Lihat [audit library](AUDIT.md) dan [workflow Windows](.github/workflows/windows.yml). Whazzap menggunakan font Google Fonts dan Material Symbols. Salinan lokal `iced_graphics` 0.13.0 memuat perbaikan pengurutan koordinat untuk mencegah crash pada perender.
