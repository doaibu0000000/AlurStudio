# timeline

Status: planned

## Tanggung Jawab
Mengelola model data dan operasi penyuntingan timeline non-destruktif (multi-track, pemotongan, pergeseran, dan evaluasi nilai properti berdasarkan waktu) tanpa ketergantungan pada UI.

## Rencana Sub-Modul
- `track`: manajemen layer video, audio, teks, dan efek beserta urutan z-index dan status lock/mute.
- `clip`: rentang waktu sumber/timeline, trim, split, speed ramp, dan referensi aset media.
- `keyframe`: titik animasi, kurva easing, dan interpolasi parameter secara deterministik.
- `snapping`: kalkulasi magnetik playhead, tepi klip, dan marker.
- `edit_ops`: operasi ripple, roll, slip, slide, serta command pattern untuk undo/redo.

## Batas Dependensi & Trait
- Bergantung pada: `capcut-core` (tipe waktu rasional, ID stabil, error inti).
- Tidak boleh bergantung pada: UI (`capcut-app`), GPU renderer konkret, atau codec konkret.
- Kontrak batas: trait `TimelineEvaluator` dan `EditCommand` untuk memisahkan evaluasi frame dari layer UI dan render.
