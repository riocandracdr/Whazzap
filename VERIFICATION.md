# Verifikasi 0.1.0 · Windows 11 Pro 10.0.26300 x64

## Build terbaru

Logo baru terbaca dari EXE dan jendela merespons setelah perbaikan pengurutan koordinat Iced. Pengujian sebelumnya mencatat tujuh tes offline lulus. Pengiriman teks dan pesan suara ke grup berhasil. Tes penerimaan grup berakhir tanpa balasan dalam 100 detik. Kamera menghasilkan 40 frame H.264 dan audio sintetis diputar melalui FFplay. Mikrofon tidak tersedia saat pengujian sehingga panggilan langsung belum terverifikasi. Status foto dan video masih memerlukan uji dengan media asli.

## Build awal
Rust 1.101.0 MSVC, Iced 0.13, whatsapp-rust 0.9.0. Build release dengan Cargo.lock. Pengujian dilakukan lokal, bukan melalui CI.

## Uji langsung
- QR dipindai pemilik. Setelah restart, sesi dan cache DPAPI dimuat. Proses kedua keluar tanpa membuka sesi.
- Pesan lintas akun masuk. Balasan tunggal melalui integrasi Rust mendapat receipt. Pengiriman ke diri sendiri dan pemuatan riwayat per chat lulus. Ponsel menolak permintaan penuh 30 hari untuk akun nonbisnis.
- live_outage memutus socket TCP nyata setelah Connected, lalu menolak dial aplikasi sampai detik ke-15 sejak awal tes. Disconnected teramati, ada percobaan ulang selama gangguan dan Connected kembali pada detik ke-21. Tidak menekan tombol reconnect, mematikan adaptor maupun mengubah firewall.
- live_inbox lulus dalam 59,35 detik termasuk waktu menunggu pengirim. Pesan dari akun lain menaikkan unread dan jumlah toast grup inbox milik Whazzap.Desktop. Pengguna mengonfirmasi banner. Ini menyelesaikan hasil awal yang belum konsisten. Notifikasi uji dan event sintetis juga diuji terpisah.
- Pengujian sekali pakai menjalankan kedua langkah konfirmasi Keluar melalui state aplikasi dengan persetujuan pemilik. Library mengembalikan DeregistrationOutcome::Confirmed. Data chat di memori dikosongkan dan direktori sesi beserta cache lokal tidak ada lagi. Alur selesai dalam 1,61 detik. Kode tes destruktif tidak disertakan.
- cargo test --release --locked meluluskan lima tes offline. Lima tes interaktif dilewati secara default. live_outage dan live_inbox dijalankan terpisah dengan --ignored dan satu filter per proses saat aplikasi ditutup.

## Batas
Pencabutan dimulai dari desktop. Pencabutan dari ponsel diuji lewat event lokal sintetis saja. Kondisi tanpa akses internet berkepanjangan, perpindahan Wi-Fi dan instalasi pada mesin Windows bersih belum diuji. Installer tidak ditandatangani dan paket belum dipublikasikan.
Pembaruan UI · Tujuh tes offline lulus termasuk penggabungan riwayat dan isolasi draf. Filter belum dibaca diuji di jendela demo. Pairing baru tidak diulang setelah pembaruan UI.
Pembaruan tampilan Stitch diuji dengan data demo terpisah pada Windows, tema terang dan gelap, panel info kontak dan pengaturan. Tujuh tes offline lulus. Tidak ada pengiriman pesan uji baru.
