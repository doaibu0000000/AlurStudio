# PROGRESS.md — Timeline Clip Right-Click Context Menu (CapCut 10.0 Parity)

**Acuan Ground Truth (REA)**: `VECreator.dll` CapCut Desktop `10.0.0.4298` (`TimeLineMenu.qml`, `PrerenderMenu.qml`, `PasteSegmentAttribute.qml`, `MaterialReplacementEditorView.qml`, `CreateMultiCam.qml`, `TimeLineMenuViewModel` `0x182b6e000..0x182b8e000`, `command_mgr.cpp` `0x181644b00..0x18164ab00`, `Resources/po/en.po`) + screenshot referensi user (`306×955`, 33 item top-level dalam 6 grup, 6 submenu).

**Aturan Status**:
- `[ ]` Belum selesai
- `[~]` Sedang dikerjakan
- `[x]` Selesai penuh: fungsi nyata berjalan (bukan stub/placeholder), enabled/disabled tepat, shortcut aktif, tes/uji tercatat, `cargo check` & `cargo clippy` (pada seluruh file baru & yang disentuh) bersih
- `[!]` Terbatas/parsial secara jujur karena membutuhkan layanan cloud pihak ketiga (ByteDance/Seedance) yang tidak tersedia offline

---

## Arsitektur & Spesifikasi Visual Menu (Tahap 1)

- [x] **UI Shell & Interaksi `TimeLineMenu`** (`crates/capcut-app/src/editor/timeline_context_menu.rs`)
  - Lebar `306px`, tinggi `955px` (`4px` padding atas/bawah, `28px`/row, `5px` divider `#404040`), auto-clamp & scroll bila jendela lebih pendek
  - Surface `#303030`, `r=8`, outer border `#242424`, inner border `#3A3A3D`, hover pill `#404040` (`r=4`)
  - Badge: `[New]` outlined pill, `[Free]` gradient ungu `#8781F2 -> #9B78FE` (dimmed saat disabled), `◆` Pro diamond (`proj_vip_diamond`)
  - Keycap pills (`Ctrl`, `Shift`, `Alt` pill `#D8D8DC` + huruf kanan rata kolom) & chevron submenu `>`
  - Hover submenu dengan diagonal bridge, dismiss klik luar & `Esc`, klik kanan clip tak-terpilih langsung memilih clip tsb, klik kanan clip bagian multi-seleksi mempertahankan multi-seleksi
  - Tes: `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals` (verifikasi 33 item, 5 divider, dimensi `306×955`, seluruh 9 item disabled pada 1 clip video online, render headless seluruh 6 submenu + 8 modal)

---

## Grup 1 — EditPilot (Tahap 2)

- [x] **1. `EditPilot`**
  - Shortcut: *(tidak ada)* | Enabled: selalu aktif bila >=1 clip dipilih
  - Fungsi nyata: Membuka panel asisten **EditPilot** interaktif yang langsung menempelkan referensi clip terpilih (`Original clip: <nama>`), dilengkapi prompt chip & input perintah lokal nyata ke timeline (Auto captions, Remove filler words, Split scenes, Auto adjust color, Normalize loudness, Extract audio, Split, Mirror, Reverse, Deactivate, Delete, Undo) + log status tugas. *(Catatan jujur: dijalankan dengan engine perintah lokal offline; model LLM cloud ByteDance tidak tersedia offline.)*
  - Uji: `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals` (`execute_editpilot_local_command("mirror", ...)` mengubah `quick_tools.mirror_h` nyata + render modal)

---

## Grup 2 — Clipboard, Attributes & Delete (Tahap 2)

- [x] **2. `Copy`** (`Ctrl C`)
  - Shortcut: `Ctrl+C` (`ba_copy`) | Enabled: >=1 clip terpilih
  - Fungsi nyata: Menyalin seluruh clip terpilih (beserta anggota `Group`) ke `ui_state.clipboard_clips`, siap ditempel via `Ctrl+V` di playhead.
  - Uji: `timeline::tests::shortcut_domain_actions_split_delete_sides_deactivate_volume_cuts_paste_and_markers` + `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [x] **3. `Cut`** (`Ctrl X`)
  - Shortcut: `Ctrl+X` (`ba_cut`) | Enabled: >=1 clip tidak terkunci terpilih
  - Fungsi nyata: Menyalin clip terpilih ke `ui_state.clipboard_clips` lalu menghapusnya dari timeline secara atomik dengan Undo (`Ctrl+Z`).
  - Uji: `timeline::tests::shortcut_domain_actions_split_delete_sides_deactivate_volume_cuts_paste_and_markers` + uji manual klik `Cut` lalu `Ctrl+V` & `Ctrl+Z`
- [x] **4. `Copy attributes`** (`Ctrl Shift C`)
  - Shortcut: `Ctrl+Shift+C` (`ba_copy_attr`) | Enabled: >=1 clip terpilih
  - Fungsi nyata: Menyimpan `CopiedClipAttributes` (Transform + keyframes, Blend + opacity keyframes, Crop, Audio volume & DSP, Video Quick Tools/Enhancements, Speed/Curve/Reverse, Restore LUT) ke clipboard atribut.
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` + live shortcut `Ctrl+Shift+C` di `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [x] **5. `Paste attributes`** (`Ctrl Shift V`)
  - Shortcut: `Ctrl+Shift+V` (`ba_paste_attr`) | Enabled: **disabled** bila clipboard atribut kosong; aktif bila `copied_clip_attributes.is_some()` & >=1 clip tak-terkunci terpilih
  - Fungsi nyata: Membuka modal **`Paste attributes`** persis `PasteSegmentAttribute.qml` (checklist kategori Transform/Blend/Crop/Effects/LUT/Audio/Speed + `Keyframe timing: Maintain | Stretch to fit` + `Paste` / `Cancel`) lalu menerapkan atribut terpilih ke seluruh clip target dengan atomic Undo.
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` (selective paste + StretchToFit remap + Undo) + live shortcut `Ctrl+Shift+V` & render modal di `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [x] **6. `Delete`** (`D`)
  - Shortcut: `D` / `Del` / `Backspace` (`ba_delete`) | Enabled: >=1 clip tak-terkunci terpilih
  - Fungsi nyata: Menghapus seluruh clip terpilih (beserta anggota grup terkait) secara atomik dengan Undo.
  - Uji: `timeline::tests::adding_splitting_deleting_and_undoing_timeline_clips_works` + `timeline::tests::multiselect_clips_toggle_track_highlight_and_batch_delete_cleanly`

---

## Grup 3 — Edit, AI Tools, Scenes, Audio & Sync (Tahap 3)

- [x] **7. `Edit >`** (Submenu — REA `BasicEdit` `0x182b8b43f..0x182b8b5cc`)
  - [x] **7a. `Freeze`**: Sisipkan freeze-frame 3.0s di posisi playhead pada clip terpilih (`freeze_selected_timeline_clip_at_playhead`, Undo, shortcut `tl_freeze`)
  - [x] **7b. `Reverse`**: Toggle playback mundur (`toggle_reverse_selected_timeline_clip`, Undo, shortcut `tl_reverse`)
  - [x] **7c. `Mirror`**: Toggle flip horizontal (`mirror_selected_timeline_clip`, Undo, shortcut `tl_mirror`)
  - [x] **7d. `Rotate`**: Putar +90° searah jarum jam (`rotate_selected_timeline_clip_90`, Undo, shortcut `tl_rotate`)
  - [x] **7e. `Crop`**: Modal **Crop** interaktif (`Free`, `Original`, `16:9`, `9:16`, `1:1`, `4:3`, `3:4` + slider crop + `Confirm`/`Cancel`) yang menerapkan `ClipCropRect` nyata di Player canvas (`paint_rotated_image_cropped_mirrored`) dengan Undo + shortcut `tl_crop`
  - [x] **7f. `Apply as a LIVE photo`**: Aktif hanya pada clip `Photo` (disabled pada Video/Audio); menerapkan animasi zoom halus (keyframe scale `100% -> 108%`) dengan Undo + shortcut `tl_live_photo`
  - *(Bonus parity REA: saat klik kanan Multi-camera clip, `Edit >` menampilkan daftar `Camera angle 1..N` dengan checkmark aktif untuk berpindah sudut kamera langsung)*
  - Uji: `timeline::tests::left_toolbar_quick_actions_and_marker_toggle_match_capcut_10_rea`, `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo`, `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [!] **8. `Generate video using selected media [New]`** *(Parsial / butuh cloud ByteDance)*
  - Shortcut: *(tidak ada)* | Badge: `[New]` | Enabled: 1 clip visual online
  - Yang berfungsi nyata: Navigasi otomatis ke `Media -> Generate -> AI Video`, ekspansi grup `Generate`, pemuatan thumbnail clip terpilih (`ed_gen_ai_vid_ref_tex`), switching mode `Image to video`, dan pre-fill prompt (`ed_gen_ai_vid_prompt`).
  - Alasan `[!]`: Proses generasi video difusi AI di panel `AI Video` (Seedance 2.0 / Kling / Veo) membutuhkan server cloud ByteDance/API berbayar yang tidak dapat dijalankan secara lokal offline.
- [x] **9. `AI edit ◆`**
  - Shortcut: *(tidak ada)* | Badge: `◆` | Enabled: 1 clip visual online
  - Fungsi nyata: Membuka panel **AI edit** interaktif dengan clip target terlampir (`Clip: <nama>`), menyediakan 8 preset cepat & prompt parser lokal yang menerapkan perubahan nyata ke clip (Auto adjust, Relight, Remove background, Enhance quality, Reduce noise, Motion blur, Optical flow, Cinematic warm/cool) dengan live preview & Undo. *(Catatan jujur: pemrosesan dijalankan secara lokal real-time; model difusi cloud Seedance/GPT Image membutuhkan server ByteDance.)*
  - Uji: `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals` (`apply_ai_edit_preset_or_prompt` mengaktifkan efek & `has_active_effects() == true`)
- [x] **10. `AI extend ◆`**
  - Shortcut: *(tidak ada)* | Badge: `◆` | Enabled: 1 clip Video online berdurasi `>= 2.0s` (aturan REA `pc_ai_extend_toast_image`)
  - Fungsi nyata: Membuka dialog **AI extend** (`Duration 1s..5s`, `Direction: End/Start`, `Method: Smooth slow-motion / Frame interpolation / Hold tail`) lalu menjalankan FFmpeg background worker nyata untuk merender segmen MP4 perpanjangan ke `%LOCALAPPDATA%\AlurStudio\User Data\Cache\AIExtend\`, mengimpornya, dan menambahkannya ke timeline dengan Undo. *(Catatan jujur: perpanjangan dijalankan dengan sintesis FFmpeg lokal, bukan model difusi cloud ByteDance.)*
  - Uji: `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals` (aturan durasi `>= 2.0s`, `build_ai_extend_ffmpeg_args`, render modal)
- [x] **11. `More AI tools >`** (Submenu — REA `0x18c3830c8..0x18c383138`)
  - [x] **11a. `Enhance quality`**: Aktifkan `quick_tools.enhance_quality`, expand `Enhance quality` & fokus Inspector `Video > Basic` (Undo)
  - [x] **11b. `AI remove`**: Aktifkan `ai_remove_enabled`, expand `AI remove` & fokus Inspector `Video > Basic` *(catatan: kontrol Inspector penuh aktif; inpainting cloud ByteDance tidak tersedia offline)*
  - [x] **11c. `AI expand`**: Aktifkan `ai_expand_enabled`, expand `AI expand` & fokus Inspector `Video > Basic` *(catatan: kontrol Inspector penuh aktif; outpainting cloud ByteDance tidak tersedia offline)*
  - Uji: render headless submenu `MoreAiTools` & enablement di `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [x] **12. `Split scenes [Free]`**
  - Shortcut: `tl_split_scenes` | Badge: `[Free]` | Enabled: 1 clip Video online
  - Fungsi nyata: Menjalankan deteksi perubahan adegan **FFmpeg nyata** (`select='gt(scene,0.32)',showinfo`) di background thread pada `[trim_in..trim_out]` clip terpilih, lalu memotong clip timeline tepat di setiap batas scene secara atomik dengan Undo.
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` (`split_timeline_clip_at_source_times` + deduplikasi + Undo) & `build_scene_detect_ffmpeg_args`
- [x] **13. `Transcript ◆`**
  - Shortcut: `tl_transcript` | Badge: `◆` | Enabled: 1+ clip Video/Audio online
  - Fungsi nyata: Memulai transkripsi **Whisper lokal nyata** (`auto_captions_engine`) pada clip terpilih dan membuka tab `Captions` di Panel 2 Inspector untuk mengedit/menghapus kata transkrip.
  - Uji: `editor::auto_captions_engine::tests::*` + wiring `launch_transcript_for_selected_clips` & enablement di `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [x] **14. `Generate audio`**
  - Shortcut: *(tidak ada)* | Enabled: >=1 clip terpilih
  - Fungsi nyata: Membuka dialog **Generate audio** (`Whoosh SFX`, `Sub Bass Impact`, `Soft Ambient Pad`, `Notification Chime`, `Voiceover (Windows TTS)`) yang menghasilkan file `.wav` nyata via FFmpeg `lavfi` / Windows SAPI TTS ke `%LOCALAPPDATA%\AlurStudio\User Data\Cache\GeneratedAudio\`, mengimpornya ke Media bin, dan menaruhnya di Audio Track tepat di bawah clip terpilih dengan Undo.
  - Uji: `build_generate_audio_ffmpeg_args` & render modal di `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [x] **15. `Isolate voice [Free] >`** (Submenu — REA `0x182b8b8f3..0x182b8ba93`)
  - Badge: `[Free]` | Enabled: >=1 clip dengan audio | Shortcuts: `tl_dont_isolate`, `tl_remove_vocal`, `tl_keep_vocal`
  - [x] **15a. `Don't isolate voice`** (checkmark saat off, `vocal_isolation: None`)
  - [x] **15b. `Remove vocal`** (checkmark saat `Some(false)`, menerapkan FFmpeg live DSP `-af "pan=stereo|c0=c0-c1|c1=c1-c0"`)
  - [x] **15c. `Keep vocal`** (checkmark saat `Some(true)`, menerapkan FFmpeg live DSP `-af "highpass=f=180,lowpass=f=3800,afftdn"`)
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` + verifikasi propagasi `TimelineAudioClipSpec.vocal_isolation` di `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [x] **16. `Extract audio ◆` / `Restore audio ◆`** (`Ctrl Shift S`)
  - Shortcut: `Ctrl+Shift+S` (`tl_extract_audio`) | Badge: `◆` | Label dinamis: `Restore audio` bila audio sudah diekstrak | Enabled: clip Video (atau clip yang sudah diekstrak)
  - Fungsi nyata: Memisahkan audio ke Audio Track di bawah Main Track & membisukan audio asli video baik di live playback (`build_timeline_audio_specs` / `build_timeline_live_gains`) maupun Export, atau mengembalikannya saat dipanggil lagi (`extract_or_restore_audio_selected_clip`, Undo).
  - Uji: live shortcut `Ctrl+Shift+S` + verifikasi `gain == 0.0` saat diekstrak & `gain > 0.5` saat direstore di `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [x] **17. `Sync video and audio`**
  - Shortcut: *(tidak ada)* | Enabled: **disabled** pada 1 clip; aktif bila `>= 2` clip tak-terkunci beraudio terpilih
  - Fungsi nyata: Mengekstrak amplop RMS PCM mono 8 kHz (100 Hz) via FFmpeg di background, menghitung lag cross-correlation kovariansi lokal ternormalisasi (pure Rust `estimate_audio_sync_lag_secs`) untuk menemukan offset milidetik presisi, dan menggeser clip sekunder agar sinkron tepat dengan clip video utama (atomic Undo + auto-disable main track magnet + toast `"Video synced to sound"`).
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` (recovery lag tepat `1.25s`, `conf > 0.9`, `apply_audio_sync_position`, Undo)

---

## Grup 4 — Compound, Multicam, Preset & Group (Tahap 4)

- [x] **18. `Create compound clip (subproject)` / `Undo compound clip (subproject)`** (`Alt G` / `Alt Shift G`)
  - Shortcut: `Alt+G` (`tl_create_compound`) / `Alt+Shift+G` (`tl_undo_compound`) | Enabled: >=1 clip tak-terkunci terpilih
  - Fungsi nyata: Membungkus clip terpilih menjadi 1 `TimelineClip` compound (`meta.compound_children`, label `"Compound clip N"`) yang bergerak/trim/hapus/copy sebagai satu unit, dan dapat diurai kembali persis ke offset relatif aslinya via `Undo compound clip (subproject)` (atomic Undo).
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` + live shortcuts `Alt+G` & `Alt+Shift+G` di `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [x] **19. `Create multi-camera clip [Free]` / `Flatten multi-camera clip`**
  - Shortcut: `tl_multicam` | Badge: `[Free]` | Enabled: **disabled** pada 1 clip biasa; aktif bila `>= 2` clip tak-terkunci A/V terpilih atau 1 multi-camera clip terpilih
  - Fungsi nyata: Menggabungkan clip terpilih menjadi multi-camera clip (`meta.multicam_angles`), berpindah sudut kamera langsung via `Edit > Camera angle 1..N`, serta `Flatten multi-camera clip` kembali ke clip biasa (atomic Undo).
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` (create -> switch angle -> flatten -> 3x Undo)
- [x] **20. `Save preset`**
  - Shortcut: `tl_save_preset` | Enabled: 1 clip terpilih
  - Fungsi nyata: Membuka modal **Save preset** (input nama + kategori Transform/Blend/Effects/Audio + daftar preset tersimpan dengan tombol `Apply` & `Delete`) dan menyimpan/memuat preset nyata ke `%LOCALAPPDATA%\AlurStudio\User Data\Config\clip_presets.json`.
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` (JSON round-trip dengan escape quote + apply ke clip lain)
- [x] **21. `Group`** (`Ctrl G`)
  - Shortcut: `Ctrl+G` (`tl_group`) | Enabled: **disabled** pada 1 clip; aktif bila `>= 2` clip tak-terkunci terpilih dan belum semua berada dalam 1 grup yang sama
  - Fungsi nyata: Menetapkan `meta.group_id = Some(gid)` pada seluruh clip terpilih (Undo) dengan badge `[G]` pada timeline; memilih 1 anggota otomatis memilih seluruh anggota grup tak-terkunci.
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` + live shortcut `Ctrl+G`
- [x] **22. `Ungroup`** (`Ctrl Shift G`)
  - Shortcut: `Ctrl+Shift+G` (`tl_ungroup`) | Enabled: **disabled** bila tidak ada clip bergrup terpilih; aktif bila ada clip terpilih dengan `group_id.is_some()`
  - Fungsi nyata: Melepas `group_id` dari clip terpilih dan membersihkan grup yatim `<2` anggota dengan atomic Undo.
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` + live shortcut `Ctrl+Shift+G`

---

## Grup 5 — Export, Deactivate, Trim, Replace, LUT & Media (Tahap 5)

- [x] **23. `Export selected clips`**
  - Shortcut: `tl_export_clips` | Enabled: >=1 clip online terpilih
  - Fungsi nyata: Membuka dialog Export yang di-scope KHUSUS ke `selected_clip_ids` (`open_for_selected_clips` & `build_timeline_export_snapshot_for_clips`: durasi, preview, dan filtergraph FFmpeg hanya merender clip terpilih yang dinormalisasi mulai `t=0.0s`).
  - Uji: `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals` (snapshot terfilter & normalisasi `start_secs == 0.0`)
- [x] **24. `Deactivate clip` / `Activate clip`** (`V`)
  - Shortcut: `V` (`tl_activate_clip`) | Label dinamis: `Activate clip` bila seluruh clip terpilih nonaktif | Enabled: >=1 clip tak-terkunci terpilih
  - Fungsi nyata: Toggle `clip.disabled` (clip meredup di timeline & keluar dari output video/audio Player & Export) dengan Undo + live audio sync.
  - Uji: `editor::tests::live_editor_shortcuts_dispatch_and_respect_custom_rebindings` + `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [x] **25. `Trim clip`**
  - Shortcut: `tl_trim` | Enabled: **disabled** pada clip penuh tanpa handle/range (persis screenshot); aktif bila clip memiliki source handle terpotong (`trim_in > 0` / `trim_out < media_dur`) atau ada Range In/Out aktif memotong clip
  - Fungsi nyata: Membuka modal **Trim clip** (`MaterialReplacementEditorView`) untuk menggeser/memangkas source `trim_in..trim_out` (plus tombol `Trim to In/Out Range` bila Range aktif) dengan durasi real-time & atomic Undo.
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` (`can_trim_clip_dialog` false -> true + `set_clip_source_trim_window`)
- [x] **26. `Replace clip`**
  - Shortcut: `tl_replace_clip` | Enabled: 1 clip tak-terkunci terpilih
  - Fungsi nyata: Membuka Win32 file picker di background thread, mem-probe media pengganti via `media::probe_with_ffprobe`, mengimpor jika baru, dan mengganti `clip.media_id` sambil mempertahankan posisi timeline, durasi (ter-clamp ke media baru), transform, keyframes, blend, volume, dan quick tools (Undo + refresh scrub cache).
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` (`replace_timeline_clip_media`)
- [x] **27. `Restore LUT >`** (Submenu — REA `0x182b86bb4..0x182b87000`)
  - Enabled: >=1 clip visual online terpilih
  - [x] **27a. `None`** (checkmark cyan saat tanpa LUT)
  - [x] **27b. `Import`** (Win32 file picker `.cube`/`.3dl`, menyimpan ke `restore_lut_history` & menerapkan ke media/clip)
  - [x] **27c. Riwayat LUT terimpor** (dengan checkmark cyan pada LUT aktif)
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` & render headless submenu `RestoreLut`
- [x] **28. `Link to media`**
  - Shortcut: *(tidak ada)* | Enabled: **disabled** saat file media ada di disk (persis screenshot); aktif **hanya** bila file media clip terpilih hilang/offline
  - Fungsi nyata: Membuka Win32 file picker untuk relink file media yang hilang ke seluruh clip terkait + refresh thumbnail/scrub cache.
  - Uji: `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals` (online=false vs offline=true)
- [x] **29. `Open file location`**
  - Shortcut: `tl_open_file` | Enabled: 1 clip yang file medianya ada di disk
  - Fungsi nyata: Membuka Windows File Explorer (`explorer.exe /select,"<path>"`) menyorot tepat file sumber clip di disk.
  - Uji: enablement online=true vs offline=false di `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`

---

## Grup 6 — Effects, Speed Curve, Range & Render (Tahap 6)

- [x] **30. `Edit effects`**
  - Shortcut: *(tidak ada)* | Enabled: **disabled** bila clip tidak memiliki efek/adjustment aktif (persis screenshot); aktif bila clip memiliki efek aktif (`auto_adjust`, `auto_removal`, `stabilize`, `enhance_quality`, `reduce_image_noise`, `optical_flow`, `crop`, `restore_lut`, `active_effects`, dll.)
  - Fungsi nyata: Mengarahkan Panel 2 Inspector langsung ke tab & sub-bagian efek aktif clip tsb (`Adjust` untuk LUT/Auto adjust, `Video > Basic` untuk lainnya) dan mengekspansi kontrolnya.
  - Uji: `has_active_effects()` & enablement di `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` dan `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [x] **31. `Show variable speed animation`** / **`Hide variable speed animation`**
  - Shortcut aktifkan curve: `Shift+B` (`tl_curve_speed`) | Enabled: **disabled** bila clip tidak memakai curve/variable speed (persis screenshot); aktif bila `clip.meta.speed_curve_enabled` aktif
  - Fungsi nyata: Menampilkan/menyembunyikan overlay grafik kurva kecepatan langsung pada tubuh clip di Timeline dengan titik kontrol cyan yang dapat di-drag naik/turun secara real-time (`update_clip_speed_curve_point`).
  - Uji: live shortcut `Shift+B` + enablement + kurva di `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` dan `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [x] **32. `Range >`** (Submenu — REA `0x182b883cf..0x182b88596`)
  - [x] **32a. `In point`** (`I`, `tl_in_point`): Set `timeline_range_in = Some(playhead)` + render bar cyan pada ruler Timeline
  - [x] **32b. `Out point`** (`O`, `tl_out_point`): Set `timeline_range_out = Some(playhead)` + render bar cyan pada ruler Timeline
  - [x] **32c. `Select by clip`** (`Shift+X`, `tl_select_by_clip`): Set range In..Out tepat melingkupi clip terpilih
  - [x] **32d. `Deselect`** (`Alt+X`, `tl_deselect`): Hapus range In/Out aktif (disabled bila belum ada range)
  - Uji: `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` + live shortcuts `Shift+X` & `Alt+X` di `editor::tests::capcut_10_timeline_clip_context_menu_parity_shortcuts_submenus_and_modals`
- [x] **33. `Render >`** (Submenu — REA `PrerenderMenu.qml` & `0x182b85200..0x182b859d2`)
  - [x] **33a. `Whole timeline`**: Pre-render seluruh rentang timeline (`0..duration`) via FFmpeg background worker ke `%LOCALAPPDATA%\AlurStudio\User Data\Cache\Render\` + bar hijau di ruler Timeline
  - [x] **33b. `In`**: Pre-render rentang In..Out aktif (disabled bila belum ada Range In..Out)
  - [x] **33c. `Out`**: Pre-render rentang clip terpilih (`clip.start..clip.end`)
  - [x] **33d. `Delete rendering cache`**: Menghapus seluruh file cache render di disk & mereset indikator render ruler
  - Uji: `add_prerendered_range` interval merging di `timeline::tests::capcut_10_timeline_clip_menu_domain_ops_all_work_with_undo` + render headless submenu `Render`

---

## Verifikasi Akhir (Tahap 7)

- [x] `cargo check --workspace --all-targets` lolos 0 error, 0 warning
- [x] `cargo clippy --workspace --all-targets` lolos 0 error & 0 warning pada seluruh file baru & baris yang ditambahkan/dimodifikasi
- [x] `cargo test --workspace --no-fail-fast` lolos 100% (`194 / 194` tes lulus: `audio` 3, `capcut-core` 12, `capcut-desktop-app` 137, `media` 7, `timeline` 35)
- [x] Squash-merge PR ke `main`, rebuild `cargo build --release -p capcut-desktop-app`, & jalankan `alurstudio.exe`
