# effects

Status: planned

## Tanggung Jawab
Menyediakan pustaka efek visual, color grading, transisi, masking, serta registri parameter efek bawaan yang kompatibel dengan pipeline render dan sistem plugin.

## Rencana Sub-Modul
- `color`: koreksi warna (exposure, contrast, HSL, curves) dan penerapan 3D LUT.
- `filter`: blur, sharpen, glow, vignette, dan shader efek bergaya sinematik.
- `transition`: transisi antar klip (crossfade, wipe, zoom, motion blur) berbasis progres `0.0..=1.0`.
- `mask`: masking bentuk geometris, feathering, dan inversi alpha.
- `registry`: katalog definisi efek, schema parameter, dan nilai default.

## Batas Dependensi & Trait
- Bergantung pada: `capcut-core`, `plugin-api` (kontrak efek standar).
- Kontrak batas: trait `VisualEffect` dan `TransitionProcessor` yang dapat diimplementasikan baik oleh efek bawaan maupun plugin eksternal.
