# media

Status: planned

## Tanggung Jawab
Menyediakan lapisan abstraksi ingest, probing metadata, demuxing, decoding frame video/audio, pembuatan proxy, dan cache thumbnail dari berbagai kontainer dan codec media.

## Rencana Sub-Modul
- `probe`: inspeksi resolusi, FPS, color space, durasi, dan stream audio/video.
- `demux`: pembacaan paket terkompresi dari kontainer (MP4, MKV, MOV, WebM).
- `decode`: decoding frame software/hardware (NVDEC, MediaFoundation, VideoToolbox, VA-API).
- `proxy`: generasi file proxy ringan untuk scrubbing mulus pada proyek berat.
- `thumbnail`: ekstraksi dan caching filmstrip thumbnail untuk timeline dan pustaka media.

## Batas Dependensi & Trait
- Bergantung pada: `capcut-core`.
- Kontrak batas: trait `MediaProbe`, `VideoDecoder`, `AudioDecoder`, dan `FrameCache` agar backend konkret (mis. FFmpeg atau codec native OS) dapat diganti tanpa mengubah crate konsumen.
