/// Project configuration details rendered in the `Details` inspector (`ProjectConfigView.qml`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProjectDetails {
    pub name: String,
    pub projects_root: String,
    pub imported_media: String,
    pub arrange_layers: bool,
    pub proxy_enabled: bool,
    pub aspect_ratio: String,
    pub resolution: String,
    pub frame_rate: String,
    pub color_space: String,
}

impl ProjectDetails {
    /// Creates a new default project matching CapCut's auto-generated `MMDD` draft metadata.
    #[must_use]
    pub fn new_draft(name: impl Into<String>, projects_root: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            projects_root: projects_root.into(),
            imported_media: "Stay in original location".to_owned(),
            arrange_layers: true,
            proxy_enabled: false,
            aspect_ratio: "Original".to_owned(),
            resolution: "Adapted".to_owned(),
            frame_rate: "30.00fps".to_owned(),
            color_space: "Rec.709 SDR".to_owned(),
        }
    }

    /// Full draft folder path shown in the `Path:` row of `Details`.
    #[must_use]
    pub fn full_path(&self) -> String {
        let root = self.projects_root.trim_end_matches(['/', '\\']);
        format!("{root}/{}", self.name)
    }

    /// Explicit composition canvas dimensions `(width, height)` for a non-Original CapCut
    /// `RatioSelectMenu.qml` aspect ratio preset (`None` for `"Original"` / `"Adapted"` / `"Custom"`).
    #[must_use]
    pub fn aspect_ratio_dimensions(&self) -> Option<(u32, u32)> {
        match self.aspect_ratio.as_str() {
            "16:9" => Some((1920, 1080)),
            "4:3" => Some((1440, 1080)),
            "2.35:1" => Some((1920, 818)),
            "2:1" => Some((1920, 960)),
            "1.85:1" => Some((1920, 1038)),
            "9:16" => Some((1080, 1920)),
            "3:4" => Some((1080, 1440)),
            "5.8-inch" => Some((1124, 2436)),
            "1:1" => Some((1080, 1080)),
            _ => None,
        }
    }

    #[must_use]
    pub const fn arrange_layers_label(&self) -> &'static str {
        if self.arrange_layers {
            "Turned on"
        } else {
            "Turned off"
        }
    }

    #[must_use]
    pub const fn proxy_label(&self) -> &'static str {
        if self.proxy_enabled {
            "Turned on"
        } else {
            "Turned off"
        }
    }
}

/// Kind of imported local media asset.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum MediaAssetKind {
    Video,
    Photo,
    Audio,
}

impl MediaAssetKind {
    /// Classifies a media file by its lowercase extension (without leading dot).
    #[must_use]
    pub fn from_extension(ext: &str) -> Self {
        match ext.to_ascii_lowercase().as_str() {
            "png" | "jpg" | "jpeg" | "webp" | "bmp" | "gif" | "tif" | "tiff" => Self::Photo,
            "mp3" | "wav" | "aac" | "flac" | "m4a" | "ogg" | "wma" => Self::Audio,
            _ => Self::Video,
        }
    }

    /// CapCut Player header label when previewing a selected item from the Media bin.
    #[must_use]
    pub const fn preview_header_label(self) -> &'static str {
        match self {
            Self::Video => "Previewing — video",
            Self::Photo => "Previewing — photo",
            Self::Audio => "Previewing — audio",
        }
    }
}

/// Metadata for an imported local media item displayed in the Media bin & Player preview.
#[derive(Debug, Clone, PartialEq)]
pub struct ImportedMediaAsset {
    pub id: u64,
    pub path: String,
    pub file_name: String,
    pub kind: MediaAssetKind,
    pub duration_secs: f64,
    pub width: u32,
    pub height: u32,
    pub fps: f32,
}

impl ImportedMediaAsset {
    /// Formats duration as CapCut's card badge (`MM:SS`, or `H:MM:SS` if >= 1 hour).
    #[must_use]
    pub fn format_card_duration(&self) -> String {
        let total = self.duration_secs.max(0.0).round() as u64;
        let hrs = total / 3600;
        let mins = (total % 3600) / 60;
        let secs = total % 60;
        if hrs > 0 {
            format!("{hrs}:{mins:02}:{secs:02}")
        } else {
            format!("{mins:02}:{secs:02}")
        }
    }

    /// Formats a timestamp as CapCut's `HH:MM:SS:FF` player timecode.
    #[must_use]
    pub fn format_timecode(secs: f64, fps: f32) -> String {
        let rate = if fps.is_finite() && fps >= 1.0 {
            fps.round() as u64
        } else {
            30
        };
        let total_frames = (secs.max(0.0) * (rate as f64)).floor() as u64;
        let frames = total_frames % rate;
        let total_secs = total_frames / rate;
        let hrs = total_secs / 3600;
        let mins = (total_secs % 3600) / 60;
        let s = total_secs % 60;
        format!("{hrs:02}:{mins:02}:{s:02}:{frames:02}")
    }
}

/// Video clip spatial transform properties (`SegmentTransformView.qml`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct VideoTransform {
    pub scale_x: f32,
    pub scale_y: f32,
    pub uniform_scale: bool,
    pub pos_x: f32,
    pub pos_y: f32,
    pub rotate_deg: f32,
}

impl Default for VideoTransform {
    fn default() -> Self {
        Self {
            scale_x: 100.0,
            scale_y: 100.0,
            uniform_scale: true,
            pos_x: 0.0,
            pos_y: 0.0,
            rotate_deg: 0.0,
        }
    }
}

impl VideoTransform {
    /// Restores default identity transform (`100%`, `0`, `0`, `0.00°`).
    pub fn reset(&mut self) {
        *self = Self::default();
    }
}

/// Normalizes a local media file path for duplicate detection, matching CapCut 10.0
/// `LocalMediaInfoGridViewModel::onSigImportFinished` (`VECreator.dll` `0x182d80b98` `QDir::cleanPath`
/// + `0x180b8df20`) and `DraftStore::importMaterial` (`videoeditor.dll` `0x181331670`):
/// converts backslashes to forward slashes, collapses duplicate separators (preserving leading UNC `//`),
/// trims trailing slashes (preserving root/drive roots), and lowercases ASCII for Windows path equality.
#[must_use]
pub fn normalize_media_path_key(path: &str) -> String {
    let trimmed = path.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    let is_unc = trimmed.starts_with("\\\\") || trimmed.starts_with("//");
    let mut out = String::with_capacity(trimmed.len());
    if is_unc {
        out.push_str("//");
    }
    let mut prev_slash = is_unc;
    for ch in trimmed.chars() {
        let c = if ch == '\\' { '/' } else { ch };
        if c == '/' {
            if !prev_slash {
                out.push('/');
                prev_slash = true;
            }
        } else {
            out.push(c.to_ascii_lowercase());
            prev_slash = false;
        }
    }
    while out.len() > 1 && out.ends_with('/') {
        let is_drive_root = out.len() == 3 && out.as_bytes()[1] == b':';
        if is_drive_root || (is_unc && out.len() == 2) {
            break;
        }
        out.pop();
    }
    out
}
