# export

Status: planned

## Tanggung Jawab
Mengorkestrasi proses rendering offline, encoding video/audio, muxing ke berkas keluaran akhir, manajemen preset ekspor, dan pelaporan progres/pembatalan job.

## Rencana Sub-Modul
- `encoder`: abstraksi encoding video (H.264, HEVC, AV1, ProRes) dan audio (AAC, Opus, PCM).
- `muxer`: pengemasan stream terenkode ke kontainer target (MP4, MOV, MKV, GIF).
- `preset`: profil ekspor siap pakai (YouTube 4K, TikTok 9:16, arsip lossless).
- `job_queue`: antrean ekspor, jeda/batal aman, dan estimasi sisa waktu.
- `progress`: pelaporan metrik frame-rate render, ukuran estimasi, dan status tahap ekspor.

## Batas Dependensi & Trait
- Bergantung pada: `capcut-core`, `timeline`, `render`, `audio`, `media` (melalui trait).
- Kontrak batas: trait `VideoEncoder`, `AudioEncoder`, `Muxer`, dan `ExportObserver` agar implementasi codec konkret dapat dipertukarkan dan dipakai ulang oleh `cli`.
