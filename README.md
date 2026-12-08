<p align="center">
  <img src="docs/logo.png" alt="AlurStudio Logo" width="96" />
</p>

<h1 align="center">AlurStudio (Rust + egui)</h1>

<p align="center">
  Aplikasi editor video desktop modern yang dibangun penuh menggunakan <strong>Rust</strong> dan <strong>egui / eframe</strong> secara bertahap dan modular lewat alur Pull Request terstruktur.
</p>

<p align="center">
  <img src="docs/badges/rust.svg" alt="Rust Edition 2024" />
  <img src="docs/badges/egui.svg" alt="UI egui 0.38" />
  <img src="docs/badges/wgpu.svg" alt="Renderer wgpu" />
</p>

---

## Arsitektur Workspace

Proyek dipecah menjadi crate modular agar logika inti mudah diuji terpisah dari lapisan UI native:

- `crates/capcut-core`: Identitas aplikasi (`AlurStudio`), palet warna gelap, metrik tata letak, dan model state interaksi header (zero external dependencies).
- `crates/capcut-app`: Aplikasi desktop native (`eframe` + `egui`, menghasilkan `alurstudio.exe`) dengan jendela frameless kustom, logo & ikon tertanam, drag/resize window, serta kanvas awal yang bersih.

### Struktur Direktori

```text
AlurStudio/
├── Cargo.toml            # Konfigurasi Cargo workspace (Edition 2024)
├── crates/
│   ├── capcut-core/      # Logika inti, token tema, tata letak, dan model state UI
│   └── capcut-app/       # Aplikasi desktop native (capcut-desktop-app / alurstudio)
├── docs/                 # Aset dokumentasi (logo & badge SVG)
├── KONTRIBUTOR.md        # Catatan kolaborasi kontributor
└── LICENSE               # Lisensi MIT
```

## Tahap Saat Ini (Fondasi Jendela Desktop)

- Jendela desktop native frameless (`with_decorations(false)`) dengan sudut membulat, drag titlebar, double-click maximize/restore, dan edge/corner resize.
- Header kiri dengan logo kustom **AlurStudio** dan label judul.
- Header kanan dengan 4 tombol utilitas (`Bagikan`, `Bantuan & Pembaruan`, `Masukan & Notifikasi`, `Pengaturan`), pembatas vertikal, serta kontrol jendela (`Perkecil`, `Perbesar/Pulihkan`, `Tutup`).
- Area ruang kerja tengah masih sengaja dikosongkan dan akan ditambahkan komponen demi komponen pada PR berikutnya.

## Prasyarat & Cara Menjalankan

Pastikan sudah terpasang:
- **Rust** toolchain (`1.95+`, Edition 2024)
- **MinGW `dlltool.exe` & `windres.exe`** (untuk target `x86_64-pc-windows-gnu` di Windows, jika tidak memakai MSVC)
- **FFmpeg** di `PATH` sistem (untuk tahap pemrosesan media berikutnya)

Clone repository terlebih dahulu lalu jalankan perintah berikut di folder proyek:

```powershell
# Clone repository
git clone https://github.com/doaibu0000000/AlurStudio.git
cd AlurStudio

# Jika memakai toolchain x86_64-pc-windows-gnu dan mingw64 belum ada di PATH:
$env:PATH = "<path-ke-mingw64>\bin;$env:PATH"

# Verifikasi kompilasi workspace
cargo check --workspace

# Jalankan unit test
cargo test --workspace

# Jalankan aplikasi desktop AlurStudio
cargo run

# Build binary release (target\release\alurstudio.exe)
cargo build --release -p capcut-desktop-app
```

## Kontribusi

Kontribusi sangat terbuka! Alur singkat untuk berkontribusi:

1. **Fork** repository ini ke akun GitHub Anda.
2. Buat branch baru dari `main` (misalnya `docs/improve-readme` atau `feat/nama-fitur`).
3. Pastikan `cargo test --workspace` berjalan tanpa error sebelum commit.
4. Push branch Anda lalu buka **Pull Request** ke branch `main`.

Lihat [KONTRIBUTOR.md](KONTRIBUTOR.md) untuk daftar kontribusi bersama.

## Lisensi

Proyek ini dirilis di bawah lisensi **MIT** — lihat berkas [LICENSE](LICENSE) untuk detail lengkapnya.

*(Implementasi Electron/TypeScript tahap awal tetap tersimpan di riwayat Git pada branch `archive/electron` / `feat/ffmpeg-overlay-export`.)*
