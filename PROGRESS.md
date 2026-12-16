# PROGRESS.md — Video > Basic Inspector Full Parity & Real Functionality (CapCut 10.0)

**Acuan Ground Truth (REA)**: CapCut Desktop `10.0.0.4298` (`VECreator.dll`, `VideoBasicSettingSubView.qml`, `SegmentTransformView.qml`, `VideoBlendGroupView.qml`, `VideoAntiShakingView.qml`, `VideoQualityEnhanceView.qml`, `VideoNoiseReductionView.qml`, `VideoSmartCompleteFrame.qml`, `VideoInPaintingView.qml`, `NewVideoOutPaintingView.qml`, `VideoEyeCorrectView.qml`, `VideoMouthShapeDriverVIew.qml`, `VideoSmartRelightSubView.qml`, `VideoSmartCropView.qml`, `VideoDeflickerView.qml`, `VideoSmartMotionView.qml`, `VideoObjectLockedSubView.qml`, `VideoMotionBlurView.qml`, `VideoBackgroundSettingSubView.qml`, `MainTimeLineSegmentVideo.qml`, `Resources/po/en.po`) + 7 screenshot referensi user.

**Aturan Status**:
- `[x]` Selesai penuh: tampilan identik CapCut 10.0, fungsi nyata berjalan di Player/FFmpeg/Export (bukan stub/placeholder), state per-clip + Undo atomik, enabled/disabled & tooltip tepat, tes/uji tercatat, `cargo check` & `cargo clippy` bersih
- `[!]` Terbatas/tidak bisa 100% lokal karena membutuhkan model neural/difusi cloud ByteDance (dijelaskan jujur; bagian lokal yang bisa berjalan tetap diimplementasikan nyata)

---

## Arsitektur Inti & Parity Visual Panel (Tahap 1–2)

- [x] **State Per-Clip `VideoBasicEffects` + Atomic Undo** (`crates/timeline/src/clip.rs`, `crates/timeline/src/video_basic_ops.rs`)
  - Seluruh state 18 bagian `Video > Basic` tersimpan **per clip** (`ClipExtendedMeta.basic_fx`) dengan isolasi antar-clip, pewarisan saat split, dan Undo/Redo atomik (`Ctrl+Z` / `Ctrl+Shift+Z`)
  - Keyframe `Relight` nyata per-channel + persistensi preset ke `%LOCALAPPDATA%\AlurStudio\User Data\Config\relight_presets.json`
  - Signature content-addressed (`video_fx_processing_signature`) untuk cache FFmpeg sehingga Undo/Redo berpindah instan antara video asli & hasil olahan
- [x] **Parity Visual Header, Badges, Tooltips `(?)`, & Timeline Clip Pills** (`video_inspector.rs`, `video_blend_ui.rs`, `video_relight_ui.rs`, `editor/timeline.rs`)
  - Urutan 18 seksi persis 7 screenshot: `Transform`, `Blend` (collapsed default sesuai `VideoBlendGroupView`), `Stabilize`, `Enhance quality`, `Reduce image noise`, `Optical flow`, `AI remove`, `AI expand`, `AI remix`, `Eye contact`, `Lip sync`, `Relight`, `Auto reframe`, `Remove flickers`, `AI movement`, `Camera tracking`, `Motion blur`, `Canvas`
  - Tooltip `(?)` persis `en.po` CapCut 10.0 pada `Enhance quality > Level`, `Eye contact`, `Remove flickers > Level`, dan `Motion blur`
  - Tombol `Apply to all` pada `Optical flow` dimmed/disabled saat unchecked (persis screenshot 3)
  - Pill efek di header clip Timeline (`"Enhance quality"`, `"Stabilize"`, `"Reduce image noise"`, `"Optical flow"`, `"Remove flickers"`, `"Motion blur"`, `"Camera tracking"`, `"Relight"`, dll., persis screenshot 1) + pill progres live (`"Stabilizing 45%"`, `"Enhancing 62%"`) saat worker FFmpeg berjalan

---

## Daftar Lengkap 18 Item `Video > Basic` (Tahap 2–6)

- [x] **1. `Transform`** (`Scale`, `Uniform scale`, `Position X/Y`, `Rotate` + dial, 8 tombol `Align/Distribute`, `Reset ↺`, `Keyframes < ◇ >`)
  - Verifikasi penuh: seluruh kontrol, shortcut/keyframe, multi-select mix state, live Player & Export parity + Undo.
- [x] **2. `Blend`** (`[✓] Blend ▾`, `Reset ↺`, `Keyframes < ◇ >`, `Mode` 11 blend modes, `Opacity 0..100%`)
  - Kompositing **seluruh 11 BlendMode** (`Default`, `Brighten`, `Screen`, `Darken`, `Overlay`, `Hard light`, `Soft light`, `Color burn`, `Linear burn`, `Color dodge`, `Multiply`) + `Opacity` ber-keyframe secara nyata di **Player live** (per-pixel `VideoBlendMode::blend_channel` dengan frame cache) DAN **FFmpeg Export** (`blend=all_mode=...` / `all_expr='max(A+B-255,0)'` + `colorchannelmixer`).
- [x] **3. `Stabilize ◆`** (`[ ] Stabilize ◆ ▾`, `Level`: `Recommended`, `Minimum cut`, `Most stable`)
  - Background FFmpeg worker 2-pass nyata (`vidstabdetect` + `vidstabtransform` dengan smoothing/zoom per level + fallback `deshake`) yang meng-cache `.mp4` di `%LOCALAPPDATA%\AlurStudio\User Data\Cache\VideoBasic` untuk playback Player + Export, plus pill `"Stabilize"` & progres live + Undo.
- [x] **4. `Enhance quality ◆`** (`[ ] Enhance quality ◆ ▾`, `Level (?)`: `HD`, `UHD`, `AI HD`)
  - Background FFmpeg enhancement nyata (`hqdn3d` + `unsharp` + `eq` sesuai `HD`/`UHD`/`AI HD`) + playback Player + Export + pill `"Enhance quality"` di Timeline (persis screenshot 1) + tooltip `pc_uhd_clear` + Undo.
- [x] **5. `Reduce image noise ◆`** (`[ ] Reduce image noise ◆ ▾`, `Level`: `Weak`, `Strong`)
  - Background FFmpeg denoiser nyata (`hqdn3d=3:2:5:4` Weak / `hqdn3d=8:6:10:8` Strong) untuk playback Player + Export + pill `"Reduce image noise"` di Timeline + Undo.
- [x] **6. `Optical flow ◆`** (`[ ] Optical flow ◆ ▾`, `Apply to all`, `Frame rate: 30 fps / 50 fps / 60 fps`)
  - Background FFmpeg `minterpolate=fps=30|50|60:mi_mode=mci:mc_mode=aobmc` nyata + Export + `Apply to all` (dimmed/disabled saat unchecked persis screenshot 3) + pill `"Optical flow"` di Timeline + Undo.
- [x] **7. `AI remove ◆`** (`[ ] AI remove ◆ ▾`, `Reset ↺`, `Smart brush / Brush / Eraser`, `Size 1..100`, `Prompt`, `✦ Remove`)
  - Brush/eraser interaktif langsung di atas Player canvas untuk menggambar masker objek/watermark + worker FFmpeg `delogo` lokal nyata saat klik `✦ Remove` untuk Player & Export + Undo. *(Transparan: memakai FFmpeg `delogo` inpainting spasial lokal; rekonstruksi generatif berbasis prompt teks memerlukan model difusi cloud ByteDance.)*
- [x] **8. `AI expand [Free]`** (`[ ] AI expand Free ▾`, `Reset ↺`, `Aspect ratio` 10 opsi, `✦ Generate`)
  - Saat klik `✦ Generate`, worker FFmpeg lokal mengekspansi kanvas video ke rasio target (`16:9`, `9:16`, `1:1`, `4:3`, `2.35:1`, dll.) dengan perluasan tepi ter-blur halus ke cache & menerapkan ke Player + Export + Undo. *(Transparan: ekspansi tepi ter-blur lokal; outpainting generatif gambar baru memerlukan model difusi cloud ByteDance.)*
- [!] **9. `AI remix [Try free]`** (`[ ] AI remix Try free ▾`, `Reset ↺`, `Describe your edit`, `✦ Generate`)
  - **Alasan `[!]`**: Pengeditan objek video-to-video generatif bebas berbasis teks memerlukan server model difusi cloud ByteDance yang tidak tersedia offline.
  - **Yang berjalan nyata secara lokal**: Klik `✦ Generate` menjalankan parser prompt gaya lokal nyata (`bw`, `vintage`, `neon`, `warm`, `cool`, `cinematic`, `vivid`, `dreamy`) via FFmpeg filter di Player & Export + Undo; untuk prompt objek generatif menampilkan pesan jujur yang jelas.
- [!] **10. `Eye contact (?) [Free]`** (`[ ] Eye contact ? Free` — non-collapsible persis `VideoEyeCorrectView.qml`)
  - **Alasan `[!]`**: Pengalihan arah bola mata neural (gaze redirection) membutuhkan model AI wajah proprietari/cloud ByteDance yang tidak tersedia offline.
  - **Yang berjalan nyata secara lokal**: Checkbox per-clip dengan Undo atomik, tooltip persis `pc_eye_contact_guide`, dan pill `"Eye contact"` di Timeline clip.
- [!] **11. `Lip sync [Try free]`** (`[ ] Lip sync Try free ▾`, `Enter text` / `Add audio`, `Select voice`, `Keep background sound`, `✦ Generate`)
  - **Alasan `[!]`**: Animasi ulang bentuk bibir neural pada frame video membutuhkan model AI cloud ByteDance yang tidak tersedia offline.
  - **Yang berjalan nyata secara lokal**: Pada `Enter text` + `✦ Generate`, benar-benar mensintesis voiceover `.wav` lokal via Windows SAPI (`System.Speech`) dan menempatkannya sejajar di Audio Track (serta membisukan audio asli video bila `Keep background sound` OFF) dengan Undo.
- [x] **12. `Relight ◆`** (`[ ] Relight ◆ ▾`, `Keyframes < ◇ >`, 4 tab `Facial`/`Ambient`/`Creative`/`Presets`, `Light 1..3 +`, `Type`, `Object`, `Color` picker, `Intensity`/`Radius`/`Distance`/`Position X,Y`/`Highlights`/`Brightness`, `Save as preset`)
  - Pencahayaan 2D nyata (`Point` radial mesh / `Directional` beam mesh + highlight core, mendukung hingga 3 lampu + draggable handle di Player) secara live di **Player** & **FFmpeg Export** (`colorbalance` + `eq`), keyframe `< ◇ >` independen per-channel, serta `Save as preset` menyimpan & memuat dari `relight_presets.json` + Undo.
- [x] **13. `Auto reframe ◆`** (`[ ] Auto reframe ◆ ▾`, `Aspect ratio`, `Image stabilization`, `Camera moving speed`, `Apply`)
  - Klik `Apply` menjalankan background worker CV nyata (`ffmpeg` grayscale 96×54 + pure-Rust edge/motion saliency tracker `analyze_saliency_centers_luma`), mengatur `Scale` penutup rasio target (`16:9`, `9:16`, `1:1`, `4:3`, `3:4`, dll.) & menyuntikkan keyframe `Position X/Y` yang dihaluskan + Undo.
- [x] **14. `Remove flickers ◆`** (`[ ] Remove flickers ◆ ▾`, `Mode: Flashlight / Time-lapse`, `Level (?): Weak / Recommended / Strong`)
  - Background FFmpeg `deflicker=mode=am|gm:size=5|9|15` nyata untuk playback Player + Export + tooltip `pc_fast_for_weak_and_slow_for_strong` + pill `"Remove flickers"` di Timeline + Undo.
- [x] **15. `AI movement ◆`** (`[ ] AI movement ◆ ▾`, `Reset ↺`, 5 preset `None`/`Dynamic`/`Zoom`/`Shake`/`Soft`, slider `Scale`/`Rotation`/`Distance`)
  - Evaluasi kurva gerakan kamera live di Player (`effective_ai_movement_offset`: `Dynamic` push+pan, `Zoom` smooth push-in, `Shake` handheld micro-shake, `Soft` breathing float) dikalibrasi slider `Scale`/`Rotation`/`Distance` + terekspor nyata ke FFmpeg Export + Undo.
- [x] **16. `Camera tracking ◆`** (`[ ] Camera tracking ◆ ▾`, `Reset ↺`, `Face`/`Body`/`Hand`/`Custom`, reticle ROI interaktif di Player, `Start`)
  - Kotak target `Track ROI` cyan draggable & resizable di atas Player canvas; klik `Start` menjalankan pure-Rust coarse+fine SAD template tracker (`track_template_sequence_luma`) pada frame grayscale FFmpeg 4 fps dan menyuntikkan keyframe `Position X/Y` nyata untuk mengunci subjek tetap terpusat di Player & Export + Undo.
- [x] **17. `Motion blur (?) ◆`** (`[ ] Motion blur ? ◆ ▾`, `Reset ↺`, `Blur 0..100`, `Blend 0..100`, `Direction: Both/Forward/Backward`, `Speed: Once/Twice/4 times/6 times`)
  - Background FFmpeg temporal motion blur nyata (`tmix=frames=...:weights=...`) sesuai `Blur`/`Blend`/`Direction`/`Speed` untuk Player + Export + tooltip `pc_motion_blur_apply_fragment` + pill `"Motion blur"` di Timeline + Undo.
- [x] **18. `Canvas`** (`[✓] Canvas ▾`, `Apply to all`, dropdown `None`/`Blur`/`Color`/`Pattern`/`Brand backgrounds` + sub-panel penuh)
  - Sub-panel `Blur` (4 langkah `1/16`, `6/16`, `12/16`, `16/16`), `Color` (rainbow color picker + 17 swatch), `Pattern` (8 pola prosedural 192×192), `Brand backgrounds` (file picker Win32), render live di belakang video pada **Player** & **FFmpeg Export**, serta `Apply to all` menyalin ke seluruh clip video/foto tak-terkunci dengan Undo.

---

## Verifikasi Akhir (Tahap 7)

- [x] `cargo check --workspace --all-targets` bersih (0 error, 0 warning)
- [x] `cargo clippy --workspace --all-targets` bersih (0 error, 0 warning di seluruh file baru `video_basic_ops.rs`, `video_basic_workers.rs`, `video_basic_render.rs`)
- [x] `cargo test --workspace --no-fail-fast` lolos 100% (`196/196` tes lulus: `audio` 3, `capcut-core` 12, `capcut-desktop-app` 138, `media` 7, `timeline` 36)
- [x] Langkah uji manual: pilih clip video di Timeline -> buka Inspector `Video > Basic` -> uji centang `Enhance quality` (lihat pill `"Enhance quality"` muncul di header clip Timeline & hasil video tajam), ubah `Blend` (`Multiply`/`Screen`/`Linear burn`) & `Opacity`, uji `Canvas` (`Blur`/`Color`/`Pattern`/`Brand` + `Apply to all`), uji `Relight` (geser lampu di Player + klik diamond `< ◇ >` + `Save as preset`), uji `AI movement` saat playback, uji `AI remove` (kuas di Player + `✦ Remove`), uji `Camera tracking` (geser kotak `Track ROI` + `Start`), uji `Auto reframe` (`Apply`), dan verifikasi `Ctrl+Z` / Export MP4.
