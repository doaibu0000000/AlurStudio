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
    /// Custom canvas width in pixels (`ProjectConfigDialog.qml`: `64..=4096`, even, default `1920`).
    pub custom_width: u32,
    /// Custom canvas height in pixels (`ProjectConfigDialog.qml`: `64..=4096`, even, default `1080`).
    pub custom_height: u32,
    pub frame_rate: String,
    pub color_space: String,
}

impl ProjectDetails {
    /// CapCut 10.0 `ProjectAttrConfigSubView.qml:14` minimum custom canvas edge (`64px`).
    pub const CUSTOM_RATIO_MIN: u32 = 64;
    /// CapCut 10.0 `ProjectConfigDialog.qml:19` + `VECreator.dll:0x181f91d10` default maximum edge (`4096px`).
    pub const CUSTOM_RATIO_MAX: u32 = 4096;
    /// CapCut 10.0 `VECreator.dll:0x1852035c0` default custom canvas width (`0x780 = 1920`).
    pub const DEFAULT_CUSTOM_WIDTH: u32 = 1920;
    /// CapCut 10.0 `VECreator.dll:0x1852035c0` default custom canvas height (`0x438 = 1080`).
    pub const DEFAULT_CUSTOM_HEIGHT: u32 = 1080;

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
            custom_width: Self::DEFAULT_CUSTOM_WIDTH,
            custom_height: Self::DEFAULT_CUSTOM_HEIGHT,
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

    /// Display label for the `Resolution:` row in `ProjectConfigView.qml` (`"Adapted"` or `"1920x1080"`
    /// when `Resolution` is set to `"Custom"`).
    #[must_use]
    pub fn resolution_display_label(&self) -> String {
        if self.resolution == "Custom"
            || matches!(self.aspect_ratio.as_str(), "Custom" | "Customized")
        {
            let w = self
                .custom_width
                .clamp(Self::CUSTOM_RATIO_MIN, Self::CUSTOM_RATIO_MAX);
            let h = self
                .custom_height
                .clamp(Self::CUSTOM_RATIO_MIN, Self::CUSTOM_RATIO_MAX);
            format!("{w}x{h}")
        } else {
            self.resolution.clone()
        }
    }

    /// Explicit composition canvas dimensions `(width, height)` for a non-Original CapCut
    /// `RatioSelectMenu.qml` aspect ratio preset or `Custom` resolution (`None` for `"Original"` / `"Adapted"`).
    #[must_use]
    pub fn aspect_ratio_dimensions(&self) -> Option<(u32, u32)> {
        if self.resolution == "Custom"
            || matches!(self.aspect_ratio.as_str(), "Custom" | "Customized")
        {
            let w = self
                .custom_width
                .clamp(Self::CUSTOM_RATIO_MIN, Self::CUSTOM_RATIO_MAX);
            let h = self
                .custom_height
                .clamp(Self::CUSTOM_RATIO_MIN, Self::CUSTOM_RATIO_MAX);
            return Some((w, h));
        }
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

    /// CapCut Player header label when previewing an item from the Media bin
    /// (`Player.qml` + `VECreator.dll`: `"Previewing — video"`, `"Previewing — Image"`, `"Previewing — Audio"`).
    #[must_use]
    pub const fn preview_header_label(self) -> &'static str {
        match self {
            Self::Video => "Previewing — video",
            Self::Photo => "Previewing — Image",
            Self::Audio => "Previewing — Audio",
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
    /// Source file OS creation timestamp (Unix ms, falling back to modified time or `0`)
    /// matching CapCut 10.0 `Time created` (`pc_create_time`, `VECreator.dll` `0x18206f6b5`).
    pub created_at_unix_ms: i64,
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

/// CapCut 10.0 `SegmentTransformViewModel::initScaleSliderInfo` (`VECreator.dll` `0x1839ee820`)
/// and `SegmentTransformView.qml` exact Transform control limits.
pub const TRANSFORM_SCALE_SLIDER_MIN: f32 = 1.0;
pub const TRANSFORM_SCALE_SLIDER_MAX: f32 = 500.0;
pub const TRANSFORM_SCALE_EDIT_MIN: f32 = 1.0;
pub const TRANSFORM_SCALE_EDIT_MAX: f32 = 9999.0;
pub const TRANSFORM_POS_MIN: f32 = -9999.0;
pub const TRANSFORM_POS_MAX: f32 = 9999.0;
pub const TRANSFORM_ROTATE_MIN: f32 = -9999.0;
pub const TRANSFORM_ROTATE_MAX: f32 = 9999.0;
/// `VERotatingDial.qml:30-31` (`min_ratation: -9720`, `max_ratation: 9720`).
pub const TRANSFORM_ROTATE_DIAL_MIN: f32 = -9720.0;
pub const TRANSFORM_ROTATE_DIAL_MAX: f32 = 9720.0;
/// `SegmentTransformView.qml` & `VECreator.dll` `0x1839efba0` toast key `pc_expand_maximum_scale_toast`.
pub const TRANSFORM_MAX_SCALE_TOAST: &str = "Maximum scale reached";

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

    /// Effective horizontal and vertical scale percentages respecting `uniform_scale`.
    #[must_use]
    pub const fn effective_scales(&self) -> (f32, f32) {
        if self.uniform_scale {
            (self.scale_x, self.scale_x)
        } else {
            (self.scale_x, self.scale_y)
        }
    }
}

/// CapCut 10.0 `SettingEnum::SegmentAlignment` (`SegmentTransformView.qml:313-505` +
/// `VECreator.dll` `0x1835ddd30` jump table `0..=7`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum SegmentAlignment {
    Left = 0,
    HorizontalCenter = 1,
    Right = 2,
    Top = 3,
    VerticalCenter = 4,
    Bottom = 5,
    DistributeHorizontally = 6,
    DistributeVertically = 7,
}

impl SegmentAlignment {
    pub const ALL: [Self; 8] = [
        Self::Left,
        Self::HorizontalCenter,
        Self::Right,
        Self::Top,
        Self::VerticalCenter,
        Self::Bottom,
        Self::DistributeHorizontally,
        Self::DistributeVertically,
    ];

    #[must_use]
    pub const fn code(self) -> u8 {
        self as u8
    }

    #[must_use]
    pub const fn is_distribution(self) -> bool {
        matches!(self, Self::DistributeHorizontally | Self::DistributeVertically)
    }

    /// Exact CapCut 10.0 `en.po` hover tooltip string (`SegmentTransformView.qml:350-496`).
    #[must_use]
    pub const fn tooltip(self) -> &'static str {
        match self {
            Self::Left => "Align left",
            Self::HorizontalCenter => "Align center",
            Self::Right => "Align right",
            Self::Top => "Align top",
            Self::VerticalCenter => "Align middle",
            Self::Bottom => "Align bottom",
            Self::DistributeHorizontally => "Distribute horizontally",
            Self::DistributeVertically => "Distribute vertically",
        }
    }
}

/// Individual CapCut 10.0 Transform keyframe channels (`VECreator.dll` `KFType*` strings).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransformChannel {
    ScaleX,
    ScaleY,
    PosX,
    PosY,
    RotateDeg,
}

/// Logical keyframe button group in `SegmentTransformView.qml` & `VideoBasicSettingSubView.qml`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TransformKeyframeGroup {
    /// Section header `< ◇ >` (`KFTypeScaleX/Y`, `KFTypePositionX/Y`, `KFTypeRotation`).
    All,
    /// `Scale` row when `Uniform scale` is ON (`KFTypeScaleX` + `KFTypeScaleY`).
    ScaleUniform,
    /// `Scale width` row (`KFTypeScaleX`).
    ScaleX,
    /// `Scale height` row (`KFTypeScaleY`).
    ScaleY,
    /// `Position` row (`KFTypePositionX` + `KFTypePositionY`).
    Position,
    /// `Rotate` row (`KFTypeRotation`).
    Rotate,
}

impl TransformKeyframeGroup {
    #[must_use]
    pub const fn channels(self) -> &'static [TransformChannel] {
        match self {
            Self::All => &[
                TransformChannel::ScaleX,
                TransformChannel::ScaleY,
                TransformChannel::PosX,
                TransformChannel::PosY,
                TransformChannel::RotateDeg,
            ],
            Self::ScaleUniform => &[TransformChannel::ScaleX, TransformChannel::ScaleY],
            Self::ScaleX => &[TransformChannel::ScaleX],
            Self::ScaleY => &[TransformChannel::ScaleY],
            Self::Position => &[TransformChannel::PosX, TransformChannel::PosY],
            Self::Rotate => &[TransformChannel::RotateDeg],
        }
    }
}

/// Single keyframe point stored in clip-local seconds (`0.0..=clip.duration_secs()`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ScalarKeyframe {
    pub offset_secs: f64,
    pub value: f32,
}

/// Time-matching tolerance (~0.6 frame at 30fps) for keyframe hit/replace/jump queries.
pub const KEYFRAME_TIME_EPS_SECS: f64 = 0.02;

/// Per-clip Transform keyframe tracks (`KFTypeScaleX`, `KFTypeScaleY`, `KFTypePositionX`,
/// `KFTypePositionY`, `KFTypeRotation`).
#[derive(Debug, Clone, Default, PartialEq)]
pub struct TransformKeyframes {
    pub scale_x: Vec<ScalarKeyframe>,
    pub scale_y: Vec<ScalarKeyframe>,
    pub pos_x: Vec<ScalarKeyframe>,
    pub pos_y: Vec<ScalarKeyframe>,
    pub rotate_deg: Vec<ScalarKeyframe>,
}

impl TransformKeyframes {
    #[must_use]
    pub fn channel(&self, ch: TransformChannel) -> &[ScalarKeyframe] {
        match ch {
            TransformChannel::ScaleX => &self.scale_x,
            TransformChannel::ScaleY => &self.scale_y,
            TransformChannel::PosX => &self.pos_x,
            TransformChannel::PosY => &self.pos_y,
            TransformChannel::RotateDeg => &self.rotate_deg,
        }
    }

    pub fn channel_mut(&mut self, ch: TransformChannel) -> &mut Vec<ScalarKeyframe> {
        match ch {
            TransformChannel::ScaleX => &mut self.scale_x,
            TransformChannel::ScaleY => &mut self.scale_y,
            TransformChannel::PosX => &mut self.pos_x,
            TransformChannel::PosY => &mut self.pos_y,
            TransformChannel::RotateDeg => &mut self.rotate_deg,
        }
    }

    #[must_use]
    pub fn is_empty(&self) -> bool {
        self.scale_x.is_empty()
            && self.scale_y.is_empty()
            && self.pos_x.is_empty()
            && self.pos_y.is_empty()
            && self.rotate_deg.is_empty()
    }

    pub fn clear_all(&mut self) {
        self.scale_x.clear();
        self.scale_y.clear();
        self.pos_x.clear();
        self.pos_y.clear();
        self.rotate_deg.clear();
    }

    fn eval_channel(keys: &[ScalarKeyframe], base: f32, offset_secs: f64) -> f32 {
        let Some(first) = keys.first() else {
            return base;
        };
        if keys.len() == 1 || offset_secs <= first.offset_secs {
            return first.value;
        }
        let last = keys[keys.len() - 1];
        if offset_secs >= last.offset_secs {
            return last.value;
        }
        for pair in keys.windows(2) {
            let a = pair[0];
            let b = pair[1];
            if offset_secs >= a.offset_secs && offset_secs <= b.offset_secs {
                let span = (b.offset_secs - a.offset_secs).max(1e-9);
                let t = ((offset_secs - a.offset_secs) / span).clamp(0.0, 1.0) as f32;
                return a.value + (b.value - a.value) * t;
            }
        }
        last.value
    }

    /// Evaluates the clip's effective `VideoTransform` at clip-local `offset_secs`.
    #[must_use]
    pub fn evaluate_transform(&self, base: VideoTransform, offset_secs: f64) -> VideoTransform {
        let scale_x = Self::eval_channel(&self.scale_x, base.scale_x, offset_secs);
        let scale_y = if base.uniform_scale && self.scale_y.is_empty() {
            scale_x
        } else {
            Self::eval_channel(&self.scale_y, base.scale_y, offset_secs)
        };
        VideoTransform {
            scale_x,
            scale_y,
            uniform_scale: base.uniform_scale,
            pos_x: Self::eval_channel(&self.pos_x, base.pos_x, offset_secs),
            pos_y: Self::eval_channel(&self.pos_y, base.pos_y, offset_secs),
            rotate_deg: Self::eval_channel(&self.rotate_deg, base.rotate_deg, offset_secs),
        }
    }

    /// Inserts or updates a keyframe on `ch` at `offset_secs`, keeping keyframes sorted by time.
    pub fn upsert(&mut self, ch: TransformChannel, offset_secs: f64, value: f32) {
        let t = offset_secs.max(0.0);
        let keys = self.channel_mut(ch);
        if let Some(existing) = keys
            .iter_mut()
            .find(|k| (k.offset_secs - t).abs() <= KEYFRAME_TIME_EPS_SECS)
        {
            existing.value = value;
            return;
        }
        keys.push(ScalarKeyframe {
            offset_secs: t,
            value,
        });
        keys.sort_by(|a, b| a.offset_secs.total_cmp(&b.offset_secs));
    }

    /// Removes any keyframe on `ch` within `KEYFRAME_TIME_EPS_SECS` of `offset_secs`.
    pub fn remove_at(&mut self, ch: TransformChannel, offset_secs: f64) -> bool {
        let keys = self.channel_mut(ch);
        let before = keys.len();
        keys.retain(|k| (k.offset_secs - offset_secs).abs() > KEYFRAME_TIME_EPS_SECS);
        keys.len() != before
    }

    /// Returns `true` when at least one channel in `group` has a keyframe at `offset_secs`.
    #[must_use]
    pub fn has_keyframe_at(&self, group: TransformKeyframeGroup, offset_secs: f64) -> bool {
        group.channels().iter().any(|&ch| {
            self.channel(ch)
                .iter()
                .any(|k| (k.offset_secs - offset_secs).abs() <= KEYFRAME_TIME_EPS_SECS)
        })
    }

    /// Returns the nearest keyframe strictly before `offset_secs` across `group`.
    #[must_use]
    pub fn prev_keyframe_before(
        &self,
        group: TransformKeyframeGroup,
        offset_secs: f64,
    ) -> Option<f64> {
        let mut best: Option<f64> = None;
        for &ch in group.channels() {
            for k in self.channel(ch) {
                if k.offset_secs < offset_secs - KEYFRAME_TIME_EPS_SECS {
                    best = Some(best.map_or(k.offset_secs, |b| b.max(k.offset_secs)));
                }
            }
        }
        best
    }

    /// Returns the nearest keyframe strictly after `offset_secs` across `group`.
    #[must_use]
    pub fn next_keyframe_after(
        &self,
        group: TransformKeyframeGroup,
        offset_secs: f64,
    ) -> Option<f64> {
        let mut best: Option<f64> = None;
        for &ch in group.channels() {
            for k in self.channel(ch) {
                if k.offset_secs > offset_secs + KEYFRAME_TIME_EPS_SECS {
                    best = Some(best.map_or(k.offset_secs, |b| b.min(k.offset_secs)));
                }
            }
        }
        best
    }

    /// Returns deduplicated sorted clip-local timestamps of all Transform keyframes (for Timeline markers).
    #[must_use]
    pub fn all_unique_offsets(&self) -> Vec<f64> {
        let mut all = Vec::new();
        for &ch in TransformKeyframeGroup::All.channels() {
            for k in self.channel(ch) {
                all.push(k.offset_secs);
            }
        }
        all.sort_by(f64::total_cmp);
        let mut out: Vec<f64> = Vec::with_capacity(all.len());
        for t in all {
            if out.last().is_none_or(|&prev| (t - prev).abs() > KEYFRAME_TIME_EPS_SECS) {
                out.push(t);
            }
        }
        out
    }

    /// Toggles keyframes for `group` at `offset_secs`: deletes if present, otherwise inserts evaluated values.
    /// Returns `true` if keyframes were added, `false` if deleted.
    pub fn toggle_group(
        &mut self,
        group: TransformKeyframeGroup,
        base: VideoTransform,
        offset_secs: f64,
    ) -> bool {
        if self.has_keyframe_at(group, offset_secs) {
            for &ch in group.channels() {
                self.remove_at(ch, offset_secs);
            }
            false
        } else {
            let eval = self.evaluate_transform(base, offset_secs);
            for &ch in group.channels() {
                let val = match ch {
                    TransformChannel::ScaleX => eval.scale_x,
                    TransformChannel::ScaleY => eval.scale_y,
                    TransformChannel::PosX => eval.pos_x,
                    TransformChannel::PosY => eval.pos_y,
                    TransformChannel::RotateDeg => eval.rotate_deg,
                };
                self.upsert(ch, offset_secs, val);
            }
            true
        }
    }

    /// Splits keyframe tracks at `split_offset_secs` into `(left_half, right_half)`.
    #[must_use]
    pub fn slice_for_split(&self, split_offset_secs: f64) -> (Self, Self) {
        let split_vec = |src: &[ScalarKeyframe]| -> (Vec<ScalarKeyframe>, Vec<ScalarKeyframe>) {
            let left = src
                .iter()
                .copied()
                .filter(|k| k.offset_secs <= split_offset_secs + 1e-4)
                .collect();
            let right = src
                .iter()
                .copied()
                .filter(|k| k.offset_secs >= split_offset_secs - 1e-4)
                .map(|k| ScalarKeyframe {
                    offset_secs: (k.offset_secs - split_offset_secs).max(0.0),
                    value: k.value,
                })
                .collect();
            (left, right)
        };
        let (sx_l, sx_r) = split_vec(&self.scale_x);
        let (sy_l, sy_r) = split_vec(&self.scale_y);
        let (px_l, px_r) = split_vec(&self.pos_x);
        let (py_l, py_r) = split_vec(&self.pos_y);
        let (rt_l, rt_r) = split_vec(&self.rotate_deg);
        (
            Self {
                scale_x: sx_l,
                scale_y: sy_l,
                pos_x: px_l,
                pos_y: py_l,
                rotate_deg: rt_l,
            },
            Self {
                scale_x: sx_r,
                scale_y: sy_r,
                pos_x: px_r,
                pos_y: py_r,
                rotate_deg: rt_r,
            },
        )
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
