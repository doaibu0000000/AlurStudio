# PROGRESS.md — CapCut 10.0 Auto Captions, Validasi >2 Jam, & Timeline Multi-Jam Parity

Branch: `feat/auto-captions-capcut-parity`
Model ASR: **Tetap menggunakan model lokal AlurStudio yang sudah ada** (`whisper-cli.exe` OpenBLAS + `ggml-large-v3-turbo-q5_0.bin` + `ggml-tiny-q5_1.bin` + `ggml-silero-v5.1.2.bin` di `auto_captions_engine.rs`).
Sumber Ground Truth REA: `CapCut 10.0.0.4298` (`VECreator.dll`, `Resources/po/en.po`, `CaptionRecognitionPanelView.qml`).

## Aturan Selesai (Definition of Done)
Satu item dicentang `[x]` hanya jika:
1. Fungsinya benar-benar berjalan nyata (bukan `println!`, `todo!()`, atau placeholder).
2. State enabled/disabled, validasi, toast, dan shortcut-nya sama persis dengan CapCut 10.0.
3. Ada tes otomatis (`cargo test`) dan/atau langkah uji manual yang tercatat.
4. `cargo check --workspace --all-targets` dan `cargo clippy --workspace --all-targets` bersih (0 error, 0 warning baru).

---

## Tahap 1 — Validasi Pra-Pengenalan & White `VEToast` CapCut 10.0 (REA `VECreator.dll` `0x185eab4c3`, `0x185ea7650`, `0x185ea9542..0x185ea975f`)
- [x] **1.1 Batas Durasi Clip > 2 Jam (`7200.0s` / `7,200,000 ms`) pada `Auto captions` & `Auto lyrics`**:
  - Diimplementasikan di `validate_auto_caption_sources` & `clip_exceeds_two_hour_limit` (`auto_captions_engine.rs`) dan dipanggil sebelum spawn worker di `captions_panel_ui.rs`.
  - Clip `<= 7200.0s` lolos; clip `> 7200.0s` langsung menampilkan white `VEToast`: `"Clip is more than 2 hours. Split and recognize again"` tanpa membuka modal loading.
  - Uji otomatis: `editor::tests::auto_captions_2h_limit_toasts_batching_templates_dropdown_scroll_and_multi_hour_ruler_parity`.
- [x] **1.2 Validasi Tidak Ada Audio / Semua Muted (`pc_reidentify_after_add_audio`)**:
  - Timeline kosong / track muted / clip disabled / volume 0 langsung menampilkan white `VEToast`: `"Turn on volume or add audio to recognize speech"`.
  - Uji otomatis: `editor::tests::auto_captions_2h_limit_toasts_batching_templates_dropdown_scroll_and_multi_hour_ruler_parity`.
- [x] **1.3 Validasi > 2 Jam & Empty Audio pada Klik Kanan `Transcript ◆`**:
  - `launch_transcript_for_selected_clips` (`timeline_context_workers.rs`) memvalidasi track mute, volume 0, dan batas `> 7200.0s` dengan white `VEToast` `"Can’t transcribe clips longer than 2 hours"`.
  - Uji otomatis: `editor::tests::auto_captions_2h_limit_toasts_batching_templates_dropdown_scroll_and_multi_hour_ruler_parity`.
- [x] **1.4 Split & Re-Recognize Batching `<= 2 Jam` (`VECreator.dll @ 0x185ea7650`)**:
  - `pack_audio_sources_by_max_duration` mengelompokkan clip hasil split ke batch `<= 7200.0s` dengan rebasing `batch_origin` (tanpa padding sunyi berjam-jam) dan timeout FFmpeg/Whisper proporsional, tetap memakai model Whisper lokal AlurStudio.
  - Uji otomatis: `editor::tests::auto_captions_2h_limit_toasts_batching_templates_dropdown_scroll_and_multi_hour_ruler_parity`.
- [x] **1.5 Presisi Visual White `VEToast` di atas Timeline (`media_1797423132807_ceaed2bd.png`)**:
  - Kapsul putih `#FFFFFF`, teks `#141414`, tinggi `28px`, radius `14px`, padding horizontal `16px`, posisi `ruler_top_y + 40.0`, seluruh toast caption/lyrics/import/transcript diarahkan ke `show_timeline_toast`.
  - Uji otomatis: `editor::tests::capcut_10_select_split_modes_cutting_axis_and_white_toast_match_rea` & `auto_captions_2h_limit_toasts_batching_templates_dropdown_scroll_and_multi_hour_ruler_parity`.

## Tahap 2 — Paritas Penuh Panel `Captions > Auto captions` & Kontrol (`media_1797423184348_770090ea.png`)
- [x] **2.1 `Spoken language` (`Auto detect` + 50 bahasa CapCut)**:
  - Dropdown `#343337`, border `#29292D`, tinggi `22px`, popup `VEComboBox` 6 item terlihat + scrollbar `AsNeeded`, serta konsumsi scroll mouse di `consume_foreground_context_menu_scroll` agar panel belakang tidak ikut bergulir.
  - Uji otomatis: `editor::tests::auto_captions_2h_limit_toasts_batching_templates_dropdown_scroll_and_multi_hour_ruler_parity`.
- [x] **2.2 `Bilingual captions ◆` (`None` + 23 bahasa target, auto-exclude bahasa Spoken)**:
  - Label + ikon diamond Pro ungu, tetap aktif saat `Identify filler words` ON, terjemahan batch nyata (`translate_captions_batch` dengan fallback offline), progress realtime `"Translating... X%"`.
  - Uji otomatis: `editor::auto_captions_engine::tests::whisper_cpp_language_codes_progress_parser_and_indonesian_chunker_work`.
- [x] **2.3 `Identify filler words ◆` (Toggle Switch + Persistensi `auto_caption.ini` + Alur Hapus Filler)**:
  - Tampil hanya untuk `Auto detect`, `English`, `Chinese`, switch `36×16` (`#00C1CD` ON / `#4F4F4F` OFF), tersimpan di `auto_caption.ini`, otomatis membuka Panel 2 `Captions > Remove filler words` setelah `Generate`.
  - Uji otomatis: `editor::captions_panel_ui::tests::auto_caption_ini_filter_words_default_and_roundtrip_match_capcut_10` & `timeline::tests::caption_remove_filler_words_cuts_video_ripples_and_undoes_match_capcut_10`.
- [x] **2.4 `Delete current captions` Checkbox + Undo/Redo Atomik**:
  - `apply_generated_captions` (`crates/timeline/src/workspace.rs`) kini mencatat `push_caption_undo_snapshot` sehingga `Ctrl+Z` / `Ctrl+Shift+Z` membatalkan & mengulang `Generate`, `Delete current captions`, dan `Add captions` secara atomik.
  - Uji otomatis: `timeline::tests::apply_generated_captions_delete_current_and_multi_hour_zoom_work_end_to_end`.
- [x] **2.5 Tombol `Generate` + Badge `[◆ Pro]` + `LVLoadingDialog` Realtime 0%→100%**:
  - Ukuran `76×22` `#00C1CD` + badge flush kanan-atas `31×12` `#1C1C1C` `[◆ Pro]`, nonaktif saat busy, `Cancel`/`Esc` menghentikan worker & menampilkan white `VEToast`.
  - Uji otomatis: `editor::auto_captions_engine::tests::loading_dialog_progress_controller_is_realtime_monotonic_and_reaches_100_on_completion`.
- [x] **2.6 `Captions > Templates` Real Working Presets (Hapus Placeholder)**:
  - Placeholder dihapus dan diganti 16 preset nyata per kategori (`Trending`, `Basic`, `Cute`, `Vlog`) yang langsung memperbarui `state.caption_style` dan menampilkan white `VEToast`.
  - Uji otomatis: `editor::tests::auto_captions_2h_limit_toasts_batching_templates_dropdown_scroll_and_multi_hour_ruler_parity`.
- [x] **2.7 `Captions > Auto lyrics` & `Captions > Add captions` (`SRT`, `LRC`, `ASS`)**:
  - Validasi 2-jam + no-audio + white `VEToast` seragam + Undo atomik saat impor file subtitle.
  - Uji otomatis: `editor::captions_panel_ui::tests::captions_tab_nav_and_lyrics_defaults_match_capcut_10` & `timeline::tests::caption_clips_apply_delete_current_srt_roundtrip_and_parsers_work`.

## Tahap 3 — Paritas Timeline Multi-Jam (`07:40:08:08`, Ruler `00:00 | 10:00:00 | 20:00:00`) (`media_1797423132807_ceaed2bd.png`)
- [x] **3.1 Skala Zoom Multi-Jam & Auto-Zoom Clip Pertama (`kWidthRatioForEmptyProject = 0.33`)**:
  - `TimelineToolState::MIN_LONG_ZOOM_LEVEL = -1.1` + `min_zoom_for_duration` + `zoom_in_with_floor` / `zoom_out_with_floor` menjaga `0.35 == 16.0 px/s` kompatibel mundur dan langsung menskalakan clip 7j40m (`27,608s`) ke ~33% lebar viewport.
  - Uji otomatis: `timeline::tests::apply_generated_captions_delete_current_and_multi_hour_zoom_work_end_to_end`.
- [x] **3.2 Ruler Multi-Jam `00:00` | `10:00:00` | `20:00:00` & Interaksi Presisi Rendah `px_per_sec`**:
  - Clamp `px_per_sec.max(0.01)` diperbarui menjadi `MIN_TIMELINE_PX_PER_SEC = 0.0005` di `timeline_layout.rs`, `timeline_toolbar.rs`, dan `timeline.rs`.
  - Player timecode `07:40:08:08` dan ruler `00:00` / `10:00:00` / `20:00:00` terverifikasi penuh.
  - Uji otomatis: `editor::tests::auto_captions_2h_limit_toasts_batching_templates_dropdown_scroll_and_multi_hour_ruler_parity`.

## Tahap 4 — Pengujian Otomatis, Clippy, & Build Rilis
- [x] **4.1 Unit Test & Headless E2E Test Lengkap**:
  - `cargo test --workspace --no-fail-fast`: **199 passed, 0 failed** (`audio: 3`, `capcut-core: 12`, `capcut-desktop-app: 140`, `media: 7`, `timeline: 37`).
- [x] **4.2 Verifikasi Bersih & Langkah Uji Manual**:
  - `cargo check --workspace --all-targets`: 0 error, 0 warning.
  - `cargo clippy --workspace --all-targets`: 0 error, 0 warning baru pada seluruh kode yang ditambah/diubah.
  - Uji manual yang disarankan di `alurstudio.exe`:
    1. Impor video berdurasi >2 jam (mis. 7j40m) lalu seret ke Timeline -> pastikan clip langsung terskala rapi dengan ruler `00:00 | 10:00:00 | 20:00:00` dan Player `00:00:00:00 / 07:40:08:08`.
    2. Buka `Captions > Auto captions`, klik `Generate` -> pastikan muncul kapsul putih `VEToast` di atas Timeline: `"Clip is more than 2 hours. Split and recognize again"` tanpa modal loading.
    3. Split clip (`Ctrl+B` / mode `B`) menjadi potongan `<= 2 jam`, hapus/sisakan potongan yang diinginkan, lalu klik `Generate` -> pastikan pengenalan memakai model Whisper lokal AlurStudio dengan progress 0%→100% dan `Ctrl+Z` meng-undo atomik.
    4. Buka dropdown `Spoken language` / `Bilingual captions` lalu gulir dengan roda mouse -> pastikan Timeline di belakang tidak ikut bergulir.
    5. Buka `Captions > Templates` -> pilih kategori `Trending`/`Basic`/`Cute`/`Vlog` dan klik preset -> pastikan gaya caption berubah langsung.
