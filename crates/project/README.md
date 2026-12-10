# project

Status: planned

## Tanggung Jawab
Mengelola skema berkas proyek AlurStudio, serialisasi/deserialisasi yang aman, migrasi versi skema, autosave atomik, serta relokasi aset media yang hilang.

## Rencana Sub-Modul
- `schema`: definisi format dokumen proyek berversi (JSON/bincode) beserta validasi integritas.
- `serializer`: pembacaan dan penyimpanan proyek secara atomik (write-temp + rename).
- `migration`: konversi otomatis proyek dari versi skema lama ke versi terbaru.
- `autosave`: snapshot berkala, pemulihan crash (crash recovery), dan manajemen riwayat cadangan.
- `asset_index`: pelacakan jalur media relatif/absolut dan resolusi media offline.

## Batas Dependensi & Trait
- Bergantung pada: `capcut-core`, `timeline` (model data proyek).
- Kontrak batas: trait `ProjectStore` dan `SchemaMigration` untuk mendukung penyimpanan lokal maupun sinkronisasi cloud di masa depan.
