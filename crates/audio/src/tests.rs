use crate::*;

#[test]
fn waveform_peak_folder_matches_capcut_2100hz_wavedatav2_and_handles_split_reads() {
    // 3 consecutive 21-frame blocks (63 frames = 252 bytes) with distinct L/R peaks:
    // block 0: R = -16384 (0.50), block 1: L = +8192 (0.25), block 2: R = +24576 (0.75).
    let mut pcm = Vec::with_capacity(63 * 4);
    for _ in 0..21 {
        pcm.extend_from_slice(&0_i16.to_le_bytes());
        pcm.extend_from_slice(&(-16_384_i16).to_le_bytes());
    }
    for _ in 0..21 {
        pcm.extend_from_slice(&8_192_i16.to_le_bytes());
        pcm.extend_from_slice(&0_i16.to_le_bytes());
    }
    for _ in 0..21 {
        pcm.extend_from_slice(&1_000_i16.to_le_bytes());
        pcm.extend_from_slice(&24_576_i16.to_le_bytes());
    }
    // Feed through arbitrary unaligned 7-byte read chunks to test streaming tail reassembly.
    let mut folder = WaveformPeakFolder::new();
    for chunk in pcm.chunks(7) {
        folder.push_bytes(chunk);
    }
    let peaks = folder.finish(MAX_WAVEFORM_PEAKS);
    assert_eq!(peaks.len(), 3);
    assert!((peaks[0] - 0.50).abs() < 1e-4);
    assert!((peaks[1] - 0.25).abs() < 1e-4);
    assert!((peaks[2] - 0.75).abs() < 1e-4);

    // Downsampling when exceeding cap preserves peak maxima across pairs.
    let mut capped = WaveformPeakFolder::new();
    capped.push_bytes(&pcm);
    let folded = capped.finish(2);
    assert_eq!(folded.len(), 2);
    assert!((folded[0] - 0.50).abs() < 1e-4);
    assert!((folded[1] - 0.75).abs() < 1e-4);
}


#[test]
fn stereo_pcm_levels_map_silence_and_full_scale_cleanly() {
    let silent = vec![0u8; 64];
    assert_eq!(pcm16_stereo_levels(&silent), [0.0, 0.0]);

    let mut loud = Vec::with_capacity(64);
    for _ in 0..16 {
        loud.extend_from_slice(&i16::MAX.to_le_bytes());
        loud.extend_from_slice(&0i16.to_le_bytes());
    }
    let [l, r] = pcm16_stereo_levels(&loud);
    // CapCut `VECreator.dll` `0x9449701` `dBToRatio(0.0 dBFS) == 0.85` (red overload starts at 0 dB).
    assert!((l - 0.85).abs() < 0.01, "expected ~0.85 at 0 dBFS, got {l}");
    assert_eq!(r, 0.0);

    // Verify CapCut `ClimiterV2`-style 5ms lookahead limiter:
    // 1. At `0.0 dB` (`gain = 1.0`) moderate audio passes transparently without clipping.
    // 2. At `+20.0 dB` (`gain = 10.0`) a 440 Hz sine wave stays clean & loud (`> 27_000`) with
    //    ZERO samples hitting hard digital `i16::MAX` / `i16::MIN` clipping (no "gember").
    // 3. Muting (`gain = 0.0`) ramps smoothly to exact silence.
    let sample_rate = 44_100_u32;
    let frames = 2_205_usize; // 50 ms
    let make_sine = |amp: f32| -> Vec<u8> {
        let mut buf = Vec::with_capacity(frames * 4);
        for i in 0..frames {
            let t = (i as f32) / (sample_rate as f32);
            let s = ((2.0 * std::f32::consts::PI * 440.0 * t).sin() * amp * 32767.0).round() as i16;
            buf.extend_from_slice(&s.to_le_bytes());
            buf.extend_from_slice(&s.to_le_bytes());
        }
        buf
    };

    let mut limiter = AudioMasterLimiter::new(sample_rate, 1.0);
    let mut unity = make_sine(0.5);
    limiter.process_stereo_pcm16(&mut unity, 1.0);
    let unity_peak = unity
        .chunks_exact(2)
        .skip(600)
        .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs())
        .max()
        .unwrap_or(0);
    assert!(unity_peak >= 16_000 && unity_peak <= 16_600);

    let mut boosted = make_sine(0.5);
    limiter.process_stereo_pcm16(&mut boosted, 10.0);
    // Process a second 50ms chunk at steady +20 dB so the 10ms gain slew has settled.
    let mut boosted2 = make_sine(0.5);
    limiter.process_stereo_pcm16(&mut boosted2, 10.0);
    let max_boosted = boosted2
        .chunks_exact(2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs())
        .max()
        .unwrap_or(0);
    let hard_clipped = boosted2
        .chunks_exact(2)
        .filter(|c| {
            let s = i16::from_le_bytes([c[0], c[1]]);
            s == i16::MAX || s == i16::MIN
        })
        .count();
    assert_eq!(hard_clipped, 0, "lookahead limiter must prevent hard digital clipping");
    assert!(
        max_boosted >= 27_000 && max_boosted <= 31_500,
        "unexpected limited peak: {max_boosted}"
    );

    // Smooth decay to silence when muted (`gain = 0.0`).
    let mut muted = make_sine(0.5);
    limiter.process_stereo_pcm16(&mut muted, 0.0);
    let mut muted2 = make_sine(0.5);
    limiter.process_stereo_pcm16(&mut muted2, 0.0);
    let tail_peak = muted2
        .chunks_exact(2)
        .skip((frames - 200) * 2)
        .map(|c| i16::from_le_bytes([c[0], c[1]]).unsigned_abs())
        .max()
        .unwrap_or(u16::MAX);
    assert!(tail_peak <= 20, "muted tail should decay cleanly to silence, got {tail_peak}");
}


#[test]
fn capcut_db_to_ratio_and_multitrack_audio_mixing_match_rea() {
    // Exact piecewise checks against CapCut `AudioIndicatorIcon.qml` (`VECreator.dll` `0x9449701`):
    assert_eq!(capcut_db_to_meter_ratio(-90.0), 0.0);
    // Single clip typical peak (-5.6 dB -> ~0.66 = green only, below 0.70 orange threshold).
    let single_ratio = capcut_db_to_meter_ratio(-5.6);
    assert!(single_ratio > 0.63 && single_ratio < 0.68, "single={single_ratio}");
    // Overlapping dual-track peak (-3.5 dB -> ~0.73 = orange lit, below 0.85 red threshold).
    let dual_ratio = capcut_db_to_meter_ratio(-3.5);
    assert!(dual_ratio >= 0.70 && dual_ratio < 0.85, "dual={dual_ratio}");
    // Piecewise breakpoint at 0.0 dBFS == 0.85, +6.0 dBFS == 1.0.
    assert!((capcut_db_to_meter_ratio(0.0) - 0.85).abs() < 1e-4);
    assert!((capcut_db_to_meter_ratio(6.0) - 1.0).abs() < 1e-4);
    assert!((capcut_db_to_meter_ratio(12.0) - 1.0).abs() < 1e-4);
    // Exact inverse round-trip for `AudioIndicatorPanel.qml` scale ticks (`6, 0, -6, -12, -20, -30, -50, -∞`).
    assert!(capcut_meter_ratio_to_db(0.0) < -100.0);
    for db in [6.0_f64, 3.0, 0.0, -6.0, -12.0, -20.0, -30.0, -50.0] {
        let ratio = capcut_db_to_meter_ratio(db);
        let back = capcut_meter_ratio_to_db(ratio);
        assert!((back - db).abs() < 0.05, "roundtrip failed for {db} dB -> {ratio} -> {back}");
    }

    // Sample-exact overlap computation across a 1024-frame mixer chunk.
    assert_eq!(compute_chunk_overlap(0, 1024, 2000, 5000), None);
    assert_eq!(compute_chunk_overlap(1500, 1024, 2000, 5000), Some((500, 1024)));
    assert_eq!(compute_chunk_overlap(4800, 1024, 2000, 5000), Some((0, 200)));

    // Sum two simultaneous 440 Hz + 660 Hz tracks at amplitude 0.55 each:
    // Single track peaks at 0.55 (-5.2 dBFS -> green < 0.70);
    // Both tracks summed peak > 1.0 (+0.8 dBFS -> orange/red >= 0.85), while the lookahead
    // master limiter emits loud, clean PCM16 with ZERO hard `i16::MAX` / `i16::MIN` clipping.
    let sample_rate = 44_100_u32;
    let frames = 2_048_usize;
    let make_track = |freq: f32, amp: f32| -> Vec<(i16, i16)> {
        (0..frames)
            .map(|i| {
                let t = (i as f32) / (sample_rate as f32);
                let s = ((2.0 * std::f32::consts::PI * freq * t).sin() * amp * 32767.0).round() as i16;
                (s, s)
            })
            .collect()
    };
    let track_a = make_track(440.0, 0.50);
    let track_b = make_track(660.0, 0.50);

    let mut single_l = vec![0.0_f32; frames];
    let mut single_r = vec![0.0_f32; frames];
    let mut gain_a = 1.0_f32;
    let mut fade_a = 0_usize;
    mix_stereo_frames_into_bus(&track_a, 0, &mut single_l, &mut single_r, &mut gain_a, 1.0, 1.0, &mut fade_a, 64);
    let [s_l, _] = stereo_f32_peak_levels(&single_l, &single_r);
    assert!(s_l > 0.60 && s_l < 0.69, "single track should stay in green band, got {s_l}");

    let mut mix_l = single_l.clone();
    let mut mix_r = single_r.clone();
    let mut gain_b = 1.0_f32;
    let mut fade_b = 0_usize;
    mix_stereo_frames_into_bus(&track_b, 0, &mut mix_l, &mut mix_r, &mut gain_b, 1.0, 1.0, &mut fade_b, 64);
    let [m_l, _] = stereo_f32_peak_levels(&mix_l, &mix_r);
    assert!(m_l >= 0.78, "summed dual track should climb into orange/red band, got {m_l}");

    let mut limiter = AudioMasterLimiter::new(sample_rate, 1.0);
    let mut out_pcm = vec![0u8; frames * 4];
    limiter.process_stereo_f32_to_pcm16(&mix_l, &mix_r, &mut out_pcm);
    let hard_clipped = out_pcm
        .chunks_exact(2)
        .filter(|c| {
            let s = i16::from_le_bytes([c[0], c[1]]);
            s == i16::MAX || s == i16::MIN
        })
        .count();
    assert_eq!(hard_clipped, 0, "multi-track limiter must prevent hard digital clipping");
}

