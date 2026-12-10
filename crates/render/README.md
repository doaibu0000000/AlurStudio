# render

Status: planned

## Tanggung Jawab
Mengeksekusi render graph dan compositing frame video (GPU/CPU) untuk pratinjau real-time maupun rendering offline secara deterministik.

## Rencana Sub-Modul
- `graph`: representasi DAG node compositing, caching hasil antara, dan penjadwalan pass.
- `compositor`: blending multi-layer, transformasi 2D/3D, crop, dan pengelolaan ruang warna.
- `gpu_context`: inisialisasi device grafis dan manajemen tekstur/framebuffer (mis. `wgpu`).
- `frame_pool`: alokasi ulang buffer frame untuk menekan tekanan memori selama playback.
- `preview`: sinkronisasi frame render terhadap clock playback UI.

## Batas Dependensi & Trait
- Bergantung pada: `capcut-core`, `timeline`, `media`, `effects`, `text` (melalui trait).
- Kontrak batas: trait `Renderer`, `RenderBackend`, dan `RenderTarget` sehingga backend GPU atau software fallback terisolasi di balik abstraksi.
