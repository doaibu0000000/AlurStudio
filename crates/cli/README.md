# cli

Status: planned

## Tanggung Jawab
Menyediakan antarmuka baris perintah (CLI) headless untuk inspeksi proyek, render/ekspor otomatis di server atau CI, pemrosesan batch, dan verifikasi uji regresi tanpa membuka GUI desktop.

## Rencana Sub-Modul
- `commands`: parsing sub-perintah (`inspect`, `render`, `validate`, `doctor`).
- `render_headless`: orkestrasi pipeline render/export tanpa jendela desktop.
- `inspect`: ringkasan struktur proyek, aset media, dan diagnosa codec sistem.
- `batch`: eksekusi antrean proyek dari konfigurasi skrip atau CI.

## Batas Dependensi & Trait
- Bergantung pada: `capcut-core`, `project`, `timeline`, `render`, `audio`, `export` (bukan `capcut-app`).
- Kontrak batas: mengonsumsi seluruh engine melalui trait domain yang sama dengan GUI untuk memastikan hasil render CLI dan desktop identik.
