//! CapCut 10.0 `Audio` tab Music & Sound Effects catalogs, `Seed Audio` generator
//! models, generated history items, and Copyright audit helpers.

use capcut_core::editor::AudioTreeChild;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AudioLibraryKind {
    Music,
    SoundEffect,
}

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AudioLibraryTrackSpec {
    pub id: &'static str,
    pub title: &'static str,
    pub artist: &'static str,
    pub duration_secs: f64,
    pub duration_label: &'static str,
    pub kind: AudioLibraryKind,
    pub categories: &'static [AudioTreeChild],
    pub pro: bool,
    pub commercial_free: bool,
    pub art_rgb: [u8; 3],
    pub accent_rgb: [u8; 3],
    pub base_freq_hz: f32,
    pub tempo_bpm: u16,
}

pub const MUSIC_TRACK_CATALOG: &[AudioLibraryTrackSpec] = &[
    AudioLibraryTrackSpec {
        id: "mus_vibrant_horizons",
        title: "Vibrant Horizons",
        artist: "Gummy MusicLab",
        duration_secs: 107.0,
        duration_label: "01:47",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicVlog, AudioTreeChild::MusicTravel],
        pro: false,
        commercial_free: true,
        art_rgb: [46, 108, 164],
        accent_rgb: [242, 184, 72],
        base_freq_hz: 261.63,
        tempo_bpm: 112,
    },
    AudioLibraryTrackSpec {
        id: "mus_positive_campaign",
        title: "Positive Campaign",
        artist: "AudioSphere",
        duration_secs: 110.0,
        duration_label: "01:50",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicVlog, AudioTreeChild::MusicTravel, AudioTreeChild::MusicMarketing],
        pro: true,
        commercial_free: false,
        art_rgb: [192, 92, 128],
        accent_rgb: [92, 210, 224],
        base_freq_hz: 293.66,
        tempo_bpm: 118,
    },
    AudioLibraryTrackSpec {
        id: "mus_cool_ambient_lounge",
        title: "Cool Ambient Lounge",
        artist: "EcoTech",
        duration_secs: 106.0,
        duration_label: "01:46",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicVlog, AudioTreeChild::MusicTravel, AudioTreeChild::MusicBeauty],
        pro: false,
        commercial_free: true,
        art_rgb: [64, 52, 84],
        accent_rgb: [174, 134, 232],
        base_freq_hz: 220.00,
        tempo_bpm: 94,
    },
    AudioLibraryTrackSpec {
        id: "mus_wonderful_gamelan",
        title: "Wonderful Gamelan",
        artist: "FASSounds",
        duration_secs: 139.0,
        duration_label: "02:19",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicVlog, AudioTreeChild::MusicAsianMusic],
        pro: false,
        commercial_free: true,
        art_rgb: [48, 122, 108],
        accent_rgb: [232, 198, 92],
        base_freq_hz: 329.63,
        tempo_bpm: 102,
    },
    AudioLibraryTrackSpec {
        id: "mus_promotion",
        title: "Promotion",
        artist: "soundbay",
        duration_secs: 146.0,
        duration_label: "02:26",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicVlog, AudioTreeChild::MusicMarketing],
        pro: true,
        commercial_free: true,
        art_rgb: [28, 30, 38],
        accent_rgb: [96, 108, 255],
        base_freq_hz: 349.23,
        tempo_bpm: 124,
    },
    AudioLibraryTrackSpec {
        id: "mus_kids_happy",
        title: "Kids Happy",
        artist: "SoundForYou",
        duration_secs: 118.0,
        duration_label: "01:58",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicMarketing, AudioTreeChild::MusicCute, AudioTreeChild::MusicBirthday],
        pro: false,
        commercial_free: true,
        art_rgb: [212, 118, 64],
        accent_rgb: [255, 222, 84],
        base_freq_hz: 392.00,
        tempo_bpm: 128,
    },
    AudioLibraryTrackSpec {
        id: "mus_cooking_music",
        title: "Cooking Music",
        artist: "Cassiopeia",
        duration_secs: 80.0,
        duration_label: "01:20",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicMarketing, AudioTreeChild::MusicCute],
        pro: false,
        commercial_free: true,
        art_rgb: [158, 72, 48],
        accent_rgb: [248, 198, 112],
        base_freq_hz: 293.66,
        tempo_bpm: 116,
    },
    AudioLibraryTrackSpec {
        id: "mus_funny_dog",
        title: "Funny Dog",
        artist: "EcoTech",
        duration_secs: 26.0,
        duration_label: "00:26",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicCute],
        pro: false,
        commercial_free: true,
        art_rgb: [72, 138, 102],
        accent_rgb: [242, 232, 140],
        base_freq_hz: 440.00,
        tempo_bpm: 132,
    },
    AudioLibraryTrackSpec {
        id: "mus_inner_static_field",
        title: "Inner Static Field",
        artist: "Posh Puma",
        duration_secs: 214.0,
        duration_label: "03:34",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicDreamy, AudioTreeChild::MusicPeace, AudioTreeChild::MusicHealing],
        pro: false,
        commercial_free: true,
        art_rgb: [112, 92, 76],
        accent_rgb: [245, 224, 184],
        base_freq_hz: 196.00,
        tempo_bpm: 78,
    },
    AudioLibraryTrackSpec {
        id: "mus_horizon_glimmer",
        title: "Horizon Glimmer",
        artist: "Gummy MusicLab",
        duration_secs: 92.0,
        duration_label: "01:32",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicTravel, AudioTreeChild::MusicBeauty],
        pro: false,
        commercial_free: true,
        art_rgb: [24, 28, 36],
        accent_rgb: [104, 198, 255],
        base_freq_hz: 246.94,
        tempo_bpm: 108,
    },
    AudioLibraryTrackSpec {
        id: "mus_fitness_pulse",
        title: "Power Drive",
        artist: "PulseLab",
        duration_secs: 132.0,
        duration_label: "02:12",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicFitness, AudioTreeChild::MusicParty, AudioTreeChild::MusicRock],
        pro: true,
        commercial_free: false,
        art_rgb: [188, 44, 58],
        accent_rgb: [255, 168, 52],
        base_freq_hz: 164.81,
        tempo_bpm: 138,
    },
    AudioLibraryTrackSpec {
        id: "mus_gloomy_phonk_bell",
        title: "Gloomy Phonk Bell",
        artist: "Hyper Force Music",
        duration_secs: 96.0,
        duration_label: "01:36",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicPhonk, AudioTreeChild::MusicEdm, AudioTreeChild::MusicHipHop],
        pro: true,
        commercial_free: false,
        art_rgb: [36, 26, 62],
        accent_rgb: [192, 64, 255],
        base_freq_hz: 146.83,
        tempo_bpm: 142,
    },
    AudioLibraryTrackSpec {
        id: "mus_club_reggaeton",
        title: "Club Lights & Reggaeton",
        artist: "Hyperstring",
        duration_secs: 129.0,
        duration_label: "02:09",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicReggaeton, AudioTreeChild::MusicDisco, AudioTreeChild::MusicAfrobeats],
        pro: false,
        commercial_free: true,
        art_rgb: [44, 112, 82],
        accent_rgb: [248, 224, 72],
        base_freq_hz: 220.00,
        tempo_bpm: 98,
    },
    AudioLibraryTrackSpec {
        id: "mus_retro_funk",
        title: "Retro Funk1095",
        artist: "RockEagle",
        duration_secs: 80.0,
        duration_label: "01:20",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicFunk, AudioTreeChild::MusicDisco, AudioTreeChild::MusicParty],
        pro: true,
        commercial_free: true,
        art_rgb: [148, 52, 168],
        accent_rgb: [72, 232, 212],
        base_freq_hz: 277.18,
        tempo_bpm: 114,
    },
    AudioLibraryTrackSpec {
        id: "mus_sorrow_strings",
        title: "Autumn Rain Lament",
        artist: "ChamberOne",
        duration_secs: 165.0,
        duration_label: "02:45",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicSorrow, AudioTreeChild::MusicRomantic, AudioTreeChild::MusicClassical],
        pro: false,
        commercial_free: true,
        art_rgb: [48, 58, 76],
        accent_rgb: [152, 178, 212],
        base_freq_hz: 207.65,
        tempo_bpm: 72,
    },
    AudioLibraryTrackSpec {
        id: "mus_epic_cinematic",
        title: "Epic Cinematic Inspiration722",
        artist: "Audio Infinity",
        duration_secs: 153.0,
        duration_label: "02:33",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicEpic, AudioTreeChild::MusicClassical],
        pro: false,
        commercial_free: true,
        art_rgb: [164, 54, 42],
        accent_rgb: [255, 206, 84],
        base_freq_hz: 130.81,
        tempo_bpm: 96,
    },
    AudioLibraryTrackSpec {
        id: "mus_cute_piano",
        title: "Cute Piano",
        artist: "KWmusic",
        duration_secs: 101.0,
        duration_label: "01:41",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicPiano, AudioTreeChild::MusicJazz],
        pro: false,
        commercial_free: true,
        art_rgb: [192, 168, 128],
        accent_rgb: [255, 248, 232],
        base_freq_hz: 261.63,
        tempo_bpm: 106,
    },
    AudioLibraryTrackSpec {
        id: "mus_lofi_healing",
        title: "80s Ambient LoFi",
        artist: "Crypt of Insomnia",
        duration_secs: 151.0,
        duration_label: "02:31",
        kind: AudioLibraryKind::Music,
        categories: &[AudioTreeChild::MusicHealing, AudioTreeChild::MusicDreamy, AudioTreeChild::MusicJazz],
        pro: false,
        commercial_free: true,
        art_rgb: [148, 96, 138],
        accent_rgb: [248, 198, 224],
        base_freq_hz: 220.00,
        tempo_bpm: 84,
    },
];

pub const SOUND_EFFECT_CATALOG: &[AudioLibraryTrackSpec] = &[
    AudioLibraryTrackSpec {
        id: "sfx_explosion",
        title: "Explosion",
        artist: "Official Sound Studio",
        duration_secs: 3.0,
        duration_label: "00:03",
        kind: AudioLibraryKind::SoundEffect,
        categories: &[AudioTreeChild::SfxTrending, AudioTreeChild::SfxGaming],
        pro: false,
        commercial_free: true,
        art_rgb: [46, 46, 52],
        accent_rgb: [255, 134, 48],
        base_freq_hz: 82.41,
        tempo_bpm: 120,
    },
    AudioLibraryTrackSpec {
        id: "sfx_ding",
        title: "Ding",
        artist: "Official Sound Studio",
        duration_secs: 2.0,
        duration_label: "00:02",
        kind: AudioLibraryKind::SoundEffect,
        categories: &[AudioTreeChild::SfxTrending, AudioTreeChild::SfxDing, AudioTreeChild::SfxCartoon],
        pro: false,
        commercial_free: true,
        art_rgb: [46, 46, 52],
        accent_rgb: [0, 193, 205],
        base_freq_hz: 1046.50,
        tempo_bpm: 120,
    },
    AudioLibraryTrackSpec {
        id: "sfx_wow",
        title: "Wow",
        artist: "Official Sound Studio",
        duration_secs: 1.5,
        duration_label: "00:01",
        kind: AudioLibraryKind::SoundEffect,
        categories: &[AudioTreeChild::SfxTrending, AudioTreeChild::SfxVarietyShow, AudioTreeChild::SfxComedy],
        pro: false,
        commercial_free: true,
        art_rgb: [46, 46, 52],
        accent_rgb: [248, 206, 72],
        base_freq_hz: 523.25,
        tempo_bpm: 120,
    },
    AudioLibraryTrackSpec {
        id: "sfx_ui_prompt",
        title: "UI Prompt",
        artist: "Spark Studio",
        duration_secs: 3.0,
        duration_label: "00:03",
        kind: AudioLibraryKind::SoundEffect,
        categories: &[AudioTreeChild::SfxSwooshes, AudioTreeChild::SfxDing, AudioTreeChild::SfxMachines],
        pro: true,
        commercial_free: false,
        art_rgb: [46, 46, 52],
        accent_rgb: [134, 152, 255],
        base_freq_hz: 880.00,
        tempo_bpm: 120,
    },
    AudioLibraryTrackSpec {
        id: "sfx_mouse_click",
        title: "Mouse click 1",
        artist: "Hertz Box Music",
        duration_secs: 1.0,
        duration_label: "00:01",
        kind: AudioLibraryKind::SoundEffect,
        categories: &[AudioTreeChild::SfxSwooshes, AudioTreeChild::SfxVlog, AudioTreeChild::SfxMachines],
        pro: false,
        commercial_free: true,
        art_rgb: [46, 46, 52],
        accent_rgb: [184, 192, 204],
        base_freq_hz: 1318.51,
        tempo_bpm: 120,
    },
    AudioLibraryTrackSpec {
        id: "sfx_swish_whoosh",
        title: "swish_whoosh (large)",
        artist: "satak",
        duration_secs: 1.2,
        duration_label: "00:01",
        kind: AudioLibraryKind::SoundEffect,
        categories: &[AudioTreeChild::SfxSwooshes, AudioTreeChild::SfxVlog],
        pro: false,
        commercial_free: true,
        art_rgb: [46, 46, 52],
        accent_rgb: [96, 224, 240],
        base_freq_hz: 329.63,
        tempo_bpm: 120,
    },
    AudioLibraryTrackSpec {
        id: "sfx_magic_reveal",
        title: "Magic reveal",
        artist: "Official Sound Studio",
        duration_secs: 2.0,
        duration_label: "00:02",
        kind: AudioLibraryKind::SoundEffect,
        categories: &[AudioTreeChild::SfxVarietyShow, AudioTreeChild::SfxAsmr, AudioTreeChild::SfxCartoon],
        pro: false,
        commercial_free: true,
        art_rgb: [46, 46, 52],
        accent_rgb: [232, 168, 255],
        base_freq_hz: 783.99,
        tempo_bpm: 120,
    },
    AudioLibraryTrackSpec {
        id: "sfx_audience_applause",
        title: "Audience applause6",
        artist: "Hertz Box Music",
        duration_secs: 15.0,
        duration_label: "00:15",
        kind: AudioLibraryKind::SoundEffect,
        categories: &[AudioTreeChild::SfxCheers, AudioTreeChild::SfxCity],
        pro: true,
        commercial_free: true,
        art_rgb: [46, 46, 52],
        accent_rgb: [255, 198, 92],
        base_freq_hz: 440.00,
        tempo_bpm: 120,
    },
    AudioLibraryTrackSpec {
        id: "sfx_funny_laughter",
        title: "Funny Laughter 1",
        artist: "Hertz Box Music",
        duration_secs: 4.0,
        duration_label: "00:04",
        kind: AudioLibraryKind::SoundEffect,
        categories: &[AudioTreeChild::SfxFunny, AudioTreeChild::SfxComedy],
        pro: true,
        commercial_free: false,
        art_rgb: [46, 46, 52],
        accent_rgb: [248, 224, 96],
        base_freq_hz: 587.33,
        tempo_bpm: 120,
    },
    AudioLibraryTrackSpec {
        id: "sfx_thunder_short",
        title: "Thunder (short)",
        artist: "Official Sound Studio",
        duration_secs: 3.0,
        duration_label: "00:03",
        kind: AudioLibraryKind::SoundEffect,
        categories: &[AudioTreeChild::SfxAmbience, AudioTreeChild::SfxTense],
        pro: false,
        commercial_free: true,
        art_rgb: [46, 46, 52],
        accent_rgb: [120, 146, 184],
        base_freq_hz: 98.00,
        tempo_bpm: 90,
    },
    AudioLibraryTrackSpec {
        id: "sfx_waves_long",
        title: "Waves (long)",
        artist: "Official Sound Studio",
        duration_secs: 12.0,
        duration_label: "00:12",
        kind: AudioLibraryKind::SoundEffect,
        categories: &[AudioTreeChild::SfxAmbience, AudioTreeChild::SfxAsmr],
        pro: false,
        commercial_free: true,
        art_rgb: [46, 46, 52],
        accent_rgb: [84, 188, 232],
        base_freq_hz: 196.00,
        tempo_bpm: 76,
    },
    AudioLibraryTrackSpec {
        id: "sfx_bass_drum",
        title: "bass drum29",
        artist: "Studio Foley",
        duration_secs: 4.0,
        duration_label: "00:04",
        kind: AudioLibraryKind::SoundEffect,
        categories: &[AudioTreeChild::SfxStings, AudioTreeChild::SfxTense],
        pro: true,
        commercial_free: true,
        art_rgb: [46, 46, 52],
        accent_rgb: [224, 88, 88],
        base_freq_hz: 65.41,
        tempo_bpm: 110,
    },
    AudioLibraryTrackSpec {
        id: "sfx_gong",
        title: "gong58",
        artist: "Studio Foley",
        duration_secs: 6.0,
        duration_label: "00:06",
        kind: AudioLibraryKind::SoundEffect,
        categories: &[AudioTreeChild::SfxStings],
        pro: true,
        commercial_free: false,
        art_rgb: [46, 46, 52],
        accent_rgb: [232, 198, 72],
        base_freq_hz: 174.61,
        tempo_bpm: 80,
    },
];

#[must_use]
pub fn find_audio_track(id: &str) -> Option<&'static AudioLibraryTrackSpec> {
    MUSIC_TRACK_CATALOG
        .iter()
        .chain(SOUND_EFFECT_CATALOG.iter())
        .find(|t| t.id == id)
}

#[must_use]
pub fn filter_audio_catalog(
    kind: AudioLibraryKind,
    category: Option<AudioTreeChild>,
    query: &str,
    commercial_only: bool,
) -> Vec<&'static AudioLibraryTrackSpec> {
    let q = query.trim().to_ascii_lowercase();
    let list = match kind {
        AudioLibraryKind::Music => MUSIC_TRACK_CATALOG,
        AudioLibraryKind::SoundEffect => SOUND_EFFECT_CATALOG,
    };
    let mut matches: Vec<&'static AudioLibraryTrackSpec> = list
        .iter()
        .filter(|t| {
            let cat_ok = if !q.is_empty() {
                true
            } else {
                category.is_none_or(|c| t.categories.contains(&c))
            };
            let com_ok = !commercial_only || t.commercial_free;
            let q_ok = q.is_empty()
                || t.title.to_ascii_lowercase().contains(&q)
                || t.artist.to_ascii_lowercase().contains(&q);
            cat_ok && com_ok && q_ok
        })
        .collect();
    if matches.is_empty() && q.is_empty() && category.is_some() {
        matches = list
            .iter()
            .filter(|t| !commercial_only || t.commercial_free)
            .take(4)
            .collect();
    }
    matches
}

/// CapCut 10.0 `Audio > Generate > Audio generator` model options (`f_022.png`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SeedAudioModel {
    SeedAudio1_0,
    #[default]
    SeedAudio1_5,
}

impl SeedAudioModel {
    pub const ALL: [Self; 2] = [Self::SeedAudio1_0, Self::SeedAudio1_5];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::SeedAudio1_0 => "Seed Audio 1.0",
            Self::SeedAudio1_5 => "Seed Audio 1.5",
        }
    }

    #[must_use]
    pub const fn description(self) -> &'static str {
        match self {
            Self::SeedAudio1_0 => "Generates dialogue, sound effects, and music in one go",
            Self::SeedAudio1_5 => "Video-matched audio, separate editable tracks, and precise timing control",
        }
    }

    #[must_use]
    pub const fn credit_cost(self) -> u32 {
        match self {
            Self::SeedAudio1_0 => 10,
            Self::SeedAudio1_5 => 15,
        }
    }
}

pub const SEED_AUDIO_SHOWCASE_PROMPTS: &[&str] = &[
    "Empty subway platform at night, tense synth music building slowly. @Man 1 (cold, serious): \"You're 43 seconds late.\"",
    "Warm sunlit morning acoustic guitar vlog loop with gentle finger snaps and upbeat tempo.",
    "Dramatic orchestral brass riser leading into crisp sub bass impact hit for promo trailer.",
];

/// Generated AI audio item recorded inside `Audio > Generate > Audio generator > History`.
#[derive(Debug, Clone, PartialEq)]
pub struct GeneratedAudioEntry {
    pub id: String,
    pub prompt: String,
    pub title: String,
    pub model: SeedAudioModel,
    pub reference_video: bool,
    pub duration_secs: f64,
    pub wav_path: String,
    pub created_label: String,
}

/// Summary produced by `Audio > Copyright > Check`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AudioCopyrightOutcome {
    NoSoundOnTimeline,
    Passed { checked_clips: usize },
    IssuesFound { flagged_titles: Vec<String> },
}
