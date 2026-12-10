# plugin-api

Status: planned

## Tanggung Jawab
Mendefinisikan kontrak API stabil, manifest, versi ABI, dan batas keamanan bagi plugin eksternal (efek, transisi, codec, generator AI, dan ekstensi alur kerja) untuk target arsitektur tingkat 5.

## Rencana Sub-Modul
- `traits`: definisi trait inti plugin (`Plugin`, `EffectPlugin`, `CodecPlugin`, `ExporterPlugin`).
- `manifest`: skema metadata plugin, deklarasi kemampuan (capabilities), dan versi kompatibilitas.
- `abi`: protokol pertukaran data stabil lintas batas dinamis (FFI/WASM).
- `host`: layanan host yang diekspos secara terkendali ke plugin (logging, parameter UI, akses aset).
- `sandbox`: isolasi eksekusi, batas sumber daya, dan izin akses plugin.

## Batas Dependensi & Trait
- Bergantung pada: `capcut-core` saja (minimal, stabil, tanpa UI).
- Kontrak batas: seluruh integrasi plugin wajib melalui trait publik dan tipe POD/DTO berversi agar perubahan internal aplikasi tidak mematahkan plugin pihak ketiga.
