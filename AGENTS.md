# AGENTS.md — Panduan Arsitektur & Kontribusi AlurStudio

Status: active

Dokumen ini menjadi acuan wajib bagi pengembang manusia maupun agent AI yang bekerja di repositori **AlurStudio** (editor video desktop native berbasis Rust).

---

## 1. Status & Visi Skala Proyek

- **Status saat ini**: **Tingkat 4 (Modular Multi-Crate Application)** dengan 5 crate aktif: `crates/capcut-core`, `crates/timeline`, `crates/media`, `crates/audio`, dan `crates/capcut-app`.
- **Target jangka panjang**: **Tingkat 5 (Large-Scale, Plugin Architecture)** dengan pemisahan crate engine domain yang tegas, dependensi satu arah, dan batas trait yang stabil untuk plugin pihak ketiga.
- **Prinsip utama**: *growth-ready tanpa over-engineering* — siapkan batas tanggung jawab sejak dini melalui dokumentasi, tetapi aktifkan crate kode hanya ketika implementasi nyata dimulai.

---

## 2. Definisi Tingkat Arsitektur Repositori (Tingkat 1–6)

| Tingkat | Nama | Ciri Utama |
|---|---|---|
| **Tingkat 1** | Single Crate / Prototype | Satu binary atau library kecil (`src/main.rs` + beberapa modul). Cocok untuk eksperimen awal. |
| **Tingkat 2** | Structured Single Crate | Satu crate terstruktur dengan pemisahan modul internal (`ui/`, `core/`, `io/`) dan unit test dasar. |
| **Tingkat 3** | Small Cargo Workspace | Workspace dengan 2–4 crate aktif yang memisahkan domain/inti (`capcut-core`) dari shell aplikasi (`capcut-app`). |
| **Tingkat 4** | **Modular Multi-Crate Application** *(saat ini)* | Domain besar (`timeline`, `media`, `audio`, dan berikutnya `render`, `effects`, `text`, `project`, `export`, `cli`) dipisah menjadi crate independen dengan batas trait tegas dan build inkremental cepat. |
| **Tingkat 5** | **Large-Scale, Plugin Architecture** *(target)* | Kontrak `plugin-api` stabil (trait + manifest + ABI/sandbox), dukungan ekstensi efek/codec/workflow pihak ketiga, uji integrasi & golden render otomatis. |
| **Tingkat 6** | Multi-Product Ecosystem / Platform | Monorepo lintas produk (desktop, cloud worker, SDK publik, marketplace) dengan rilis dan versioning independen per paket. |

---

## 3. Aturan Keras Arsitektur

1. **Workspace `Cargo.toml` hanya memuat crate aktif**
   - **JANGAN** memasukkan crate berstatus `planned` ke `members` pada `Cargo.toml` workspace.
   - Saat ini 5 crate aktif terdaftar di `members`: `crates/capcut-core`, `crates/timeline`, `crates/media`, `crates/audio`, dan `crates/capcut-app`.
2. **Dilarang membuat kerangka kode kosong**
   - **JANGAN** membuat `Cargo.toml`, `lib.rs`, `main.rs`, atau kode stub kosong di dalam crate berstatus `planned`.
   - **JANGAN** membuat subfolder di dalam `src/` sebelum ada file kode pertama yang mengisinya.
3. **Nama crate saat ini bersifat tetap**
   - **JANGAN** mengganti nama `capcut-core` atau `capcut-app` secara insidental. Rename ke prefix `alur-` harus dilakukan sebagai tugas migrasi terpisah yang terencana.
4. **Disiplin dependensi eksternal**
   - **JANGAN** menambah dependensi baru ke `Cargo.toml` tanpa alasan teknis yang jelas dan persetujuan ruang lingkup tugas.
5. **Dependensi satu arah (`app / cli -> fitur -> core`)**
   - Arah dependensi wajib satu arah dari lapisan terluar ke inti: `capcut-app` / `cli` → crate fitur (`timeline`, `media`, `render`, `effects`, `audio`, `text`, `export`, `project`, `plugin-api`) → `capcut-core`.
   - `capcut-core` **TIDAK BOLEH** bergantung pada crate UI (`egui`, `eframe`), API grafis/OS spesifik, atau crate fitur mana pun.
   - Dilarang keras menciptakan siklus dependensi antar crate.
6. **Trait di perbatasan komponen**
   - Komunikasi antar crate wajib melalui trait dan tipe domain/DTO yang jelas (mis. `Renderer`, `Codec`, `VideoDecoder`, `AudioEngine`, `VisualEffect`, `ProjectStore`, `Plugin`), bukan mengekspos tipe konkret pustaka eksternal (seperti struct internal FFmpeg, wgpu, atau egui).
7. **Status wajib pada setiap `README.md`**
   - Setiap `README.md` folder atau crate wajib mencantumkan satu baris status resmi: `Status: active`, `Status: planned`, atau `Status: experimental`.
8. **Tanyakan dulu saat ambigu**
   - Jika terdapat keputusan arsitektur, kontrak API, atau ruang lingkup yang ambigu, **tanyakan dulu** sebelum mengubah kode — jangan menebak.

---

## 4. Pemicu Memecah atau Mengaktifkan Crate

Gunakan daftar pemicu berikut sebelum mengaktifkan folder crate `planned` menjadi crate Cargo aktif (atau memecah modul internal menjadi crate baru):

1. **Ukuran & kompleksitas**: satu file melampaui ~600–800 baris atau satu sub-sistem melampaui ~3.000–4.000 baris dengan beberapa tanggung jawab berbeda.
2. **Kebutuhan pakai ulang lintas binary**: logika perlu dipakai bersama oleh GUI (`capcut-app`) dan `cli` headless atau runner uji tanpa membawa dependensi GUI.
3. **Isolasi dependensi berat atau native**: fitur membutuhkan dependensi berat/spesifik OS (mis. FFmpeg, `wgpu`, audio device backend, font shaper) yang akan memperlambat kompilasi crate lain jika digabung.
4. **Batas domain & kontrak trait sudah matang**: interface trait perbatasan sudah jelas dan bisa diuji secara independen (`cargo test -p <crate>`) tanpa membuka jendela aplikasi.
5. **Kebutuhan stabilitas API / plugin**: kontrak harus distabilkan untuk pihak ketiga (`plugin-api`) sehingga perubahan internal aplikasi tidak mematahkan kompatibilitas.
6. **Waktu kompilasi inkremental menurun**: perubahan kecil pada satu fitur memicu kompilasi ulang modul-modul lain yang tidak terkait.

> Jika pemicu di atas belum terpenuhi, cukup pecah kode menjadi modul biasa di dalam crate yang sudah aktif.

---

## 5. Checklist Verifikasi Perubahan

Sebelum menyelesaikan perubahan apa pun di repositori ini:
- Pastikan `cargo check --workspace` (dan `cargo test --workspace` bila menyentuh kode) lolos tanpa error atau warning baru.
- Pastikan tidak ada perubahan tidak sengaja pada crate inti, `Cargo.toml`, atau kode lama di luar cakupan tugas.
- Perbarui dokumen di `docs/architecture/` bila batas crate atau arah dependensi berubah.
