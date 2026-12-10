# audio

Status: planned

## Tanggung Jawab
Menangani pencampuran (mixing) multi-track audio, resampling, pemrosesan DSP, ekstraksi data waveform, dan output playback real-time dengan sinkronisasi akurat terhadap timeline.

## Rencana Sub-Modul
- `mixer`: penggabungan multi-track dengan gain, pan, fade-in/out, ducking, dan metering LUFS/peak.
- `resample`: konversi sample rate dan layout channel tanpa artefak klik.
- `dsp`: efek audio dasar (EQ, compressor, noise reduction, limiter).
- `waveform`: agregasi puncak amplitudo multi-level untuk tampilan waveform di timeline.
- `playback`: buffer lock-free dan abstraksi keluaran perangkat audio sistem.

## Batas Dependensi & Trait
- Bergantung pada: `capcut-core`, `timeline`, `media` (melalui trait decoder audio).
- Kontrak batas: trait `AudioEngine`, `AudioSink`, dan `AudioEffect` agar backend perangkat OS (WASAPI/CoreAudio/ALSA) dan DSP plugin tetap terpisah.
