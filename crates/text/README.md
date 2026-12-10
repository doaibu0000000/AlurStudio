# text

Status: planned

## Tanggung Jawab
Menangani tata letak teks, font shaping, styling tipografi (outline, shadow, background, gradient), subtitle/captions, dan animasi teks untuk dirender ke frame video.

## Rencana Sub-Modul
- `layout`: pembungkusan baris, perataan paragraf, dan perhitungan bounding box multiskrip.
- `shaping`: integrasi shaping glyph kompleks (Latin, CJK, RTL, emoji) dan fallback font.
- `style`: atribut warna, gradien, stroke, bayangan, serta kotak latar teks.
- `captions`: impor/ekspor subtitle (SRT, ASS, WebVTT) dan sinkronisasi segmen waktu.
- `animation`: animasi masuk/keluar/loop per kata atau per karakter.

## Batas Dependensi & Trait
- Bergantung pada: `capcut-core`.
- Kontrak batas: trait `TextLayoutEngine` dan `TextRasterizer` untuk memisahkan engine shaping/font dari backend render frame.
