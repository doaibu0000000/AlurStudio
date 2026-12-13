//! CapCut Desktop 9.9-matched Editor workspace UI (`MainWindow.qml`, `MainWindowStyleTitleBar.qml`,
//! `NewTabPanel.qml`, `LocalMediaImport2.qml`, `ProjectConfigView.qml`, `MainTimeLine.qml`,
//! `Player.qml`, and `CommonAgentCollapsedBubble.qml`).

use std::collections::HashMap;
use std::sync::mpsc;

use capcut_core::APP_NAME;
use capcut_core::editor::{
    AudioWaveformSize, EditorLayoutMetrics, EditorLayoutMode, EditorPalette, EditorWorkspaceState,
    ImportedMediaAsset, MainTrackLinkageSettings, MediaAssetKind, MediaMainTab, MediaTreeChild,
    MediaTreeGroup, ProjectInspectorTab, TimelineClip, TimelineSelectTool, TrackHeightMode,
    VideoInspectorTab, VideoTransform,
};
use capcut_core::header::WindowControlAction;
use eframe::egui::{
    self, Align2, Color32, CornerRadius, CursorIcon, FontFamily, FontId, Pos2, Rect, Sense, Shape,
    Stroke, StrokeKind, Vec2, ViewportCommand,
};

use crate::app::{BRAND_FONT_FAMILY, rgb};
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor_icons::EditorIconTextures;
use crate::icons;
use crate::media_import::{self, MediaImportEvent};
use crate::media_playback::{
    self, ScrubCacheManager, SeekFrameWorker, SeekMode, TimelineAudioClipSpec,
    TimelinePlaybackEngine, TimelineVideoClipSpec, VideoPlaybackEngine,
};
use crate::project_inspector;
use crate::svg_icons::SidebarIconTextures;
use crate::video_inspector;

/// Actions returned from the Editor workspace back to `AlurStudioApp`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EditorCommand {
    BackToHome,
    NewProject,
}

/// Ephemeral UI interaction state owned by the Editor shell (popups, scroll offsets, dialogs).
#[derive(Debug, Clone)]
pub struct ModifyDialogDraft {
    pub tab: usize,
    pub name: String,
    pub copy_media: bool,
    pub color_space: String,
    pub arrange_layers: bool,
    pub aspect_ratio: String,
    pub resolution: String,
    pub frame_rate: String,
    pub proxy_enabled: bool,
    pub proxy_resolution: String,
    pub open_combo: Option<&'static str>,
}

/// Active CapCut 10.0 `PlayerSafeAreaViewModel` social media safe-area preview mode
/// (`PlayerSafeArea.qml` + `VECreator.dll` `0x242ab61`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlayerSocialSafeArea {
    #[default]
    None,
    TikTok,
    YouTubeShorts,
    InstagramReels,
}

/// Active CapCut 10.0 `VEPlayerViewModel` playback preview quality mode
/// (`ControlItem.qml:279-316` + `VECreator.dll` `0x22da4b2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum PlayerPlaybackQuality {
    #[default]
    Full,
    High,
    Medium,
    Low,
}

impl PlayerPlaybackQuality {
    const ALL: [Self; 4] = [Self::Full, Self::High, Self::Medium, Self::Low];

    const fn badge_label(self) -> &'static str {
        match self {
            Self::Full => "Full",
            Self::High => "High",
            Self::Medium => "Medium",
            Self::Low => "Low",
        }
    }

    const fn menu_title(self) -> &'static str {
        match self {
            Self::Full => "Full quality",
            Self::High => "High quality",
            Self::Medium => "Medium quality",
            Self::Low => "Low quality",
        }
    }

    const fn menu_subtext(self) -> &'static str {
        match self {
            Self::Full => "Original video resolution",
            Self::High => "Smooth playback, no impact on exported video",
            Self::Medium => "Smoother playback, no impact on exported video",
            Self::Low => "Smoothest playback, no impact on exported video",
        }
    }

    const fn scale_factor(self) -> f32 {
        match self {
            Self::Full => 1.0,
            Self::High => 0.75,
            Self::Medium => 0.5,
            Self::Low => 0.25,
        }
    }
}

/// CapCut 10.0 `ControlItem.qml:371-375` Player zoom percentage (`50%..=400%`, default `100%`).
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PlayerZoomPct(f32);

impl Default for PlayerZoomPct {
    fn default() -> Self {
        Self(100.0)
    }
}

impl PlayerZoomPct {
    pub const MIN: f32 = 50.0;
    pub const BASE: f32 = 100.0;
    pub const MAX: f32 = 400.0;
    pub const BUTTON_STEP: f32 = 10.0;
    pub const SNAP_RANGE: f32 = 5.0;

    #[must_use]
    pub fn get(self) -> f32 {
        self.0.clamp(Self::MIN, Self::MAX)
    }

    #[must_use]
    pub fn factor(self) -> f32 {
        self.get() / 100.0
    }

    pub fn set(&mut self, pct: f32) {
        self.0 = pct.clamp(Self::MIN, Self::MAX);
    }

    /// CapCut `ControlItem.qml:424-427, 500-503` button/shortcut step (`±10%`, snapping to `100%`
    /// when within `±5%` of `100%`).
    pub fn step(&mut self, delta: f32) {
        let mut next = self.get() + delta;
        if (next - Self::BASE).abs() <= Self::SNAP_RANGE {
            next = Self::BASE;
        }
        self.set(next);
    }

    pub fn reset(&mut self) {
        self.0 = Self::BASE;
    }
}

/// Which Player bottom control bar popup is currently open (mutually exclusive).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PlayerBarPopup {
    SafeArea,
    PlaybackQuality,
    ZoomSlider,
    AspectRatio,
}

/// CapCut Desktop 10.0 Timeline left-toolbar command & separator items (`MainTimeLineToolBar.qml` +
/// `MainTimeLineToolBarViewModel::updateLeftButtonList`, `VECreator.dll` `0x1829b5791..0x1829b6f9e`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum TimelineLeftItem {
    Undo,
    Redo,
    Split,
    DeleteLeft,
    DeleteRight,
    Delete,
    Marker,
    Crop,
    MoreActions,
    Mirror,
    Rotate,
    Separator,
    AiExtend,
    AiEdit,
    SplitScenes,
    RemoveBackground,
    AutoAdjust,
    EnhanceVisuals,
    ExtractAudio,
    EnhanceAudio,
    EnhanceQuality,
    AutoMarkBeats,
    NormalizeLoudness,
    EnhanceVoice,
    ReduceNoise,
    VocalIsolation,
}

impl TimelineLeftItem {
    /// Logical width inside `leftToolbarContent` (`MainTimeLineToolBar.qml:350`: `1px` divider, `24px` button).
    #[must_use]
    pub const fn width_px(self) -> f32 {
        match self {
            Self::Separator => 1.0,
            _ => 24.0,
        }
    }

    /// Whether hovering/clicking this command opens a CapCut 10.0 `MainTimelineToolbarPopup`.
    #[must_use]
    pub const fn has_rich_popup(self) -> bool {
        matches!(
            self,
            Self::MoreActions
                | Self::AiExtend
                | Self::AiEdit
                | Self::SplitScenes
                | Self::RemoveBackground
                | Self::AutoAdjust
                | Self::EnhanceVisuals
                | Self::ExtractAudio
                | Self::EnhanceAudio
                | Self::EnhanceQuality
                | Self::AutoMarkBeats
                | Self::NormalizeLoudness
                | Self::EnhanceVoice
                | Self::ReduceNoise
                | Self::VocalIsolation
        )
    }

    /// Stable egui interaction ID suffix.
    #[must_use]
    pub const fn widget_id(self) -> &'static str {
        match self {
            Self::Undo => "tl_undo",
            Self::Redo => "tl_redo",
            Self::Split => "tl_split",
            Self::DeleteLeft => "tl_del_l",
            Self::DeleteRight => "tl_del_r",
            Self::Delete => "tl_delete",
            Self::Marker => "tl_marker",
            Self::Crop => "tl_crop",
            Self::MoreActions => "tl_more_actions",
            Self::Mirror => "tl_mirror",
            Self::Rotate => "tl_rotate",
            Self::Separator => "tl_left_sep",
            Self::AiExtend => "tl_video_expand",
            Self::AiEdit => "tl_ai_smart_edit",
            Self::SplitScenes => "tl_split_scenes",
            Self::RemoveBackground => "tl_auto_removal",
            Self::AutoAdjust => "tl_auto_adjust",
            Self::EnhanceVisuals => "tl_enhance_visuals",
            Self::ExtractAudio => "tl_extract_audio",
            Self::EnhanceAudio => "tl_enhance_audio",
            Self::EnhanceQuality => "tl_enhance_quality",
            Self::AutoMarkBeats => "tl_ai_beat",
            Self::NormalizeLoudness => "tl_normalize_loudness",
            Self::EnhanceVoice => "tl_enhance_voice",
            Self::ReduceNoise => "tl_reduce_noise",
            Self::VocalIsolation => "tl_vocal_isolation",
        }
    }
}

/// Returns the exact CapCut Desktop 10.0.0.4298 `MainTimeLineToolBarViewModel::updateLeftButtonList`
/// (`VECreator.dll` `0x1829b5791..0x1829b6f9e`, `isNewToolbar == true`) item order for the active
/// Timeline selection kind:
/// - `None` (no clip selected / empty timeline): 9 buttons (`312px`)
/// - `Video`: 17 buttons + 1 separator (`613px`)
/// - `Photo`: 15 buttons + 1 separator (`541px`)
/// - `Audio`: 12 buttons (`420px`)
fn build_timeline_left_items(selected_kind: Option<MediaAssetKind>) -> Vec<TimelineLeftItem> {
    use TimelineLeftItem as I;
    match selected_kind {
        None => vec![
            I::Undo,
            I::Redo,
            I::Split,
            I::DeleteLeft,
            I::DeleteRight,
            I::Delete,
            I::Marker,
            I::AiExtend,
            I::AiEdit,
        ],
        Some(MediaAssetKind::Video) => vec![
            I::Undo,
            I::Redo,
            I::Split,
            I::DeleteLeft,
            I::DeleteRight,
            I::Delete,
            I::Marker,
            I::Crop,
            I::MoreActions,
            I::Separator,
            I::AiExtend,
            I::AiEdit,
            I::SplitScenes,
            I::RemoveBackground,
            I::AutoAdjust,
            I::EnhanceVisuals,
            I::ExtractAudio,
            I::EnhanceAudio,
        ],
        Some(MediaAssetKind::Photo) => vec![
            I::Undo,
            I::Redo,
            I::Split,
            I::DeleteLeft,
            I::DeleteRight,
            I::Delete,
            I::Marker,
            I::Crop,
            I::Mirror,
            I::Rotate,
            I::Separator,
            I::AiExtend,
            I::AiEdit,
            I::EnhanceQuality,
            I::AutoAdjust,
            I::RemoveBackground,
        ],
        Some(MediaAssetKind::Audio) => vec![
            I::Undo,
            I::Redo,
            I::Split,
            I::DeleteLeft,
            I::DeleteRight,
            I::Delete,
            I::Marker,
            I::AutoMarkBeats,
            I::NormalizeLoudness,
            I::EnhanceVoice,
            I::ReduceNoise,
            I::VocalIsolation,
        ],
    }
}

#[derive(Default)]
pub struct EditorUiState {
    pub menu_open: bool,
    pub main_menu_submenu: Option<usize>,
    pub main_menu_import_open: bool,
    pub layout_menu_open: bool,
    pub select_tool_menu_open: bool,
    pub select_tool_highlight_idx: usize,
    /// Horizontal scroll offset (`contentX`, in logical px) of CapCut 10.0 `leftTabBar`.
    pub timeline_left_scroll_x: f32,
    /// Currently visible CapCut 10.0 `MainTimelineToolbarPopup` left-toolbar item & anchor rect.
    pub left_tb_popup_item: Option<TimelineLeftItem>,
    pub left_tb_popup_anchor: Option<Rect>,
    pub left_tb_popup_hover_item: Option<TimelineLeftItem>,
    pub left_tb_popup_hover_since: f64,
    pub left_tb_popup_last_open_at: f64,
    pub left_tb_popup_leave_since: Option<f64>,
    pub timeline_header_folded: bool,
    pub fold_line_drag_start_x: Option<f32>,
    pub linkage_menu_open: bool,
    pub preview_axis_menu_open: bool,
    pub preview_video_and_audio: bool,
    pub player_menu_open: bool,
    pub modify_dialog_open: bool,
    pub modify_draft: Option<ModifyDialogDraft>,
    pub shortcuts_dialog_open: bool,
    pub shortcuts_state: crate::shortcuts_dialog::ShortcutsState,
    pub shortcuts_draft: Option<crate::shortcuts_dialog::ShortcutsDialogDraft>,
    /// CapCut 10.0 `GlobalLinkageSettingDialog.qml` modal visibility, staged draft toggles, and
    /// cached `36×28` Overlay preview filmstrip tile (`frame_image.png`).
    pub linkage_dialog_open: bool,
    pub linkage_dialog_draft: Option<MainTrackLinkageSettings>,
    pub linkage_overlay_frame_tex: Option<egui::TextureHandle>,
    /// CapCut 10.0 `RecordDialog.qml` floating Voiceover recorder state.
    pub voiceover_dialog: crate::voiceover_dialog::VoiceoverDialogState,
    pub editing_title: bool,
    pub title_draft: String,
    pub media_tab_scroll_x: f32,
    pub media_tree_scroll_y: f32,
    pub media_grid_scroll_y: f32,
    pub media_import_menu_open: bool,
    pub media_list_mode: bool,
    pub media_sort_field: usize,
    pub media_sort_latest_first: bool,
    pub media_sort_menu_open: bool,
    pub media_filter_kind: usize,
    pub media_filter_menu_open: bool,
    pub media_search_open: bool,
    pub media_search_focus_req: bool,
    pub media_search_query: String,
    pub media_click_deselect_requested: bool,
    pub media_click_over_popup: bool,
    pub media_textures: HashMap<u64, egui::TextureHandle>,
    pub media_filmstrips: HashMap<u64, egui::TextureHandle>,
    pub media_trim_ranges: HashMap<u64, (f32, f32)>,
    pub player_live_texture: Option<(u64, egui::TextureHandle)>,
    pub player_target_phys_size: (u32, u32),
    /// Physical pixel bounds of the Player canvas (`canvas_rect * ppp`), updated every frame even when empty.
    pub player_canvas_phys_size: (u32, u32),
    pub player_still_req_key: Option<(u64, u32, u32)>,
    pub media_import_tx: Option<mpsc::Sender<MediaImportEvent>>,
    pub media_import_rx: Option<mpsc::Receiver<MediaImportEvent>>,
    /// Maps background `media_import` job IDs to registered `ImportedMediaAsset.id`s.
    pub media_import_jobs: HashMap<u64, u64>,
    /// Tracks `(batch_id, batch_total, asset_ids)` for CapCut 10.0 single-vs-batch post-import selection.
    pub active_import_batch: Option<(u64, usize, Vec<u64>)>,
    /// Streaming per-video scrub frame cache (`0ms` realtime playhead scrubbing).
    pub scrub_cache: ScrubCacheManager,
    /// Single persistent latest-wins seek worker (CapCut `SeekTime` + `FlushSeekCmd`).
    pub seek_worker: SeekFrameWorker,
    /// Last scrub-cache `(asset_id, cache_gen, frame_idx)` uploaded to `player_live_texture`.
    pub last_scrub_frame_key: Option<(u64, u64, usize)>,
    /// Last `FastScrub` `(asset_id, frame_bucket)` submitted while cache is still warming.
    pub last_fast_scrub_key: Option<(u64, i64)>,
    /// Marks a direct Timeline jump so paused render swaps in the cached frame immediately.
    pub timeline_seek_dirty: bool,
    pub playback: Option<VideoPlaybackEngine>,
    /// Multi-track Timeline playback engine (master clock + mixed audio bus + pre-warmed video).
    pub timeline_playback: Option<TimelinePlaybackEngine>,
    pub audio_levels: [f32; 2],
    pub last_preview_tick: Option<f64>,
    pub favorites_filter_open: bool,
    pub favorites_filter_commercial: bool,
    pub details_scroll_y: f32,
    pub editpilot_offset: Vec2,
    pub status_toast: Option<(String, f64)>,
    pub tl_tip_text: Option<String>,
    pub tl_tip_since: f64,
    /// Real extracted PCM peak buckets per imported media (Timeline clip audio waveform strip).
    pub media_waveforms: HashMap<u64, Vec<f32>>,
    /// Pending Media card press that may become a drag-out (`VEDataItem.qml` drag threshold).
    pub media_drag_candidate: Option<MediaDragCandidate>,
    /// Lead media asset currently dragged out of the Media bin (`DragEffect.qml` floating cover).
    pub dragging_media_id: Option<u64>,
    /// Ordered batch of media IDs currently dragged out of the Media bin (`>= 1` items;
    /// when `len() > 1`, `DragEffect.qml` shows the `20×20` `#00C1CD` count badge and Timeline
    /// renders side-by-side ghost bars + drop placeholders).
    pub dragging_media_ids: Vec<u64>,
    /// Active CapCut 10.0 `VECollectionView` marquee rubber-band multi-selection (`selectedBox`).
    media_marquee: Option<MediaMarqueeState>,
    /// Computed CapCut timeline drop target (main-track placeholder vs above-track cyan insert line).
    pending_timeline_drop: Option<TimelineDragTarget>,
    /// Timeline clip id driving the active `VideoPlaybackEngine` (`None` = Media bin preview).
    pub playback_clip_id: Option<u64>,
    /// Last requested paused Timeline still decode `(clip_id, phys_w, phys_h, src_ms)`.
    pub timeline_still_key: Option<(u64, u32, u32, i64)>,
    pub video_inspector_scroll_y: f32,
    pub video_inspector_tab_scroll_x: f32,
    pub project_inspector_scroll_y: f32,
    pub track_more_menu_open: bool,
    pub track_more_submenu: Option<usize>,
    pub track_more_anchor: Pos2,
    pub track_fold_menu_open: bool,
    pub track_fold_anchor: Pos2,
    pub timeline_scroll_x: f32,
    pub timeline_scroll_y: f32,
    pub timeline_max_scroll_y: f32,
    /// Start timestamp of continuous CapCut edge auto-scroll (`MainTimeLine.qml:48` `scrollStartTimestamp`).
    pub timeline_auto_scroll_start: Option<f64>,
    /// CapCut 9.9 `MainTimeLineCanvasModelImpl` `0xaa3` (inverted so `Default` enables follow):
    /// set `true` while the user manually scrolls during playback (`0x591`), cleared when the
    /// playhead re-enters the viewport (`0x1826a7461`) or playback stops/restarts (`0x1826a740d`).
    pub timeline_follow_suppressed: bool,
    /// Active left (`true`) or right (`false`) edge trim drag on a Timeline clip `(clip_id, is_left)`.
    pub trimming_clip: Option<(u64, bool)>,
    /// Active cyan vertical snap guide X during a Timeline clip edge trim (`Auto snapping`).
    pub trim_snap_line_x: Option<f32>,
    /// Live CapCut 10.0 `MainTimeLineAxis` hover timestamp when `Preview axis (S)` is ON
    /// (previews frame & timecode in Player without moving `state.timeline_playhead_secs`).
    pub preview_axis_hover_secs: Option<f64>,
    pub preview_axis_last_audio_secs: Option<f64>,
    pub preview_axis_last_audio_at: f64,
    pub audio_scrub_worker: media_playback::AudioScrubWorker,
    /// True while the Timeline playhead is actively snapped (`header_adsorb.svg` cyan cap).
    pub playhead_adsorbed: bool,
    /// Active Timeline clip whose horizontal audio volume line (`SegmentKeyFrameAudioLine`) is being dragged.
    pub dragging_volume_clip_id: Option<u64>,
    /// Active intra-timeline clip body drag (horizontal slide + vertical track switch / overlay insert).
    dragging_timeline_clip: Option<TimelineClipDragState>,
    /// Active CapCut `MainTimeLine.qml` L604-768 marquee rubber-band multi-selection (`selectedBox`).
    timeline_marquee: Option<TimelineMarqueeState>,
    /// Persistent CapCut `cursor.pressed` state while holding/dragging the Timeline playhead cap, stem, or ruler.
    pub playhead_scrubbing: bool,
    pub playhead_scrub_last_x: Option<f32>,
    /// Tracks whether the playhead `<|>` hover cursor (`MainTimeLine.qml` `setHoverCursor`) is active.
    pub playhead_hover_cursor_active: bool,
    pub playhead_hover_last_pointer: Option<Pos2>,
    /// Copied Timeline clip(s) held in memory for `Copy` / `Cut` / `Paste` shortcuts (`Ctrl+C/X/V`).
    pub clipboard_clips: Vec<TimelineClip>,
    /// J/K/L shuttle speed multiplier (`0.0` = idle/normal, `-1/-2/-4` = reverse, `+2/+4` = fast forward).
    pub shuttle_speed: f32,
    /// Tracks Editor window fullscreen toggle state for `Ctrl+Shift+F` / `Ctrl+F` / `Esc`.
    pub fullscreen_active: bool,
    /// Active CapCut 10.0 Social Media Preview safe-area overlay (`PlayerSafeAreaViewModel`).
    pub player_safe_area: PlayerSocialSafeArea,
    /// Operator 5% / 10% title/action safe-area white guide frame (`PlayerSafeArea.qml:40-63`).
    pub player_operator_safe_area: bool,
    /// Active CapCut 10.0 Player playback quality (`previewQualityInfo`: Full / High / Medium / Low).
    pub player_quality: PlayerPlaybackQuality,
    /// Active CapCut 10.0 Player zoom percentage (`50%..=400%`, default `100%`).
    pub player_zoom: PlayerZoomPct,
    /// Currently open popup attached to the Player bottom control bar (mutually exclusive).
    pub player_bar_popup: Option<PlayerBarPopup>,
    /// Lazily rasterized CapCut 10.0 `144×256` portrait social safe-area masks
    /// (`[TikTok, YouTube Shorts, Instagram Reels]`, `360×640` RGBA + `#60000000` DropShadow).
    pub safe_area_mask_textures: [Option<egui::TextureHandle>; 3],
    /// Normalized viewport pan offset (`x, y in [-1.0..=1.0]`) driven by CapCut's `MiniMapView`
    /// when `player_zoom > 100%`; automatically resets to `(0, 0)` when `zoom <= 100%`.
    pub player_pan_norm: Vec2,
    /// Active CapCut 10.0 Player Fullscreen Preview mode (`Player.qml:938` `videoEntity.showFullScreen(true)`
    /// + floating `FullScreenToolBar.qml` over a pure `#000000` full-screen stage).
    pub player_fullscreen_active: bool,
    /// Saved OS window fullscreen state (`ba_full_screen`) before entering Player Fullscreen.
    pub player_fullscreen_prev_window_fs: bool,
    /// Timestamp (`ui.input().time`) of the latest pointer/key activity in Player Fullscreen for
    /// CapCut's `1000ms` (`VECreator.dll:0x1823ce92e`) `FullScreenToolBar` auto-hide timer.
    pub player_fullscreen_last_activity: f64,
    /// True while dragging the `FullScreenToolBar` seekbar (`FullScreenToolBar.qml:610`).
    pub player_fullscreen_seeking: bool,
    /// Active CapCut 10.0 `EditControl.qml` interactive transform drag (move / corner scale / rotate)
    /// and live cyan alignment snap guides (`EditPanel.qml:570-712`).
    player_edit_drag: Option<PlayerEditDragState>,
}

/// Active scale corner dot in CapCut 10.0 `EditControl.qml` (`dotRT`, `dotLB`, `dotRB`; `dotLT` is delete `×`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum PlayerEditCorner {
    Rt,
    Lb,
    Rb,
}

impl PlayerEditCorner {
    /// True for NW-SE diagonal (`dotRB` -> `+45° + clip_rot`), false for NE-SW (`dotRT`/`dotLB` -> `-45° + clip_rot`).
    /// Exact match to `EditControl.qml:1439-1446` (`_diagNWSE`) & `:1542`.
    #[must_use]
    const fn is_diag_nwse(self) -> bool {
        matches!(self, Self::Rb)
    }
}

/// Active cyan (`#00C1CD`) `1px` magnetic snap guide lines (`EditPanel.qml:579-711`).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
struct PlayerEditSnapGuides {
    line_l: bool,
    line_r: bool,
    line_t: bool,
    line_b: bool,
    line_v: bool,
    line_h: bool,
}

/// Active interaction mode inside CapCut 10.0 `EditControl.qml`.
#[derive(Debug, Clone)]
enum PlayerEditDragMode {
    Move {
        grab_offset: Vec2,
        press_pos: Pos2,
        moved: bool,
    },
    Scale {
        corner: PlayerEditCorner,
        start_pos: Pos2,
        center_pos: Pos2,
        offset_pos: Vec2,
        overturn: Vec2,
        start_scale_x: f32,
        start_scale_y: f32,
        moved: bool,
    },
    Rotate {
        center_pos: Pos2,
        last_vec: Vec2,
        base_deg: f32,
        unwrapped_delta_deg: f32,
        moved: bool,
    },
}

/// Persistent drag state for CapCut 10.0 Player canvas transform manipulation (`EditControl.qml`).
#[derive(Debug, Clone)]
struct PlayerEditDragState {
    clip_id: u64,
    undo_snapshot: Vec<TimelineClip>,
    mode: PlayerEditDragMode,
    guides: PlayerEditSnapGuides,
}

/// A Media card press recorded in `show_media_panel` that turns into a drag-out once the pointer
/// moves `>= 6px` (unselected card / right button) or leaves the card (selected card scrubbing).
#[derive(Debug, Clone, Copy)]
pub struct MediaDragCandidate {
    pub media_id: u64,
    pub press_pos: Pos2,
}

/// Active intra-timeline clip drag state (`MainTimeLineSegment.qml`: `6px` threshold, 2D free float,
/// `MainTimeLineHighlightTipsSegment` gray placeholder vs `MainTimeLineHighlightTipsTrack` cyan line).
#[derive(Debug, Clone, Copy)]
struct TimelineClipDragState {
    clip_id: u64,
    grab_offset_x: f32,
    grab_offset_y: f32,
    orig_clip_h: f32,
    press_pos: Pos2,
    active: bool,
    float_rect: Rect,
    target: Option<TimelineDragTarget>,
}

/// Active CapCut 10.0 `VECollectionView` marquee rubber-band multi-selection (`selectedBox`,
/// `4px` move threshold, `LVColor.White0A` fill / `LVColor.White1A` border, `r=2`, `Ctrl` additive).
#[derive(Debug, Clone)]
struct MediaMarqueeState {
    start_pos: Pos2,
    start_scroll_y: f32,
    current_pos: Pos2,
    active: bool,
    additive: bool,
    base_selection: Vec<u64>,
}

/// Active CapCut `MainTimeLine.qml` L604-768 marquee box multi-selection (`selectedBox`, `4px` move
/// threshold, live `boxSelectMouseDrag`, `Ctrl` additive mode, `bottomAdsorb` auto-scroll guard).
#[derive(Debug, Clone)]
struct TimelineMarqueeState {
    start_time_x: f32,
    start_screen_y: f32,
    start_scroll_y: f32,
    started_in_bottom_adsorb: bool,
    additive: bool,
    base_selection: Vec<u64>,
    active: bool,
    current_rect: Rect,
}

impl EditorUiState {
    /// Creates a fresh `EditorUiState` initialized with persisted or preserved keyboard shortcuts.
    #[must_use]
    pub fn with_shortcuts(shortcuts_state: crate::shortcuts_dialog::ShortcutsState) -> Self {
        Self {
            shortcuts_state,
            ..Self::default()
        }
    }

    fn show_toast(&mut self, msg: impl Into<String>, now: f64) {
        self.status_toast = Some((msg.into(), now));
    }

    /// Immediately stops any running playback engine (killing `ffmpeg` pipes in `< 0.1ms`).
    fn stop_playback(&mut self) {
        if let Some(mut pb) = self.playback.take() {
            pb.stop_nonblocking();
        }
        if let Some(mut tpb) = self.timeline_playback.take() {
            tpb.stop_nonblocking();
        }
        self.playback_clip_id = None;
    }

    /// Uploads a decoded frame into `player_live_texture`, reusing the GPU texture handle for the same asset.
    fn upload_player_frame(&mut self, ctx: &egui::Context, asset_id: u64, frame_img: egui::ColorImage) {
        match self.player_live_texture {
            Some((id, ref mut tex)) if id == asset_id => {
                tex.set(frame_img, egui::TextureOptions::LINEAR);
            }
            _ => {
                let tex = ctx.load_texture(
                    format!("ed_player_live_{asset_id}"),
                    frame_img,
                    egui::TextureOptions::LINEAR,
                );
                self.player_live_texture = Some((asset_id, tex));
            }
        }
    }

    /// Ensures `asset` has a 1:1 physical-pixel Lanczos-3 scrub cache matching the Player canvas.
    fn ensure_asset_scrub_cache(&mut self, asset: &ImportedMediaAsset, ctx: egui::Context) {
        let target_phys = if self.player_canvas_phys_size.0 >= 2 && self.player_canvas_phys_size.1 >= 2 {
            media_playback::compute_viewport_playback_dimensions(
                asset.width,
                asset.height,
                self.player_canvas_phys_size.0,
                self.player_canvas_phys_size.1,
            )
        } else {
            self.player_target_phys_size
        };
        self.scrub_cache.ensure_cached(asset, target_phys, ctx);
    }

    /// Synchronously swaps in the nearest cached scrub frame for `asset_id` at `target_secs`.
    /// Returns `true` when covered by `ScrubCacheManager` (avoiding redundant GPU uploads for the same frame).
    fn apply_cached_scrub_frame(
        &mut self,
        ctx: &egui::Context,
        asset_id: u64,
        target_secs: f64,
        max_delta_secs: f64,
    ) -> bool {
        let Some((cache_gen, frame_idx)) = self
            .scrub_cache
            .lookup_nearest_key(asset_id, target_secs, max_delta_secs)
        else {
            return false;
        };
        let same_frame_loaded = self.last_scrub_frame_key == Some((asset_id, cache_gen, frame_idx))
            && self
                .player_live_texture
                .as_ref()
                .is_some_and(|(id, _)| *id == asset_id);
        if same_frame_loaded {
            return true;
        }
        if let Some(img) = self.scrub_cache.frame_image(asset_id, cache_gen, frame_idx) {
            self.upload_player_frame(ctx, asset_id, img);
            self.last_scrub_frame_key = Some((asset_id, cache_gen, frame_idx));
            return true;
        }
        false
    }

    /// Drops any running playback engine and cached Player frames so the Player re-decodes cleanly.
    fn reset_player_cache(&mut self) {
        self.stop_playback();
        self.seek_worker.flush_and_cancel();
        self.scrub_cache.set_playback_active(false);
        self.player_live_texture = None;
        self.player_still_req_key = None;
        self.timeline_still_key = None;
        self.last_scrub_frame_key = None;
        self.last_fast_scrub_key = None;
        self.timeline_seek_dirty = false;
        self.audio_levels = [0.0, 0.0];
    }

    /// Returns a sender into the persistent realtime media-import event channel.
    fn media_import_sender(&mut self) -> mpsc::Sender<MediaImportEvent> {
        if let Some(ref tx) = self.media_import_tx {
            return tx.clone();
        }
        let (tx, rx) = mpsc::channel();
        self.media_import_tx = Some(tx.clone());
        self.media_import_rx = Some(rx);
        tx
    }

    /// Lazily rasterizes and caches CapCut 10.0's exact `144×256` portrait social safe-area SVG
    /// mask (`mask_tiktok.svg`, `mask_youtube.svg`, `mask_instagram.svg`) at `360×640` RGBA.
    fn social_safe_area_texture(
        &mut self,
        ctx: &egui::Context,
        social: PlayerSocialSafeArea,
    ) -> Option<egui::TextureId> {
        let idx = match social {
            PlayerSocialSafeArea::TikTok => 0,
            PlayerSocialSafeArea::YouTubeShorts => 1,
            PlayerSocialSafeArea::InstagramReels => 2,
            PlayerSocialSafeArea::None => return None,
        };
        let handle = self.safe_area_mask_textures[idx].get_or_insert_with(|| {
            let img = crate::safe_area_masks::rasterize_social_mask(idx, 360, 640);
            ctx.load_texture(
                format!("ed_player_safe_mask_{idx}"),
                img,
                egui::TextureOptions::LINEAR,
            )
        });
        Some(handle.id())
    }
}

/// Computed rectangles for the 4 docked editor panels inside `grid_rect`.
#[derive(Debug, Clone, Copy)]
pub struct EditorPanelRects {
    pub media: Rect,
    pub details: Rect,
    pub timeline: Rect,
    pub player: Rect,
    /// Interactive splitter gutters: `(horizontal_media_details, vertical_top_timeline, vertical_left_player)`.
    pub split_media_details: Rect,
    pub split_top_timeline: Rect,
    pub split_left_player: Rect,
}

/// Computes pixel-aligned docked panel rects matching CapCut `EditorLayout.qml`
/// (`layout_vertical.svg`, `layout_default.svg`, `layout_media.svg`, `layout_adjustment.svg`).
#[must_use]
pub fn compute_panel_rects(grid: Rect, state: &EditorWorkspaceState) -> EditorPanelRects {
    let gap = EditorLayoutMetrics::PANEL_GAP;
    let avail_h = (grid.height() - gap).max(240.0);
    let top_h = (avail_h * state.top_timeline_ratio.clamp(0.32, 0.72))
        .round()
        .clamp(220.0, (avail_h - 150.0).max(220.0));
    let top_max_y = grid.min.y + top_h;
    let timeline_min_y = top_max_y + gap;

    match state.layout_mode {
        EditorLayoutMode::Vertical => {
            let avail_w = (grid.width() - gap).max(300.0);
            let left_w = (avail_w * state.left_column_ratio.clamp(0.48, 0.78))
                .round()
                .clamp(420.0, (avail_w - 220.0).max(420.0));
            let left_max_x = grid.min.x + left_w;
            let player_min_x = left_max_x + gap;

            let top_avail_w = (left_w - gap).max(200.0);
            let media_w = (top_avail_w * state.media_details_ratio.clamp(0.32, 0.68))
                .round()
                .clamp(220.0, (top_avail_w - 200.0).max(220.0));
            let media_max_x = grid.min.x + media_w;
            let details_min_x = media_max_x + gap;

            EditorPanelRects {
                media: Rect::from_min_max(grid.min, Pos2::new(media_max_x, top_max_y)),
                details: Rect::from_min_max(
                    Pos2::new(details_min_x, grid.min.y),
                    Pos2::new(left_max_x, top_max_y),
                ),
                timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, timeline_min_y),
                    Pos2::new(left_max_x, grid.max.y),
                ),
                player: Rect::from_min_max(
                    Pos2::new(player_min_x, grid.min.y),
                    grid.max,
                ),
                split_media_details: Rect::from_min_max(
                    Pos2::new(media_max_x, grid.min.y),
                    Pos2::new(details_min_x, top_max_y),
                ),
                split_top_timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, top_max_y),
                    Pos2::new(left_max_x, timeline_min_y),
                ),
                split_left_player: Rect::from_min_max(
                    Pos2::new(left_max_x, grid.min.y),
                    Pos2::new(player_min_x, grid.max.y),
                ),
            }
        }
        EditorLayoutMode::Default | EditorLayoutMode::Generative => {
            let avail_w = (grid.width() - 2.0 * gap).max(360.0);
            let media_frac = if state.layout_mode == EditorLayoutMode::Generative {
                0.42
            } else {
                0.32
            };
            let details_frac = if state.layout_mode == EditorLayoutMode::Generative {
                0.24
            } else {
                0.28
            };
            let media_w = (avail_w * media_frac).round().max(220.0);
            let details_w = (avail_w * details_frac).round().max(210.0);
            let media_max_x = grid.min.x + media_w;
            let player_min_x = media_max_x + gap;
            let details_min_x = (grid.max.x - details_w).max(player_min_x + 180.0);
            let player_max_x = details_min_x - gap;

            EditorPanelRects {
                media: Rect::from_min_max(grid.min, Pos2::new(media_max_x, top_max_y)),
                player: Rect::from_min_max(
                    Pos2::new(player_min_x, grid.min.y),
                    Pos2::new(player_max_x, top_max_y),
                ),
                details: Rect::from_min_max(
                    Pos2::new(details_min_x, grid.min.y),
                    Pos2::new(grid.max.x, top_max_y),
                ),
                timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, timeline_min_y),
                    grid.max,
                ),
                split_media_details: Rect::from_min_max(
                    Pos2::new(media_max_x, grid.min.y),
                    Pos2::new(player_min_x, top_max_y),
                ),
                split_top_timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, top_max_y),
                    Pos2::new(grid.max.x, timeline_min_y),
                ),
                split_left_player: Rect::from_min_max(
                    Pos2::new(player_max_x, grid.min.y),
                    Pos2::new(details_min_x, top_max_y),
                ),
            }
        }
        EditorLayoutMode::Media => {
            // `layout_media.svg`: full-height Left Media; Top-Right Player | Details; Bottom-Right Timeline.
            let avail_w = (grid.width() - gap).max(300.0);
            let media_w = (avail_w * 0.34).round().clamp(260.0, (avail_w - 420.0).max(260.0));
            let media_max_x = grid.min.x + media_w;
            let right_min_x = media_max_x + gap;
            let right_w = (grid.max.x - right_min_x - gap).max(200.0);
            let player_w = (right_w * 0.52).round().max(180.0);
            let player_max_x = right_min_x + player_w;
            let details_min_x = player_max_x + gap;

            EditorPanelRects {
                media: Rect::from_min_max(grid.min, Pos2::new(media_max_x, grid.max.y)),
                player: Rect::from_min_max(
                    Pos2::new(right_min_x, grid.min.y),
                    Pos2::new(player_max_x, top_max_y),
                ),
                details: Rect::from_min_max(
                    Pos2::new(details_min_x, grid.min.y),
                    Pos2::new(grid.max.x, top_max_y),
                ),
                timeline: Rect::from_min_max(
                    Pos2::new(right_min_x, timeline_min_y),
                    grid.max,
                ),
                split_media_details: Rect::from_min_max(
                    Pos2::new(media_max_x, grid.min.y),
                    Pos2::new(right_min_x, grid.max.y),
                ),
                split_top_timeline: Rect::from_min_max(
                    Pos2::new(right_min_x, top_max_y),
                    Pos2::new(grid.max.x, timeline_min_y),
                ),
                split_left_player: Rect::from_min_max(
                    Pos2::new(player_max_x, grid.min.y),
                    Pos2::new(details_min_x, top_max_y),
                ),
            }
        }
        EditorLayoutMode::Attributes => {
            // `layout_adjustment.svg`: full-height Right Details; Top-Left Media | Player; Bottom-Left Timeline.
            let avail_w = (grid.width() - gap).max(300.0);
            let left_w = (avail_w * state.left_column_ratio.clamp(0.48, 0.78))
                .round()
                .clamp(420.0, (avail_w - 240.0).max(420.0));
            let left_max_x = grid.min.x + left_w;
            let details_min_x = left_max_x + gap;

            let top_avail_w = (left_w - gap).max(200.0);
            let media_w = (top_avail_w * state.media_details_ratio.clamp(0.32, 0.68))
                .round()
                .clamp(220.0, (top_avail_w - 200.0).max(220.0));
            let media_max_x = grid.min.x + media_w;
            let player_min_x = media_max_x + gap;

            EditorPanelRects {
                media: Rect::from_min_max(grid.min, Pos2::new(media_max_x, top_max_y)),
                player: Rect::from_min_max(
                    Pos2::new(player_min_x, grid.min.y),
                    Pos2::new(left_max_x, top_max_y),
                ),
                timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, timeline_min_y),
                    Pos2::new(left_max_x, grid.max.y),
                ),
                details: Rect::from_min_max(
                    Pos2::new(details_min_x, grid.min.y),
                    grid.max,
                ),
                split_media_details: Rect::from_min_max(
                    Pos2::new(media_max_x, grid.min.y),
                    Pos2::new(player_min_x, top_max_y),
                ),
                split_top_timeline: Rect::from_min_max(
                    Pos2::new(grid.min.x, top_max_y),
                    Pos2::new(left_max_x, timeline_min_y),
                ),
                split_left_player: Rect::from_min_max(
                    Pos2::new(left_max_x, grid.min.y),
                    Pos2::new(details_min_x, grid.max.y),
                ),
            }
        }
    }
}

/// Pure CapCut 9.9 REA classification of whether a pointer press clears the Media bin selection
/// (`VECollectionView.qml:217`, `LocalMediaImport2.qml:1843-1857,3214`, `MainTimeLine.qml:690`,
/// `VECreator.dll` `ResourceGlobalSelect::unselectResources` `0x2487940`).
///
/// - **Deselects**: blank area of the Media grid (left or right click outside cards/handles),
///   blank gap in the Media toolbar between `[Record]` and `[Search]`, and left-click in Timeline.
/// - **Keeps selection**: `Details` panel (`DraftInspectorProjectConfig.qml`), `Player` panel,
///   Title Bar, Media toolbar buttons, `AI clipper` bar, Media card/handles, left tree empty space,
///   and any floating popup/dialog (`Menu`, `Layout`, `Import`, `Sort`, `Filter`, `Modify`, `EditPilot`).
#[allow(clippy::too_many_arguments)]
fn classify_media_deselect_click(
    pos: Pos2,
    is_primary: bool,
    is_secondary: bool,
    media_grid_rect: Rect,
    media_toolbar_gap: Rect,
    timeline_rect: Rect,
    hit_any_media_card: bool,
    over_floating_popup: bool,
) -> bool {
    if over_floating_popup || (!is_primary && !is_secondary) {
        return false;
    }
    if media_grid_rect.contains(pos) && !hit_any_media_card {
        return true;
    }
    if is_primary && media_toolbar_gap.is_positive() && media_toolbar_gap.contains(pos) {
        return true;
    }
    if is_primary && timeline_rect.contains(pos) {
        return true;
    }
    false
}

/// CapCut 9.9 REA-verified Media card click/drag outcome
/// (`VEDataItem.qml` + `ResourceInfoView.qml` L622-630 + `MediaInfoViewModel::checkPreviewClicked`
/// `0x1820407a0` + `MediaInfoViewModel::clicked` `0x1820413e0` -> `vtable[0x288]` `0x18203d5c0`).
#[derive(Debug, Clone, Copy, PartialEq)]
enum MediaCardClickOutcome {
    /// Unselected card clicked: `checkPreviewClicked` early-returns (`!isSelected()`), then
    /// `clicked` selects the clip, seeks to `in_secs` (`0.0` if untrimmed), and starts auto-play
    /// (`feature_gray_config.enable_auto_play_for_preview == true`, `lambda_body_182039bc0`).
    SelectAndAutoPlay { target_secs: f64, auto_play: bool },
    /// Already-selected card clicked inside thumbnail: `checkPreviewClicked` seeks to clicked `x`,
    /// resets rough-cut range to `(0.0, 1.0)` if clicked outside `[in_ratio, out_ratio]`
    /// (`checkInRoughCut` `0x182040cb0`), and preserves playing state (`abtest_auto_play_enable_for_seek`).
    SeekSelected {
        target_secs: f64,
        reset_trim: bool,
        keep_playing: bool,
    },
    /// Already-selected card (or trim handle) dragged across thumbnail to scrub playhead.
    ScrubSelected { target_secs: f64, immediate: bool },
}

#[allow(clippy::too_many_arguments)]
fn resolve_media_card_interaction(
    was_selected: bool,
    was_playing: bool,
    is_photo: bool,
    duration_secs: f64,
    in_ratio: f32,
    out_ratio: f32,
    thumb_rect: Rect,
    pointer_pos: Option<Pos2>,
    clicked: bool,
    dragged: bool,
    drag_stopped: bool,
) -> Option<MediaCardClickOutcome> {
    if !was_selected {
        if clicked {
            let target_secs = if is_photo {
                0.0
            } else {
                (in_ratio.clamp(0.0, 1.0) as f64) * duration_secs.max(0.0)
            };
            return Some(MediaCardClickOutcome::SelectAndAutoPlay {
                target_secs,
                auto_play: !is_photo,
            });
        }
        return None;
    }

    if is_photo {
        return None;
    }

    if clicked {
        let p = pointer_pos?;
        if !thumb_rect.contains(p) {
            return None;
        }
        let raw_ratio = ((p.x - thumb_rect.min.x) / thumb_rect.width().max(1.0)).clamp(0.0, 1.0);
        let reset_trim =
            (in_ratio > 0.0 || out_ratio < 1.0) && (raw_ratio < in_ratio || raw_ratio > out_ratio);
        return Some(MediaCardClickOutcome::SeekSelected {
            target_secs: (raw_ratio as f64) * duration_secs.max(0.0),
            reset_trim,
            keep_playing: was_playing,
        });
    }

    // In CapCut 9.9 (`VEDataItem.qml` + `ResourceInfoView.qml`), dragging the card body starts
    // Drag-and-Drop (`Qt.CopyAction`) even on an already-selected card; rough-cut scrubbing happens
    // only on the left/right outside trim handles (`leftSliderArea` / `rightSliderArea`).
    let _ = (dragged, drag_stopped);
    None
}

/// Exact CapCut `ResourceInfoView.qml` L546-574 hover `+` (`importBtn`, `18×18`) button rect.
fn compute_media_add_btn_rect(thumb_rect: Rect, sel_rect: Rect, is_selected: bool) -> Rect {
    const SIZE: f32 = 18.0;
    const MARGIN: f32 = 4.0;
    const HANDLE_W: f32 = 3.0;
    let min_y = (thumb_rect.max.y - MARGIN - SIZE).round();
    let min_x = if !is_selected {
        (thumb_rect.max.x - MARGIN - SIZE).round()
    } else if sel_rect.width() >= SIZE + 2.0 * MARGIN {
        (sel_rect.max.x - MARGIN - SIZE).round()
    } else if (thumb_rect.max.x - sel_rect.max.x) > SIZE + 2.0 * MARGIN {
        (sel_rect.max.x + MARGIN).round()
    } else {
        (sel_rect.min.x - HANDLE_W - MARGIN - SIZE).round()
    };
    Rect::from_min_size(Pos2::new(min_x, min_y), Vec2::splat(SIZE))
}

/// Exact CapCut `ResourceInfoView.qml` L60-72 white vertical seek axle (`playLine`) x-coordinate.
fn compute_media_playline_x(
    thumb_rect: Rect,
    progress: f32,
    is_playing: bool,
    during_rough_cut: bool,
) -> Option<f32> {
    if during_rough_cut {
        return None;
    }
    if !((progress > 0.001 || is_playing) && progress < 0.999) {
        return None;
    }
    let raw_x = thumb_rect.min.x + progress.clamp(0.0, 1.0) * thumb_rect.width();
    Some(raw_x.clamp(thumb_rect.min.x + 2.0, thumb_rect.max.x - 2.0))
}

/// Renders the full CapCut 9.9-matched Editor workspace inside `ui` and returns any navigation command.
#[allow(clippy::too_many_arguments)]
pub fn show_editor_workspace(
    ui: &mut egui::Ui,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    brand_mark: Option<&egui::TextureHandle>,
    sidebar_icons: &SidebarIconTextures,
    editor_icons: &mut EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    is_maximized: bool,
) -> Option<EditorCommand> {
    editor_icons.ensure_scale(ui.ctx());
    ui.ctx().set_cursor_image(None);
    poll_media_imports_and_playback(ui, state, ui_state);
    let full = ui.max_rect();
    if ui_state.player_fullscreen_active {
        show_player_fullscreen_overlay(ui, full, state, ui_state, editor_icons, cleartype_text);
        return None;
    }
    ui.painter().rect_filled(full, CornerRadius::ZERO, rgb(EditorPalette::WINDOW_BG));

    // Reset per-frame CapCut REA deselection tracking before rendering titlebar/popups/panels.
    ui_state.media_click_deselect_requested = false;
    let pointer_over_voiceover = ui
        .input(|i| i.pointer.latest_pos().or_else(|| i.pointer.interact_pos()))
        .is_some_and(|p| ui_state.voiceover_dialog.contains_point(p));
    ui_state.media_click_over_popup = ui_state.modify_dialog_open
        || ui_state.shortcuts_dialog_open
        || ui_state.linkage_dialog_open
        || pointer_over_voiceover;

    let mut command: Option<EditorCommand> = None;

    // 1. Custom 36px Editor Title Bar (`MainWindowStyleTitleBar.qml`).
    let titlebar_rect = Rect::from_min_size(
        full.min,
        Vec2::new(full.width(), EditorLayoutMetrics::TITLEBAR_HEIGHT),
    );
    show_title_bar(
        ui,
        titlebar_rect,
        state,
        ui_state,
        brand_mark,
        sidebar_icons,
        editor_icons,
        cleartype_text,
        is_maximized,
        &mut command,
    );

    // 2. Docked Panel Grid (`MainWindow.qml`: margins 8 left/right/bottom, top = 36).
    let m = EditorLayoutMetrics::OUTER_MARGIN;
    let grid = Rect::from_min_max(
        Pos2::new(full.min.x + m, titlebar_rect.max.y),
        Pos2::new((full.max.x - m).max(full.min.x + 320.0), (full.max.y - m).max(titlebar_rect.max.y + 200.0)),
    );
    let rects = compute_panel_rects(grid, state);

    // Interactive resize splitters in the 6px dark gaps.
    handle_panel_splitters(ui, grid, &rects, state);

    // CapCut `VEDataItem.qml` drag-out: promote a pending Media card press into a single or
    // multi-item drag once the pointer moves `>= 6px` (preserving multi-selection when dragging a selected card).
    update_media_drag_state(ui, state, ui_state);

    // 3. Render the 4 docked panels.
    show_media_panel(ui, rects.media, state, ui_state, editor_icons, cleartype_text);
    let marquee_dragging = ui_state.timeline_marquee.as_ref().is_some_and(|m| m.active);
    if state.selected_timeline_clip().is_some() && !marquee_dragging {
        // `DraftInspectorVideo.qml` replaces `Details` while a Timeline video clip is selected
        // (staying on `Project | Details` while actively dragging a marquee box, matching CapCut).
        video_inspector::show_video_inspector_panel(
            ui,
            rects.details,
            state,
            &mut ui_state.video_inspector_scroll_y,
            &mut ui_state.video_inspector_tab_scroll_x,
            editor_icons,
            cleartype_text,
        );
    } else if !state.timeline_clips.is_empty() {
        // `FunctionAssistantIndependentView.qml`: `Project | Details` tabs once Timeline has clips.
        let mut proj_toast = None;
        if let Some(body_rect) = project_inspector::show_project_inspector_panel(
            ui,
            rects.details,
            state,
            &mut ui_state.project_inspector_scroll_y,
            editor_icons,
            cleartype_text,
            &mut proj_toast,
        ) {
            show_details_body(ui, body_rect, state, ui_state, editor_icons, cleartype_text);
        }
        if let Some(msg) = proj_toast {
            ui_state.show_toast(msg, ui.input(|i| i.time));
        }
    } else {
        show_details_panel(ui, rects.details, state, ui_state, editor_icons, cleartype_text);
    }
    show_timeline_panel(ui, rects.timeline, state, ui_state, editor_icons, cleartype_text);
    show_player_panel(ui, rects.player, state, ui_state, editor_icons, cleartype_text);

    // 4. Floating bottom-right `EditPilot` capsule (`CommonAgentCollapsedBubble.qml`):
    // temporarily hidden until needed so it never overlaps the Player transport controls.
    const SHOW_EDITPILOT_PILL: bool = false;
    if SHOW_EDITPILOT_PILL {
        show_editpilot_pill(ui, full, ui_state, editor_icons, cleartype_text);
    }

    // Media drag-out feedback + drop onto the Timeline (`VEDataItem.qml` `Qt.CopyAction`,
    // `DragEffect.qml` `72×72` cover + `20×20` `#00C1CD` count badge, and `MainTimeLineFollowSegments.qml`).
    // Placed after all panels/overlays so nothing overrides the native `DragCopyCursor` (`arrow + 9×9 [+]`)
    // or paints above the floating drag cover.
    if let Some(drag_id) = ui_state.dragging_media_id {
        let drag_ids: Vec<u64> = if ui_state.dragging_media_ids.is_empty() {
            vec![drag_id]
        } else {
            ui_state.dragging_media_ids.clone()
        };
        let timeline_drop = Rect::from_min_max(
            Pos2::new(
                rects.timeline.min.x,
                rects.timeline.min.y + EditorLayoutMetrics::TIMELINE_TOOLBAR_HEIGHT,
            ),
            rects.timeline.max,
        );
        let (pointer, released, cancel) = ui.input(|i| {
            (
                i.pointer.latest_pos(),
                !i.pointer.any_down(),
                i.key_pressed(egui::Key::Escape),
            )
        });
        let over_timeline = pointer.is_some_and(|p| timeline_drop.contains(p));
        let over_media = pointer.is_some_and(|p| rects.media.contains(p));
        if cancel {
            ui_state.dragging_media_id = None;
            ui_state.dragging_media_ids.clear();
            ui_state.pending_timeline_drop = None;
        } else if released {
            ui_state.dragging_media_id = None;
            ui_state.dragging_media_ids.clear();
            let drop_target = ui_state.pending_timeline_drop.take();
            if over_timeline {
                let batch: Vec<(u64, f32, f32)> = drag_ids
                    .iter()
                    .map(|&id| {
                        let (in_r, out_r) = ui_state
                            .media_trim_ranges
                            .get(&id)
                            .copied()
                            .unwrap_or((0.0, 1.0));
                        (id, in_r, out_r)
                    })
                    .collect();
                let saved_hms = media_import::local_time_hms();
                let prev_overlay_count = state.overlay_track_count();
                let added = match drop_target {
                    Some(TimelineDragTarget::InsertOverlayTrack {
                        insert_track_index,
                        start_secs,
                        ..
                    }) => state.add_media_batch_to_timeline_on_track(
                        &batch,
                        insert_track_index,
                        start_secs,
                        true,
                        saved_hms,
                    ),
                    Some(TimelineDragTarget::ExistingTrack {
                        track_index,
                        start_secs,
                        ..
                    }) => state.add_media_batch_to_timeline_on_track(
                        &batch,
                        track_index,
                        start_secs,
                        false,
                        saved_hms,
                    ),
                    None => state.add_media_batch_to_timeline(&batch, saved_hms),
                };
                if !added.is_empty() {
                    if matches!(
                        drop_target,
                        Some(TimelineDragTarget::InsertOverlayTrack {
                            insert_track_index,
                            ..
                        }) if insert_track_index > prev_overlay_count
                    ) {
                        ui_state.timeline_scroll_y = 0.0;
                    }
                    ui_state.reset_player_cache();
                    for &(id, _, _) in &batch {
                        if let Some(asset) = state.media_by_id(id) {
                            ui_state.ensure_asset_scrub_cache(asset, ui.ctx().clone());
                        }
                    }
                }
            }
        } else {
            if over_timeline || over_media {
                ui.ctx()
                    .set_cursor_image(Some(editor_icons.cursor_drag_copy.clone()));
            } else {
                ui.ctx().set_cursor_image(None);
                ui.ctx().set_cursor_icon(CursorIcon::NoDrop);
            }
            if let Some(p) = pointer {
                if !over_timeline {
                    paint_media_drag_preview(ui, p, drag_id, drag_ids.len(), ui_state, cleartype_text);
                }
            }
            ui.ctx().request_repaint();
        }
    }

    // 5. Optional Modify Project Settings & Shortcuts modal dialogs.
    if ui_state.modify_dialog_open {
        show_modify_dialog(ui, full, state, ui_state, editor_icons, cleartype_text);
    }
    if ui_state.shortcuts_dialog_open {
        let sc_now = ui.input(|i| i.time);
        crate::shortcuts_dialog::show_shortcuts_dialog(
            ui,
            full,
            ui_state,
            editor_icons,
            cleartype_text,
            sc_now,
        );
    }
    if ui_state.linkage_dialog_open {
        let draft = ui_state
            .linkage_dialog_draft
            .get_or_insert(state.timeline.linkage_settings);
        match crate::linkage_dialog::show_linkage_settings_dialog(
            ui,
            full,
            draft,
            &mut ui_state.linkage_overlay_frame_tex,
            editor_icons,
            cleartype_text,
        ) {
            crate::linkage_dialog::LinkageDialogOutcome::Open => {}
            crate::linkage_dialog::LinkageDialogOutcome::Confirmed => {
                if let Some(committed) = ui_state.linkage_dialog_draft.take() {
                    state.timeline.linkage_settings = committed;
                }
                ui_state.linkage_dialog_open = false;
            }
            crate::linkage_dialog::LinkageDialogOutcome::Canceled => {
                ui_state.linkage_dialog_draft = None;
                ui_state.linkage_dialog_open = false;
            }
        }
    }
    if ui_state.voiceover_dialog.open {
        let (vo_now, vo_dt) = ui.input(|i| (i.time, i.stable_dt.clamp(0.0, 0.25)));
        let vo_outcome = crate::voiceover_dialog::show_voiceover_dialog(
            ui,
            full,
            &mut ui_state.voiceover_dialog,
            state.timeline_playhead_secs,
            Some(state.details.projects_root.as_str()),
            editor_icons,
            cleartype_text,
            vo_now,
            vo_dt,
        );
        if let Some(rec) = vo_outcome.recorded {
            let ts = media_import::local_time_hms();
            if let Some((vo_mid, _)) = state.add_recorded_voiceover(
                rec.path,
                rec.file_name,
                rec.duration_secs,
                rec.start_secs,
                ts,
            ) {
                if !rec.waveform_peaks.is_empty() {
                    ui_state.media_waveforms.insert(vo_mid, rec.waveform_peaks);
                }
                ui_state.reset_player_cache();
            }
        }
        if let Some(msg) = vo_outcome.toast {
            ui_state.show_toast(&msg, vo_now);
        }
        sync_track_live_audio(state, ui_state);
    }

    // CapCut 9.9 REA deselection rules (`VECreator.dll` `ResourceGlobalSelect::unselectResources`
    // + `VECollectionView.qml:217` + `LocalMediaImport2.qml:871,1843,3214` + `MainTimeLine.qml:690`):
    // - Clicking inside Timeline (`MainTimeLineCanvasModelImpl` / `MainTimeLineToolBarModelImpl`),
    // - Clicking blank Media grid or the empty gap between `[Record]` and `[Search]`,
    // - Or switching away from `Media > Import > Media` (`onVisibleChanged`)
    // clears selection and restores `"Player-Timeline 01"`.
    // Clicking `Details`, `Player`, Title Bar, Media toolbar buttons, `AI clipper`, or any popup
    // preserves selection exactly like CapCut.
    if ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| rects.timeline.contains(p))
    }) {
        ui_state.media_click_deselect_requested = true;
    }
    let media_grid_visible = state.active_media_tab == MediaMainTab::Media
        && state.selected_tree_child == MediaTreeChild::Media
        && !state.imported_media.is_empty();
    let media_marquee_active = ui_state.media_marquee.as_ref().is_some_and(|m| m.active);
    if state.has_media_selection()
        && !media_marquee_active
        && (!media_grid_visible
            || (ui_state.media_click_deselect_requested && !ui_state.media_click_over_popup))
    {
        let was_previewing = state.selected_media_id.is_some();
        state.clear_media_selection();
        if was_previewing {
            state.is_playing = false;
            state.preview_time_secs = 0.0;
            ui_state.reset_player_cache();
        }
    }

    // 6. Subtle non-blocking status toast (auto-fades after 2.4s).
    show_status_toast(ui, full, ui_state, cleartype_text);

    command
}

/// CapCut 10.0 `VECollectionView` marquee rubber-band box (`selectedBox` `LVColor.White0A` fill
/// `#363636` over `#262626`, `LVColor.White1A` border `#3E3E3E`, `radius: 2`, `4px` move threshold).
const MEDIA_MARQUEE_THRESHOLD_PX: f32 = 4.0;
const MEDIA_MARQUEE_FILL: Color32 = Color32::from_rgba_premultiplied(22, 22, 22, 22);
const MEDIA_MARQUEE_BORDER: Color32 = Color32::from_rgba_premultiplied(32, 32, 32, 32);

/// Computes visible-order selected media IDs intersected by `box_rect` (or additive `Ctrl` union).
fn compute_media_marquee_selected_ids(
    box_rect: Rect,
    card_entries: &[(u64, Rect)],
    additive: bool,
    base_selection: &[u64],
) -> Vec<u64> {
    let mut out = Vec::new();
    if additive {
        for &id in base_selection {
            if !out.contains(&id) {
                out.push(id);
            }
        }
    }
    for &(id, rect) in card_entries {
        if rect.intersects(box_rect) && !out.contains(&id) {
            out.push(id);
        }
    }
    out
}

/// Promotes a recorded Media card press into a single or multi-item drag-out (`VEDataItem.qml` +
/// Qt DnD threshold). Dragging any already-selected card drags ALL currently selected media items
/// in grid order (`DragEffect.qml` `dragEffectCount`).
fn update_media_drag_state(
    ui: &egui::Ui,
    state: &EditorWorkspaceState,
    ui_state: &mut EditorUiState,
) {
    let Some(c) = ui_state.media_drag_candidate else {
        return;
    };
    let (any_down, pos) = ui.input(|i| (i.pointer.any_down(), i.pointer.latest_pos()));
    if !any_down {
        ui_state.media_drag_candidate = None;
        return;
    }
    let Some(p) = pos else {
        return;
    };
    if should_start_media_drag(&c, p) {
        let selected = state.selected_media_ids_effective();
        let batch = if selected.len() > 1 && selected.contains(&c.media_id) {
            selected
        } else {
            vec![c.media_id]
        };
        ui_state.dragging_media_id = Some(c.media_id);
        ui_state.dragging_media_ids = batch;
        ui_state.media_drag_candidate = None;
    }
}

/// Pure drag-start rule (`VEDataItem.qml` `LongPressMouseArea` + Qt DnD drag distance):
/// starts Drag-and-Drop after `6px` movement on any card (unselected or already-selected).
fn should_start_media_drag(c: &MediaDragCandidate, pointer: Pos2) -> bool {
    pointer.distance(c.press_pos) >= 6.0
}

/// Exact CapCut 9.9 `grabDragger` floating drag cover rect (`70×70`, arrow tip at `+15,+51` so
/// the `9×9` `[+]` copy badge sits cleanly `1px` below the bottom cyan border).
fn compute_media_drag_preview_rect(pointer: Pos2) -> Rect {
    const SIZE: f32 = 70.0;
    let pos = Pos2::new((pointer.x - 15.0).round(), (pointer.y - 51.0).round());
    Rect::from_min_size(pos, Vec2::splat(SIZE))
}

/// CapCut 10.0 `DragEffect.qml:83-99` (`VECreator.dll`) top-right `20×20` `#00C1CD` multi-drag
/// count circle overlapping the `cover` corner (`80×80` container with cover at `(0, 8)` -> badge
/// top-right at `(cover.max.x - 12, cover.min.y - 8)`, center `(cover.max.x - 2, cover.min.y + 2)`).
fn compute_media_drag_badge_rect(cover: Rect) -> Rect {
    Rect::from_center_size(
        Pos2::new((cover.max.x - 2.0).round(), (cover.min.y + 2.0).round()),
        Vec2::splat(20.0),
    )
}

/// Computes side-by-side sequential segment rectangles on the Timeline for multi-media drag
/// feedback (`MainTimeLineFollowSegments.qml` ghost bars with `gap = 1.0` and
/// `MainTimeLineHighlightTipsSegment.qml` main-track rounded placeholders with `gap = 0.0`).
fn compute_multi_drag_segment_rects(
    start_x: f32,
    y: f32,
    height: f32,
    durs_secs: &[f64],
    px_per_sec: f32,
    gap: f32,
) -> Vec<Rect> {
    let mut rects = Vec::with_capacity(durs_secs.len());
    let mut cum_secs = 0.0_f64;
    let mut cursor_x = start_x.round();
    for (idx, &dur) in durs_secs.iter().enumerate() {
        cum_secs += dur.max(0.1);
        let next_x = (start_x + (cum_secs as f32) * px_per_sec).round();
        let right_x = if idx + 1 < durs_secs.len() {
            (next_x - gap).max(cursor_x + 8.0)
        } else {
            next_x.max(cursor_x + 8.0)
        };
        rects.push(Rect::from_min_max(
            Pos2::new(cursor_x, y),
            Pos2::new(right_x, y + height),
        ));
        cursor_x = right_x + gap;
    }
    rects
}

/// Floating drag cover (`r=8`, `2px #00C1CD` border, center-cropped thumbnail) plus CapCut 10.0
/// `DragEffect.qml` top-right `20×20` `#00C1CD` count circle (`"2"`, `"3"`, ...) when `drag_count > 1`.
fn paint_media_drag_preview(
    ui: &egui::Ui,
    pointer: Pos2,
    media_id: u64,
    drag_count: usize,
    ui_state: &EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let cover = compute_media_drag_preview_rect(pointer);
    let badge = compute_media_drag_badge_rect(cover);
    let area_min = Pos2::new(cover.min.x, badge.min.y.min(cover.min.y));
    let area_max = Pos2::new(badge.max.x.max(cover.max.x), cover.max.y);
    let area_size = area_max - area_min;
    egui::Area::new(egui::Id::NULL.with("ed_media_drag_preview"))
        .order(egui::Order::Tooltip)
        .fixed_pos(area_min)
        .interactable(false)
        .show(ui.ctx(), |ui| {
            let (area_rect, _) = ui.allocate_exact_size(area_size, Sense::hover());
            let offset = area_rect.min - area_min;
            let rect = cover.translate(offset);
            ui.painter()
                .rect_filled(rect, CornerRadius::same(8), Color32::from_rgb(0x3B, 0x3B, 0x3B));
            if let Some(tex) = ui_state.media_textures.get(&media_id) {
                let ts = tex.resolution_vec2();
                if ts.x > 0.0 && ts.y > 0.0 {
                    let aspect = ts.x / ts.y;
                    let uv = if aspect > 1.0 {
                        let w = 1.0 / aspect;
                        Rect::from_min_max(Pos2::new(0.5 - w * 0.5, 0.0), Pos2::new(0.5 + w * 0.5, 1.0))
                    } else {
                        let h = aspect;
                        Rect::from_min_max(Pos2::new(0.0, 0.5 - h * 0.5), Pos2::new(1.0, 0.5 + h * 0.5))
                    };
                    egui::Image::from_texture((tex.id(), rect.size()))
                        .uv(uv)
                        .corner_radius(CornerRadius::same(8))
                        .paint_at(ui, rect);
                }
            }
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(8),
                Stroke::new(2.0, Color32::from_rgb(0x00, 0xC1, 0xCD)),
                StrokeKind::Inside,
            );
            if drag_count > 1 {
                let b = badge.translate(offset);
                let badge_bg = Color32::from_rgb(0x00, 0xC1, 0xCD);
                ui.painter().circle_filled(b.center(), 10.0, badge_bg);
                let count_label = drag_count.to_string();
                cleartype_text.paint_center_w(
                    ui,
                    b.center().round(),
                    &count_label,
                    11.5,
                    CtWeight::Medium,
                    Color32::WHITE,
                    badge_bg,
                );
            }
        });
}

/// Polls background media imports (from `GetOpenFileNameW` or OS drag-and-drop), uploads decoded
/// preview frames as GPU textures, and advances the preview playhead when playing.
/// Applies CapCut 10.0 post-import selection (`VECreator.dll` `0x182d890db`): single-file import
/// selects and previews the one item; multi-file batch import selects all items in the batch.
fn record_import_batch_selection(
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    batch_id: u64,
    batch_total: usize,
    asset_id: u64,
    saved_hms: String,
) {
    if batch_total <= 1 {
        ui_state.active_import_batch = None;
        state.select_imported_media_batch(vec![asset_id], saved_hms);
        return;
    }
    let collected = match ui_state.active_import_batch.take() {
        Some((prev_batch, _, mut ids)) if prev_batch == batch_id => {
            if !ids.contains(&asset_id) {
                ids.push(asset_id);
            }
            ids
        }
        _ => vec![asset_id],
    };
    state.select_imported_media_batch(collected.clone(), saved_hms);
    if collected.len() < batch_total {
        ui_state.active_import_batch = Some((batch_id, batch_total, collected));
    }
}

fn poll_media_imports_and_playback(
    ui: &egui::Ui,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
) {
    let mut events = Vec::new();
    if let Some(ref rx) = ui_state.media_import_rx {
        while let Ok(ev) = rx.try_recv() {
            events.push(ev);
        }
    }

    for ev in events {
        match ev {
            MediaImportEvent::Added(item) => {
                let batch_id = item.batch_id;
                let batch_total = item.batch_total;
                let job_id = item.job_id;
                let saved_hms = item.saved_hms.clone();
                let prev_selected = state.selected_media_id;
                let (id, is_new) = state.upsert_imported_media(
                    item.path,
                    item.file_name,
                    item.kind,
                    item.duration_secs,
                    item.width,
                    item.height,
                    item.fps,
                    item.saved_hms,
                );
                if is_new {
                    ui_state.media_import_jobs.insert(job_id, id);
                    if let Some(img) = item.preview_image {
                        let tex = ui.ctx().load_texture(
                            format!("ed_media_thumb_{id}"),
                            img,
                            egui::TextureOptions::LINEAR,
                        );
                        ui_state.media_textures.insert(id, tex);
                    }
                    ui_state.reset_player_cache();
                    if let Some(asset) = state.media_by_id(id) {
                        ui_state.ensure_asset_scrub_cache(asset, ui.ctx().clone());
                    }
                } else if prev_selected != Some(id) && batch_total <= 1 {
                    ui_state.reset_player_cache();
                }
                state.active_media_tab = MediaMainTab::Media;
                state.selected_tree_child = MediaTreeChild::Media;
                ui_state.media_import_menu_open = false;
                record_import_batch_selection(state, ui_state, batch_id, batch_total, id, saved_hms);
            }
            MediaImportEvent::AlreadyImported {
                batch_id,
                batch_total,
                path,
                saved_hms,
            } => {
                if let Some(existing_id) = state.find_imported_media_by_path(&path) {
                    let prev_selected = state.selected_media_id;
                    state.active_media_tab = MediaMainTab::Media;
                    state.selected_tree_child = MediaTreeChild::Media;
                    ui_state.media_import_menu_open = false;
                    record_import_batch_selection(
                        state,
                        ui_state,
                        batch_id,
                        batch_total,
                        existing_id,
                        saved_hms,
                    );
                    if batch_total <= 1 && prev_selected != Some(existing_id) {
                        ui_state.reset_player_cache();
                    }
                }
            }
            MediaImportEvent::Metadata {
                job_id,
                duration_secs,
                width,
                height,
                fps,
            } => {
                if let Some(&id) = ui_state.media_import_jobs.get(&job_id) {
                    state.update_imported_media_metadata(id, duration_secs, width, height, fps);
                    if state.selected_media_id == Some(id) {
                        ui_state.player_still_req_key = None;
                    }
                    if let Some(asset) = state.media_by_id(id) {
                        ui_state.ensure_asset_scrub_cache(asset, ui.ctx().clone());
                    }
                }
            }
            MediaImportEvent::PreviewFrame { job_id, image } => {
                if let Some(&id) = ui_state.media_import_jobs.get(&job_id) {
                    let tex = ui.ctx().load_texture(
                        format!("ed_media_thumb_{id}"),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    ui_state.media_textures.insert(id, tex);
                }
            }
            MediaImportEvent::Filmstrip { job_id, image } => {
                if let Some(&id) = ui_state.media_import_jobs.get(&job_id) {
                    let tex = ui.ctx().load_texture(
                        format!("ed_media_strip_{id}"),
                        image,
                        egui::TextureOptions::LINEAR,
                    );
                    ui_state.media_filmstrips.insert(id, tex);
                }
            }
            MediaImportEvent::Waveform { job_id, peaks } => {
                if let Some(&id) = ui_state.media_import_jobs.get(&job_id) {
                    ui_state.media_waveforms.insert(id, peaks);
                }
            }
        }
    }

    // Also support dragging media files straight onto the Editor window (non-blocking realtime ingest).
    let dropped_paths: Vec<std::path::PathBuf> = ui.input(|i| {
        i.raw
            .dropped_files
            .iter()
            .map(|f| f.path().to_path_buf())
            .collect()
    });
    if !dropped_paths.is_empty() {
        let tx = ui_state.media_import_sender();
        let existing_keys = state.imported_media_path_keys();
        media_import::load_media_paths_async(dropped_paths, existing_keys, tx, ui.ctx().clone());
    }

    // Dynamic live shortcut dispatch reading `ui_state.shortcuts_state` (CapCut `EditorShortCut.qml`
    // + `CommandMgr.onShortCut`), so every shortcut and user rebinding across `Shortcut 1..5` works live.
    if !ui_state.editing_title
        && !ui_state.modify_dialog_open
        && !ui_state.shortcuts_dialog_open
        && !ui_state.linkage_dialog_open
        && !ui_state.voiceover_dialog.open
        && !ui.ctx().egui_wants_keyboard_input()
    {
        dispatch_editor_shortcuts(ui, state, ui_state);
    }

    // Poll coalesced single-worker seek decodes (CapCut `SeekTime` / `FlushSeekCmd`).
    if let Some(res) = ui_state.seek_worker.poll_result() {
        let active_tl_secs = ui_state
            .preview_axis_hover_secs
            .unwrap_or(state.timeline_playhead_secs);
        let accept_media = state.selected_media_id == Some(res.asset_id);
        let accept_timeline = state.selected_media_id.is_none()
            && state
                .active_timeline_clip_at(active_tl_secs)
                .is_some_and(|(_, a)| a.id == res.asset_id);
        if !state.is_playing && (accept_media || accept_timeline) {
            let stale_fast_after_release = !ui_state.playhead_scrubbing
                && ui_state.preview_axis_hover_secs.is_none()
                && res.mode == SeekMode::FastScrub
                && ui_state.timeline_still_key.is_some();
            if !stale_fast_after_release {
                ui_state.upload_player_frame(ui.ctx(), res.asset_id, res.image);
                if res.mode == SeekMode::Exact {
                    ui_state.last_scrub_frame_key = None;
                }
            }
        }
    }

    // Drive real-time ffmpeg video + Win32 waveOut audio playback.
    ui_state.scrub_cache.set_playback_active(state.is_playing);
    let now = ui.input(|i| i.time);
    let dt = ui_state
        .last_preview_tick
        .map_or(0.016, |prev| (now - prev).clamp(0.0, 0.25));
    ui_state.last_preview_tick = Some(now);

    if state.is_playing {
        if let Some(asset) = state.selected_media().cloned() {
            let (in_r, out_r) = ui_state
                .media_trim_ranges
                .get(&asset.id)
                .copied()
                .unwrap_or((0.0, 1.0));
            let in_secs = (in_r as f64) * asset.duration_secs;
            let out_secs = (out_r as f64) * asset.duration_secs;
            if asset.kind == MediaAssetKind::Photo {
                ui_state.stop_playback();
                state.preview_time_secs += dt;
                if state.preview_time_secs >= out_secs {
                    state.preview_time_secs = in_secs;
                    state.is_playing = false;
                } else {
                    ui.ctx().request_repaint();
                }
            } else {
                let desired_phys = media_playback::compute_viewport_playback_dimensions(
                    asset.width,
                    asset.height,
                    ui_state.player_target_phys_size.0,
                    ui_state.player_target_phys_size.1,
                );
                let needs_start = ui_state.playback_clip_id.is_some()
                    || ui_state.playback.as_ref().is_none_or(|e| {
                        e.asset_id != asset.id
                            || (e.target_w as i32 - desired_phys.0 as i32).abs() > 16
                            || (e.target_h as i32 - desired_phys.1 as i32).abs() > 16
                    });
                if needs_start {
                    ui_state.seek_worker.flush_and_cancel();
                    ui_state.stop_playback();
                    if state.preview_time_secs < in_secs
                        || state.preview_time_secs >= (out_secs - 0.05).max(in_secs)
                    {
                        state.preview_time_secs = in_secs;
                    }
                    ui_state.playback = Some(VideoPlaybackEngine::start(
                        &asset,
                        state.preview_time_secs,
                        desired_phys,
                        ui.ctx().clone(),
                    ));
                }
                if let Some(upd) = ui_state.playback.as_ref().map(VideoPlaybackEngine::poll) {
                    state.preview_time_secs =
                        upd.current_time_secs.clamp(0.0, asset.duration_secs);
                    // CapCut `AudioIndicatorIcon.qml`: instant attack, smooth 500ms linear decline.
                    for ch in 0..2 {
                        let target = upd.audio_levels[ch];
                        if target >= ui_state.audio_levels[ch] {
                            ui_state.audio_levels[ch] = target;
                        } else {
                            ui_state.audio_levels[ch] =
                                (ui_state.audio_levels[ch] - (dt as f32) * 2.0).max(target);
                        }
                    }
                    if let Some(frame_img) = upd.frame {
                        ui_state.upload_player_frame(ui.ctx(), asset.id, frame_img);
                        ui_state.last_scrub_frame_key = None;
                    } else if upd.using_bridge {
                        let _ = ui_state.apply_cached_scrub_frame(
                            ui.ctx(),
                            asset.id,
                            state.preview_time_secs,
                            0.35,
                        );
                    }
                    if upd.finished || state.preview_time_secs >= out_secs {
                        ui_state.stop_playback();
                        state.is_playing = false;
                        state.preview_time_secs = in_secs;
                        ui_state.player_live_texture = None;
                        ui_state.player_still_req_key = None;
                        ui_state.last_scrub_frame_key = None;
                        ui_state.audio_levels = [0.0, 0.0];
                    } else {
                        ui.ctx().request_repaint();
                    }
                }
            }
        } else if !state.timeline_clips.is_empty() {
            drive_timeline_playback(ui, state, ui_state, dt);
        } else {
            state.is_playing = false;
            ui_state.stop_playback();
        }
    } else if ui_state.shuttle_speed.abs() > 0.01 && !state.timeline_clips.is_empty() {
        if ui_state.playback.is_some() || ui_state.timeline_playback.is_some() {
            ui_state.stop_playback();
        }
        let total = state.timeline_duration_secs();
        let next = state.timeline_playhead_secs + dt * f64::from(ui_state.shuttle_speed);
        if next <= 0.0 {
            state.timeline_playhead_secs = 0.0;
            ui_state.shuttle_speed = 0.0;
        } else if next >= total {
            state.timeline_playhead_secs = total;
            ui_state.shuttle_speed = 0.0;
        } else {
            state.timeline_playhead_secs = next;
        }
        ui_state.timeline_seek_dirty = true;
        if let Some((clip, asset)) = state.active_visible_video_clip_at(state.timeline_playhead_secs) {
            let src_t = timeline_clip_source_secs(
                clip.start_secs,
                clip.trim_in_secs,
                clip.trim_out_secs,
                state.timeline_playhead_secs,
            );
            let _ = ui_state.apply_cached_scrub_frame(ui.ctx(), asset.id, src_t, 0.5);
        }
        ui.ctx().request_repaint();
    } else {
        if ui_state.playback.is_some() || ui_state.timeline_playback.is_some() {
            ui_state.stop_playback();
        }
        // Smoothly decay stereo meter bars to zero when paused.
        let mut decaying = false;
        for ch in 0..2 {
            if ui_state.audio_levels[ch] > 0.001 {
                ui_state.audio_levels[ch] =
                    (ui_state.audio_levels[ch] - (dt as f32) * 2.5).max(0.0);
                decaying = true;
            } else {
                ui_state.audio_levels[ch] = 0.0;
            }
        }
        if decaying {
            ui.ctx().request_repaint();
        }
    }
}

/// Toggles Media-bin preview playback (`FlushSeekCmd` on start, instant child-kill on pause).
fn toggle_media_preview_playback(
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    ctx: &egui::Context,
) {
    if state.is_playing {
        state.is_playing = false;
        ui_state.stop_playback();
        ui_state.scrub_cache.set_playback_active(false);
        ctx.request_repaint();
        return;
    }
    let Some(asset) = state.selected_media().cloned() else {
        return;
    };
    ui_state.seek_worker.flush_and_cancel();
    state.is_playing = true;
    ui_state.scrub_cache.set_playback_active(true);
    if asset.kind != MediaAssetKind::Photo {
        let (in_r, out_r) = ui_state
            .media_trim_ranges
            .get(&asset.id)
            .copied()
            .unwrap_or((0.0, 1.0));
        let in_secs = (in_r as f64) * asset.duration_secs;
        let out_secs = (out_r as f64) * asset.duration_secs;
        if state.preview_time_secs < in_secs
            || state.preview_time_secs >= (out_secs - 0.05).max(in_secs)
        {
            state.preview_time_secs = in_secs;
        }
        let desired_phys = media_playback::compute_viewport_playback_dimensions(
            asset.width,
            asset.height,
            ui_state.player_target_phys_size.0,
            ui_state.player_target_phys_size.1,
        );
        ui_state.stop_playback();
        ui_state.playback = Some(VideoPlaybackEngine::start(
            &asset,
            state.preview_time_secs,
            desired_phys,
            ctx.clone(),
        ));
    }
    ctx.request_repaint();
}

/// Builds audio stream specs for all audio-bearing clips across all Timeline tracks (Main + Overlays).
fn build_timeline_audio_specs(state: &EditorWorkspaceState) -> Vec<TimelineAudioClipSpec> {
    let mut specs: Vec<TimelineAudioClipSpec> = state
        .timeline_clips
        .iter()
        .filter_map(|clip| {
            let asset = state.media_by_id(clip.media_id)?;
            if !matches!(asset.kind, MediaAssetKind::Video | MediaAssetKind::Audio) {
                return None;
            }
            let gain = if clip.disabled || state.is_track_audio_silenced(clip.track_index) {
                0.0
            } else {
                clip.volume_linear_gain()
            };
            Some(TimelineAudioClipSpec {
                clip_id: clip.id,
                path: asset.path.clone(),
                start_secs: clip.start_secs,
                end_secs: clip.end_secs(),
                trim_in_secs: clip.trim_in_secs,
                trim_out_secs: clip.trim_out_secs,
                gain,
            })
        })
        .collect();
    specs.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs).then_with(|| a.clip_id.cmp(&b.clip_id)));
    specs
}

/// Collects live `(clip_id, linear_gain)` pairs respecting per-track mute, hide, and per-clip volume dB.
fn build_timeline_live_gains(state: &EditorWorkspaceState) -> Vec<(u64, f32)> {
    state
        .timeline_clips
        .iter()
        .map(|clip| {
            let gain = if clip.disabled || state.is_track_audio_silenced(clip.track_index) {
                0.0
            } else {
                clip.volume_linear_gain()
            };
            (clip.id, gain)
        })
        .collect()
}

/// Builds a 1:1 physical-pixel Lanczos-3 video stream spec for a `Video` Timeline clip.
fn build_timeline_video_spec(
    clip: &TimelineClip,
    asset: &ImportedMediaAsset,
    target_phys: (u32, u32),
) -> Option<TimelineVideoClipSpec> {
    if asset.kind != MediaAssetKind::Video {
        return None;
    }
    let (target_w, target_h) = media_playback::compute_viewport_playback_dimensions(
        asset.width,
        asset.height,
        target_phys.0,
        target_phys.1,
    );
    Some(TimelineVideoClipSpec {
        clip_id: clip.id,
        asset_id: asset.id,
        path: asset.path.clone(),
        start_secs: clip.start_secs,
        end_secs: clip.end_secs(),
        trim_in_secs: clip.trim_in_secs,
        trim_out_secs: clip.trim_out_secs,
        fps: asset.fps,
        target_w,
        target_h,
    })
}

/// Starts a fresh multi-track `TimelinePlaybackEngine` at `state.timeline_playhead_secs`.
fn start_timeline_playback_engine(
    state: &EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    ctx: &egui::Context,
) {
    let start_secs = state.timeline_playhead_secs;
    let total = state.timeline_duration_secs();
    let mut audio_clips = build_timeline_audio_specs(state);
    if ui_state.voiceover_dialog.should_mute_project_audio() {
        for spec in &mut audio_clips {
            spec.gain = 0.0;
        }
    }
    let active_vis = state.active_visible_video_clip_at(start_secs);
    let initial_video = active_vis
        .and_then(|(c, a)| build_timeline_video_spec(c, a, ui_state.player_target_phys_size));
    let next_video = state
        .next_visible_video_transition_after(start_secs, media_playback::TIMELINE_PREWARM_SECS)
        .and_then(|(t, c, a)| {
            build_timeline_video_spec(c, a, ui_state.player_target_phys_size).map(|spec| (t, spec))
        });

    ui_state.stop_playback();
    ui_state.timeline_playback = Some(TimelinePlaybackEngine::start(
        start_secs,
        total,
        audio_clips,
        initial_video,
        next_video,
        ctx.clone(),
    ));
    ui_state.playback_clip_id = active_vis.map(|(c, _)| c.id);
}

/// Toggles Timeline playback (`Player-Timeline 01`); flushes pending scrub seeks immediately
/// (`FlushSeekCmd`), restarts from `00:00` when parked at the end, and starts the multi-track
/// playback engine on the exact press/click frame for zero-stall Play-after-scrub.
fn toggle_timeline_playback(
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    ctx: &egui::Context,
) {
    if state.is_playing {
        state.is_playing = false;
        ui_state.timeline_follow_suppressed = false;
        ui_state.stop_playback();
        ui_state.scrub_cache.set_playback_active(false);
        ctx.request_repaint();
        return;
    }
    ui_state.timeline_follow_suppressed = false;
    ui_state.playhead_scrubbing = false;
    ui_state.playhead_scrub_last_x = None;
    ui_state.timeline_seek_dirty = false;
    ui_state.seek_worker.flush_and_cancel();
    let total = state.timeline_duration_secs();
    if state.timeline_playhead_secs >= total - 0.05 {
        state.timeline_playhead_secs = 0.0;
        ui_state.reset_player_cache();
    }
    state.is_playing = total > 0.0;
    if state.is_playing {
        ui_state.scrub_cache.set_playback_active(true);
        start_timeline_playback_engine(state, ui_state, ctx);
        ctx.request_repaint();
    }
}

/// Maps a Timeline playhead onto the active clip's source timestamp.
fn timeline_clip_source_secs(clip_start: f64, trim_in: f64, trim_out: f64, playhead: f64) -> f64 {
    (trim_in + (playhead - clip_start).max(0.0)).clamp(trim_in, (trim_out - 0.001).max(trim_in))
}

/// Maps a Timeline playhead onto a clip's effective source timestamp, honoring CapCut 10.0
/// `Freeze` (`frozen_frame_secs`) and `Reverse` (`reversed`) quick actions.
fn timeline_clip_effective_source_secs(clip: &capcut_core::editor::TimelineClip, playhead: f64) -> f64 {
    if let Some(frozen) = clip.quick_tools.frozen_frame_secs {
        return frozen.max(0.0);
    }
    let rel = (playhead - clip.start_secs).max(0.0);
    if clip.quick_tools.reversed {
        (clip.trim_out_secs - rel).clamp(clip.trim_in_secs, (clip.trim_out_secs - 0.001).max(clip.trim_in_secs))
    } else {
        timeline_clip_source_secs(clip.start_secs, clip.trim_in_secs, clip.trim_out_secs, playhead)
    }
}

/// Drives real-time multi-track Timeline playback: master monotonic Timeline clock, real-time
/// multi-track stereo audio mixing over one persistent `waveOut` bus, and 0ms pre-warmed video
/// switching across overlays, photos, hidden tracks, and empty gaps.
fn drive_timeline_playback(
    ui: &egui::Ui,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    dt: f64,
) {
    let total = state.timeline_duration_secs();
    if total <= 0.0 {
        state.is_playing = false;
        ui_state.stop_playback();
        return;
    }

    if ui_state.timeline_playback.is_none() {
        ui_state.seek_worker.flush_and_cancel();
        start_timeline_playback_engine(state, ui_state, ui.ctx());
    }

    let clock_secs = ui_state
        .timeline_playback
        .as_ref()
        .map_or(state.timeline_playhead_secs, TimelinePlaybackEngine::current_time_secs);

    let active_vis = state
        .active_visible_video_clip_at(clock_secs)
        .map(|(c, a)| (c.clone(), a.clone()));
    let active_video_spec = active_vis
        .as_ref()
        .and_then(|(c, a)| build_timeline_video_spec(c, a, ui_state.player_target_phys_size));
    let next_video_spec = state
        .next_visible_video_transition_after(clock_secs, media_playback::TIMELINE_PREWARM_SECS)
        .and_then(|(t, c, a)| {
            build_timeline_video_spec(c, a, ui_state.player_target_phys_size).map(|spec| (t, spec))
        });
    let mut live_gains = build_timeline_live_gains(state);
    if ui_state.voiceover_dialog.should_mute_project_audio() {
        for (_, gain) in &mut live_gains {
            *gain = 0.0;
        }
    }

    let upd = ui_state
        .timeline_playback
        .as_mut()
        .map(|engine| engine.sync_and_poll(active_video_spec, next_video_spec, &live_gains, ui.ctx()));

    if let Some(upd) = upd {
        state.timeline_playhead_secs = upd.current_time_secs.clamp(0.0, total);
        ui_state.playback_clip_id = active_vis.as_ref().map(|(c, _)| c.id);

        // CapCut `AudioIndicatorIcon.qml`: instant attack, smooth 500ms linear decline.
        for ch in 0..2 {
            let target = upd.audio_levels[ch];
            if target >= ui_state.audio_levels[ch] {
                ui_state.audio_levels[ch] = target;
            } else {
                ui_state.audio_levels[ch] =
                    (ui_state.audio_levels[ch] - (dt as f32) * 2.0).max(target);
            }
        }

        if let (Some(asset_id), Some(frame_img)) = (upd.active_asset_id, upd.frame) {
            ui_state.upload_player_frame(ui.ctx(), asset_id, frame_img);
            ui_state.last_scrub_frame_key = None;
        } else if upd.using_bridge {
            if let Some((ref clip, ref asset)) = active_vis {
                let src = timeline_clip_source_secs(
                    clip.start_secs,
                    clip.trim_in_secs,
                    clip.trim_out_secs,
                    state.timeline_playhead_secs,
                );
                let _ = ui_state.apply_cached_scrub_frame(ui.ctx(), asset.id, src, 0.35);
            }
        }

        if upd.finished || state.timeline_playhead_secs >= total - 0.005 {
            state.timeline_playhead_secs = total;
            state.is_playing = false;
            ui_state.stop_playback();
            ui_state.scrub_cache.set_playback_active(false);
            ui_state.timeline_still_key = None;
        } else {
            ui.ctx().request_repaint();
        }
    }
}

/// CapCut 10.0 `AddAssetSourceMenu.qml` + `LVPopupMenu.qml` + `LVMenu.qml` + `LVMenuItem.qml`
/// + `VEShortcutMenuItem.qml` + `FusionUI.dll` exact metrics and colors for the `"From device"`
/// / `"From library"` import popup menu.
const MEDIA_IMPORT_POPUP_CONTENT_PAD: f32 = 6.0;
const MEDIA_IMPORT_POPUP_MENU_SPACING: f32 = 4.0;
const MEDIA_IMPORT_POPUP_ITEM_PREFER_W: f32 = 170.0;
const MEDIA_IMPORT_POPUP_ITEM_HEIGHT: f32 = 28.0;
const MEDIA_IMPORT_POPUP_ITEM_PAD_X: f32 = 8.0;
const MEDIA_IMPORT_POPUP_ICON_SIZE: f32 = 18.0;
const MEDIA_IMPORT_POPUP_TEXT_LEFT_MARGIN: f32 = 8.0;
const MEDIA_IMPORT_POPUP_RADIUS: u8 = 8;
const MEDIA_IMPORT_POPUP_WIDTH: f32 = MEDIA_IMPORT_POPUP_ITEM_PREFER_W + 2.0 * MEDIA_IMPORT_POPUP_CONTENT_PAD;
const MEDIA_IMPORT_POPUP_TOP_PAD: f32 = MEDIA_IMPORT_POPUP_CONTENT_PAD - MEDIA_IMPORT_POPUP_MENU_SPACING * 0.5;
const MEDIA_IMPORT_POPUP_HEIGHT: f32 = 2.0 * MEDIA_IMPORT_POPUP_TOP_PAD + 2.0 * MEDIA_IMPORT_POPUP_ITEM_HEIGHT;
const MEDIA_IMPORT_POPUP_DROPZONE_Y_OFFSET: f32 = 5.0;
const MEDIA_IMPORT_POPUP_TOOLBAR_Y_OFFSET: f32 = 10.0;
const MEDIA_IMPORT_POPUP_TEXT_PX: f32 = 11.5;
/// `FusionUI.dll`: `LVColor.Fill_Background_Level4` `#303030`, `LVColor.White0_Text_Primary` `#E0E0E0`,
/// `LVColor.Alpha8W_White_008` (`8%` white over `#303030` = `#414141`).
const MEDIA_IMPORT_POPUP_BG: Color32 = Color32::from_rgb(0x30, 0x30, 0x30);
const MEDIA_IMPORT_POPUP_TEXT_FG: Color32 = Color32::from_rgb(0xE0, 0xE0, 0xE0);
const MEDIA_IMPORT_POPUP_HOVER_BG: Color32 = Color32::from_rgb(0x41, 0x41, 0x41);

#[derive(Debug, Clone, Copy, PartialEq)]
struct MediaImportPopupRowLayout {
    hit_rect: Rect,
    hover_rect: Rect,
    icon_rect: Rect,
    text_pos: Pos2,
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct MediaImportPopupLayout {
    pop_rect: Rect,
    rows: [MediaImportPopupRowLayout; 2],
}

/// CapCut 10.0 `LocalMediaImport2.qml:3051-3053`:
/// `point = barImportViewBtn2.mapToItem(parentItem, width/2, height/2)`
/// `addAssetSourceMenu.popupInWindowEx(..., point.x - width/2, point.y + 5)`.
fn compute_media_import_popup_pos_for_dropzone(import_rect: Rect) -> Pos2 {
    Pos2::new(
        (import_rect.center().x - MEDIA_IMPORT_POPUP_WIDTH * 0.5).round(),
        (import_rect.center().y + MEDIA_IMPORT_POPUP_DROPZONE_Y_OFFSET).round(),
    )
}

/// CapCut 10.0 `LocalMediaImport2.qml:2603-2605`:
/// `point = barImportViewBtn.mapToItem(parentItem, 0, barImportViewBtn.height)`
/// `addAssetSourceMenu.popupInWindowEx(..., point.x, point.y + 10)`.
fn compute_media_import_popup_pos_for_toolbar(imp_btn_rect: Rect) -> Pos2 {
    Pos2::new(
        imp_btn_rect.min.x.round(),
        (imp_btn_rect.max.y + MEDIA_IMPORT_POPUP_TOOLBAR_Y_OFFSET).round(),
    )
}

fn compute_media_import_popup_layout(pop_pos: Pos2) -> MediaImportPopupLayout {
    let pop_rect = Rect::from_min_size(
        pop_pos,
        Vec2::new(MEDIA_IMPORT_POPUP_WIDTH, MEDIA_IMPORT_POPUP_HEIGHT),
    );
    let hover_inset_y = MEDIA_IMPORT_POPUP_MENU_SPACING * 0.5;
    let icon_x = (pop_rect.min.x + MEDIA_IMPORT_POPUP_CONTENT_PAD + MEDIA_IMPORT_POPUP_ITEM_PAD_X).round();
    let text_x = (icon_x + MEDIA_IMPORT_POPUP_ICON_SIZE + MEDIA_IMPORT_POPUP_TEXT_LEFT_MARGIN).round();
    let make_row = |idx: usize| -> MediaImportPopupRowLayout {
        let hit_rect = Rect::from_min_size(
            Pos2::new(
                pop_rect.min.x + MEDIA_IMPORT_POPUP_CONTENT_PAD,
                pop_rect.min.y + MEDIA_IMPORT_POPUP_TOP_PAD + (idx as f32) * MEDIA_IMPORT_POPUP_ITEM_HEIGHT,
            ),
            Vec2::new(MEDIA_IMPORT_POPUP_ITEM_PREFER_W, MEDIA_IMPORT_POPUP_ITEM_HEIGHT),
        );
        let hover_rect = Rect::from_min_max(
            Pos2::new(hit_rect.min.x, hit_rect.min.y + hover_inset_y),
            Pos2::new(hit_rect.max.x, hit_rect.max.y - hover_inset_y),
        );
        let cy = hit_rect.center().y.round();
        let icon_rect = Rect::from_min_size(
            Pos2::new(icon_x, (cy - MEDIA_IMPORT_POPUP_ICON_SIZE * 0.5).round()),
            Vec2::splat(MEDIA_IMPORT_POPUP_ICON_SIZE),
        );
        MediaImportPopupRowLayout {
            hit_rect,
            hover_rect,
            icon_rect,
            text_pos: Pos2::new(text_x, cy),
        }
    };
    MediaImportPopupLayout {
        pop_rect,
        rows: [make_row(0), make_row(1)],
    }
}

/// Renders the CapCut 10.0 `AddAssetSourceMenu` (`"From device"` / `"From library"`) popup
/// anchored to either the empty `Import` dropzone or the compact `+ Import` toolbar button.
#[allow(clippy::too_many_arguments)]
fn show_media_import_popup(
    ui: &mut egui::Ui,
    anchor_rect: Rect,
    pop_pos: Pos2,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    uv: Rect,
) {
    let layout = compute_media_import_popup_layout(pop_pos);
    let pop_rect = layout.pop_rect;
    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| pop_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let mut close_menu = ui.input(|i| i.key_pressed(egui::Key::Escape));
    egui::Area::new(egui::Id::NULL.with("ed_media_import_popup"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pop_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(pop_rect.size(), Sense::hover());
            let menu_bg = MEDIA_IMPORT_POPUP_BG;
            paint_lv_menu_surface(ui.painter(), rect, MEDIA_IMPORT_POPUP_RADIUS);
            for (idx, label) in ["From device", "From library"].into_iter().enumerate() {
                let row = layout.rows[idx];
                let resp = ui.interact(row.hit_rect, egui::Id::NULL.with(("ed_imp_opt", idx)), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter()
                        .rect_filled(row.hover_rect, CornerRadius::same(4), MEDIA_IMPORT_POPUP_HOVER_BG);
                    MEDIA_IMPORT_POPUP_HOVER_BG
                } else {
                    menu_bg
                };
                let ic_tex = if idx == 0 {
                    editor_icons.import_from_device.id()
                } else {
                    editor_icons.import_from_library.id()
                };
                ui.painter().image(ic_tex, row.icon_rect, uv, Color32::WHITE);
                cleartype_text.paint_left_center_w(
                    ui,
                    row.text_pos,
                    label,
                    MEDIA_IMPORT_POPUP_TEXT_PX,
                    CtWeight::Regular,
                    MEDIA_IMPORT_POPUP_TEXT_FG,
                    rbg,
                );
                if resp.clicked() {
                    if idx == 0 {
                        let tx = ui_state.media_import_sender();
                        let existing_keys = state.imported_media_path_keys();
                        media_import::open_media_file_dialog_async(
                            tx,
                            ui.ctx().clone(),
                            existing_keys,
                        );
                    } else {
                        if !state.is_group_expanded(MediaTreeGroup::Library) {
                            state.toggle_group(MediaTreeGroup::Library);
                        }
                        state.selected_tree_child = MediaTreeChild::Trending;
                    }
                    close_menu = true;
                }
            }
        });
    let click_away = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !pop_rect.contains(p) && !anchor_rect.contains(p))
    });
    if close_menu || click_away {
        ui_state.media_import_menu_open = false;
    }
}

/// Middle-elides long media filenames (e.g. `"bahasa_pe...1080p.mp4"`) to fit within `max_w`.
fn elide_middle_filename(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    name: &str,
    font_size: f32,
    max_w: f32,
    fg: Color32,
    bg: Color32,
) -> String {
    if cleartype_text.measure_width(ui, name, font_size, CtWeight::Regular, fg, bg) <= max_w {
        return name.to_owned();
    }
    let chars: Vec<char> = name.chars().collect();
    if chars.len() <= 8 {
        return name.to_owned();
    }
    let mut keep_tail = 9.min(chars.len() / 2);
    let mut keep_head = 9.min(chars.len().saturating_sub(keep_tail));
    loop {
        let candidate = format!(
            "{}...{}",
            chars[..keep_head].iter().collect::<String>(),
            chars[chars.len() - keep_tail..].iter().collect::<String>()
        );
        if cleartype_text.measure_width(ui, &candidate, font_size, CtWeight::Regular, fg, bg)
            <= max_w
            || (keep_head <= 3 && keep_tail <= 4)
        {
            return candidate;
        }
        if keep_head > keep_tail {
            keep_head -= 1;
        } else {
            keep_tail -= 1;
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn show_title_bar(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    brand_mark: Option<&egui::TextureHandle>,
    sidebar_icons: &SidebarIconTextures,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    is_maximized: bool,
    command: &mut Option<EditorCommand>,
) {
    let bg = rgb(EditorPalette::WINDOW_BG);
    let cy = rect.center().y.round();
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);

    // Background drag strip for moving / double-click maximizing the frameless window.
    let drag_resp = ui.interact(
        rect,
        egui::Id::NULL.with("editor_titlebar_drag"),
        Sense::click_and_drag(),
    );
    if drag_resp.double_clicked() {
        ui.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized));
    } else if drag_resp.drag_started_by(egui::PointerButton::Primary) {
        ui.send_viewport_cmd(ViewportCommand::StartDrag);
    }

    // --- LEFT CLUSTER: AlurStudio logo + wordmark + `Menu v` button ---
    let left_x = (rect.min.x + 12.0).round();
    let logo_size = Vec2::new(16.0, 15.0);
    let logo_rect = Rect::from_min_size(
        Pos2::new(left_x, (cy - logo_size.y * 0.5).round()),
        logo_size,
    );
    let brand_fg = rgb(EditorPalette::TEXT_PRIMARY);
    if let Some(tex) = brand_mark {
        ui.painter().image(tex.id(), logo_rect, uv, brand_fg);
    } else {
        icons::draw_fallback_brand_mark(ui.painter(), logo_rect, brand_fg);
    }
    let wordmark_x = (logo_rect.max.x + 5.0).round();
    let wordmark_galley = ui.painter().layout_no_wrap(
        APP_NAME.to_owned(),
        FontId::new(12.5, FontFamily::Name(BRAND_FONT_FAMILY.into())),
        brand_fg,
    );
    let wordmark_w = wordmark_galley.size().x;
    ui.painter().text(
        Pos2::new(wordmark_x, cy),
        Align2::LEFT_CENTER,
        APP_NAME,
        FontId::new(12.5, FontFamily::Name(BRAND_FONT_FAMILY.into())),
        brand_fg,
    );

    // `Menu v` button (`MainWindowStyleTitleBar.qml`: height 22, min width 56, radius 4, fill `#333336`).
    let menu_x = (wordmark_x + wordmark_w + 14.0).round();
    let menu_rect = Rect::from_min_size(
        Pos2::new(menu_x, (cy - 11.0).round()),
        Vec2::new(56.0, 22.0),
    );
    let menu_resp = ui.interact(menu_rect, egui::Id::NULL.with("ed_menu_btn"), Sense::click());
    let menu_bg = if ui_state.menu_open || menu_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::BUTTON_HOVER)
    } else {
        rgb(EditorPalette::BUTTON_BG)
    };
    ui.painter().rect_filled(menu_rect, CornerRadius::same(4), menu_bg);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((menu_rect.min.x + 8.0).round(), cy),
        "Menu",
        11.0,
        CtWeight::SemiBold,
        rgb(EditorPalette::TEXT_PRIMARY),
        menu_bg,
    );
    let menu_arrow_tex = if ui_state.menu_open {
        &editor_icons.menu_arrow_up
    } else {
        &editor_icons.menu_arrow_down
    };
    ui.painter().image(
        menu_arrow_tex.id(),
        Rect::from_min_size(
            Pos2::new((menu_rect.max.x - 15.0).round(), (cy - 3.5).round()),
            Vec2::new(10.0, 7.0),
        ),
        uv,
        Color32::from_rgb(0xC8, 0xC8, 0xCE),
    );
    if menu_resp.clicked() {
        ui_state.menu_open = !ui_state.menu_open;
        ui_state.main_menu_submenu = None;
        ui_state.layout_menu_open = false;
    }

    // Auto-saved indicator (`Auto saved: HH:MM:SS`) next to `Menu v` after importing media.
    if let Some(ref saved_hms) = state.auto_saved_time {
        let chk_center = Pos2::new((menu_rect.max.x + 18.0).round(), cy);
        ui.painter()
            .circle_filled(chk_center, 6.0, rgb(EditorPalette::BRAND_CYAN));
        ui.painter().line_segment(
            [
                Pos2::new(chk_center.x - 2.6, chk_center.y + 0.1),
                Pos2::new(chk_center.x - 0.7, chk_center.y + 2.1),
            ],
            Stroke::new(1.3, Color32::from_rgb(0x18, 0x1A, 0x1D)),
        );
        ui.painter().line_segment(
            [
                Pos2::new(chk_center.x - 0.7, chk_center.y + 2.1),
                Pos2::new(chk_center.x + 2.9, chk_center.y - 2.0),
            ],
            Stroke::new(1.3, Color32::from_rgb(0x18, 0x1A, 0x1D)),
        );
        let saved_label = format!("Auto saved: {saved_hms}");
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((chk_center.x + 10.0).round(), cy),
            &saved_label,
            10.5,
            CtWeight::Regular,
            Color32::from_rgb(0x8A, 0x8C, 0x92),
            bg,
        );
    }

    // --- CENTER AREA: Editable project title (`1211`) ---
    let center_x = rect.center().x.round();
    if ui_state.editing_title {
        let edit_w = 140.0;
        let edit_rect = Rect::from_center_size(Pos2::new(center_x, cy), Vec2::new(edit_w, 22.0));
        ui.painter().rect(
            edit_rect,
            CornerRadius::same(4),
            Color32::from_rgb(0x2B, 0x2B, 0x2F),
            Stroke::new(1.0, rgb(EditorPalette::BRAND_CYAN)),
            StrokeKind::Inside,
        );
        let mut child_ui = ui.new_child(
            egui::UiBuilder::new()
                .max_rect(edit_rect.shrink2(Vec2::new(6.0, 2.0))),
        );
        let te = egui::TextEdit::singleline(&mut ui_state.title_draft)
            .frame(egui::Frame::NONE)
            .align(egui::Align2::CENTER_CENTER)
            .font(FontId::new(11.5, FontFamily::Proportional))
            .text_color(Color32::WHITE);
        let resp = child_ui.add(te);
        if !resp.has_focus() {
            resp.request_focus();
        }
        let commit = ui.input(|i| i.key_pressed(egui::Key::Enter))
            || (ui.input(|i| i.pointer.primary_pressed())
                && ui.input(|i| i.pointer.interact_pos()).is_some_and(|p| !edit_rect.contains(p)));
        let cancel = ui.input(|i| i.key_pressed(egui::Key::Escape));
        if commit {
            state.rename_project(&ui_state.title_draft);
            ui_state.editing_title = false;
        } else if cancel {
            ui_state.editing_title = false;
        }
    } else {
        let title_w = cleartype_text
            .measure_width(
                ui,
                &state.details.name,
                11.5,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_PRIMARY),
                bg,
            )
            .clamp(24.0, 160.0);
        let title_rect = Rect::from_center_size(Pos2::new(center_x, cy), Vec2::new(title_w + 14.0, 22.0));
        let title_resp = ui.interact(title_rect, egui::Id::NULL.with("ed_title_label"), Sense::click());
        let title_fg = if title_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::Text);
            Color32::WHITE
        } else {
            rgb(EditorPalette::TEXT_PRIMARY)
        };
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(center_x, cy),
            &state.details.name,
            11.5,
            CtWeight::SemiBold,
            title_fg,
            bg,
        );
        if title_resp.clicked() {
            ui_state.editing_title = true;
            ui_state.title_draft = state.details.name.clone();
        }
    }

    // --- RIGHT CLUSTER: [Layout v] [Shortcuts] [Pro] [+ 500] [Share] [Export] | [-] [□] [×] ---
    // `WinTitleBarButtons.qml` + `LVWindow.qml`: `32×32`, `spacing: 0`, `radius: 6`, `rightMargin: 2` (1px inside border).
    let mut cursor_x = (rect.max.x - 2.0).round();

    // 1. Windows controls (`32×32`, `spacing: 0`, exact CapCut `WinTitleBarButtons.qml`).
    let win_btn_sz = 32.0;
    let win_top = (cy - win_btn_sz * 0.5).round();
    for (idx, control) in [
        WindowControlAction::Close,
        WindowControlAction::ToggleMaximize,
        WindowControlAction::Minimize,
    ]
    .into_iter()
    .enumerate()
    {
        let btn_rect = Rect::from_min_size(
            Pos2::new(cursor_x - win_btn_sz, win_top),
            Vec2::splat(win_btn_sz),
        );
        cursor_x = btn_rect.min.x;

        let resp = ui.interact(
            btn_rect,
            egui::Id::NULL.with(("ed_win_ctrl", idx)),
            Sense::click(),
        );
        let is_close = matches!(control, WindowControlAction::Close);
        if resp.is_pointer_button_down_on() {
            let fill = if is_close {
                Color32::from_rgb(0x45, 0x0B, 0x0B)
            } else {
                Color32::from_rgba_unmultiplied(0, 0, 0, 230)
            };
            ui.painter().rect_filled(btn_rect, CornerRadius::same(6), fill);
        } else if resp.hovered() {
            let fill = if is_close {
                Color32::from_rgb(0xAE, 0x1C, 0x1C)
            } else {
                // `LVColor.Alpha9W` (`rgba(255,255,255,0.09)`) over `#1C1C1C` => `#303030`.
                Color32::from_rgba_unmultiplied(255, 255, 255, 23)
            };
            ui.painter().rect_filled(btn_rect, CornerRadius::same(6), fill);
        }
        let tex = match control {
            WindowControlAction::Minimize => &sidebar_icons.header_win_minimize,
            WindowControlAction::ToggleMaximize if is_maximized => &sidebar_icons.header_win_restore,
            WindowControlAction::ToggleMaximize => &sidebar_icons.header_win_maximize,
            WindowControlAction::Close => &sidebar_icons.header_win_close,
        };
        ui.painter().image(tex.id(), btn_rect, uv, Color32::WHITE);
        if resp.clicked() {
            match control {
                WindowControlAction::Minimize => ui.send_viewport_cmd(ViewportCommand::Minimized(true)),
                WindowControlAction::ToggleMaximize => {
                    ui.send_viewport_cmd(ViewportCommand::Maximized(!is_maximized))
                }
                WindowControlAction::Close => ui.send_viewport_cmd(ViewportCommand::Close),
            }
        }
    }

    // Subtle 1×12 vertical `SplitLine` (`MainWindowStyleTitleBar.qml` L1411, L2029) `16px` left of Minimize (`titleBarRightEdge` + margins).
    cursor_x -= 16.0;
    ui.painter().rect_filled(
        Rect::from_min_size(Pos2::new(cursor_x, (cy - 6.0).round()), Vec2::new(1.0, 12.0)),
        CornerRadius::ZERO,
        Color32::from_rgb(0x38, 0x38, 0x3C),
    );
    cursor_x -= 8.0;

    // 2. Cyan `Export` button (`VEShellButton_primary`: `66×22`, `radius: 4`, `#00C1CD`, `20×20` icon).
    let export_w = 66.0;
    let export_rect = Rect::from_min_size(
        Pos2::new(cursor_x - export_w, (cy - 11.0).round()),
        Vec2::new(export_w, 22.0),
    );
    cursor_x = export_rect.min.x - 8.0;
    let export_resp = ui.interact(export_rect, egui::Id::NULL.with("ed_export_btn"), Sense::click());
    let export_bg = if export_resp.is_pointer_button_down_on() {
        rgb(EditorPalette::BRAND_CYAN_PRESSED)
    } else if export_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::BRAND_CYAN_HOVER)
    } else {
        rgb(EditorPalette::BRAND_CYAN)
    };
    ui.painter().rect_filled(export_rect, CornerRadius::same(4), export_bg);
    ui.painter().image(
        editor_icons.export.id(),
        Rect::from_min_size(
            Pos2::new((export_rect.min.x + 4.0).round(), (cy - 10.0).round()),
            Vec2::splat(20.0),
        ),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((export_rect.min.x + 26.0).round(), (cy - 1.0).round()),
        "Export",
        11.0,
        CtWeight::SemiBold,
        Color32::WHITE,
        export_bg,
    );
    if export_resp.clicked() {
        ui_state.show_toast("Export requires media on the timeline", now);
    }

    // 3. `Share` button (`CCReviewShareButton`: `62×22`, `radius: 4`, `Fill_Button_Level3` `#4F4F4F`, `20×20` icon).
    let share_w = 62.0;
    let share_rect = Rect::from_min_size(
        Pos2::new(cursor_x - share_w, (cy - 11.0).round()),
        Vec2::new(share_w, 22.0),
    );
    cursor_x = share_rect.min.x - 8.0;
    let share_resp = ui.interact(share_rect, egui::Id::NULL.with("ed_share_btn"), Sense::click());
    let share_bg = if share_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::TITLEBAR_PILL_HOVER)
    } else {
        rgb(EditorPalette::TITLEBAR_PILL_BG)
    };
    ui.painter().rect_filled(share_rect, CornerRadius::same(4), share_bg);
    ui.painter().image(
        editor_icons.share.id(),
        Rect::from_min_size(
            Pos2::new((share_rect.min.x + 4.0).round(), (cy - 10.0).round()),
            Vec2::splat(20.0),
        ),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((share_rect.min.x + 26.0).round(), (cy - 1.0).round()),
        "Share",
        11.0,
        CtWeight::Medium,
        Color32::WHITE,
        share_bg,
    );
    if share_resp.clicked() {
        ui_state.show_toast("Share for review ready", now);
    }

    // 4. `+ 500` credits pill (`CreditsIconButton`: `49×22`, `radius: 6`, `Fill_Button_Level3` `#4F4F4F`).
    let credits_text = state.credits_balance.to_string();
    let credits_tw = cleartype_text.measure_width(
        ui,
        &credits_text,
        12.0,
        CtWeight::Medium,
        Color32::WHITE,
        rgb(EditorPalette::TITLEBAR_PILL_BG),
    );
    let credits_w = (12.0 + 12.0 + 3.0 + credits_tw).round().max(49.0);
    let credits_rect = Rect::from_min_size(
        Pos2::new(cursor_x - credits_w, (cy - 11.0).round()),
        Vec2::new(credits_w, 22.0),
    );
    cursor_x = credits_rect.min.x - 8.0;
    let credits_resp = ui.interact(credits_rect, egui::Id::NULL.with("ed_credits_btn"), Sense::click());
    let credits_bg = if credits_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::TITLEBAR_PILL_HOVER)
    } else {
        rgb(EditorPalette::TITLEBAR_PILL_BG)
    };
    ui.painter().rect_filled(credits_rect, CornerRadius::same(6), credits_bg);
    ui.painter().image(
        editor_icons.credits_star.id(),
        Rect::from_min_size(
            Pos2::new((credits_rect.min.x + 7.0).round(), (cy - 5.0).round()),
            Vec2::splat(10.0),
        ),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((credits_rect.min.x + 20.0).round(), cy),
        &credits_text,
        12.0,
        CtWeight::Medium,
        Color32::WHITE,
        credits_bg,
    );
    if credits_resp.clicked() {
        ui_state.show_toast(format!("Remaining credits: {}", state.credits_balance), now);
    }

    // 5. `Pro` subscribed pill (`MainTitleSubscribeView.qml` + `svip_text_subscribed_tag.svg`: `50×22`, `r=6`, `#4F4F4F`, `8 + 34 + 8`).
    let pro_w = 50.0;
    let pro_rect = Rect::from_min_size(
        Pos2::new(cursor_x - pro_w, (cy - 11.0).round()),
        Vec2::new(pro_w, 22.0),
    );
    cursor_x = pro_rect.min.x - 8.0;
    let pro_resp = ui.interact(pro_rect, egui::Id::NULL.with("ed_pro_btn"), Sense::click());
    let pro_bg = if pro_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::TITLEBAR_PILL_HOVER)
    } else {
        rgb(EditorPalette::TITLEBAR_PILL_BG)
    };
    ui.painter().rect_filled(pro_rect, CornerRadius::same(6), pro_bg);
    ui.painter().image(
        editor_icons.pro_diamond.id(),
        Rect::from_min_size(
            Pos2::new((pro_rect.min.x + 8.0).round(), (cy - 7.0).round()),
            Vec2::new(34.0, 14.0),
        ),
        uv,
        Color32::WHITE,
    );

    // 6. Keyboard shortcuts icon (`ShortCutButton` in `MainWindowStyleTitleBar.qml` L2035: `btn_help.svg` `22×22` -> `18×14` visible).
    let sc_rect = Rect::from_min_size(
        Pos2::new(cursor_x - 22.0, (cy - 11.0).round()),
        Vec2::splat(22.0),
    );
    cursor_x = sc_rect.min.x - 8.0;
    let sc_resp = ui.interact(sc_rect, egui::Id::NULL.with("ed_shortcut_btn"), Sense::click());
    let sc_tint = if sc_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(
            sc_rect,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(255, 255, 255, 18),
        );
        Color32::from_rgb(0xE8, 0xE8, 0xEC)
    } else {
        Color32::WHITE
    };
    ui.painter().image(
        editor_icons.shortcut_keyboard.id(),
        sc_rect,
        uv,
        sc_tint,
    );
    if sc_resp.hovered() {
        sc_resp.clone().on_hover_text("Shortcuts");
    }
    if sc_resp.clicked() {
        ui_state.shortcuts_draft = None;
        ui_state.shortcuts_dialog_open = true;
    }

    // 7. Layout switcher icon + dropdown chevron (`LayoutItem` in `MainWindowStyleTitleBar.qml` L1732, L1787, L1822):
    //    `Layout.preferredWidth: 30` (8px left of `ShortCutButton`), `layout_entry_btn.svg` `22×22` + `2px` + `arrow_down.svg` `12×7`.
    let layout_origin_x = (cursor_x - 30.0).round();
    let layout_rect = Rect::from_min_size(
        Pos2::new(layout_origin_x, (cy - 11.0).round()),
        Vec2::new(36.0, 22.0),
    );
    let layout_resp = ui.interact(layout_rect, egui::Id::NULL.with("ed_layout_btn"), Sense::click());
    if layout_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        if !ui_state.layout_menu_open {
            ui.painter().rect_filled(
                layout_rect,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(255, 255, 255, 16),
            );
        }
    }
    // CapCut 9.9 keeps `layout_entry_btn.svg` in neutral `#949494` while the Layout menu is open,
    // brightening only on direct pointer hover; the chevron flips to `arrow_up.svg` (`#979797`).
    let layout_icon_tex = if layout_resp.hovered() && !ui_state.layout_menu_open {
        &editor_icons.layout_btn_active
    } else {
        &editor_icons.layout_btn
    };
    let layout_arrow_tex = if ui_state.layout_menu_open {
        &editor_icons.layout_arrow_up
    } else {
        &editor_icons.layout_arrow_down
    };
    ui.painter().image(
        layout_icon_tex.id(),
        Rect::from_min_size(
            Pos2::new(layout_origin_x, (cy - 11.0).round()),
            Vec2::splat(22.0),
        ),
        uv,
        Color32::WHITE,
    );
    ui.painter().image(
        layout_arrow_tex.id(),
        Rect::from_min_size(
            Pos2::new(layout_origin_x + 24.0, (cy - 3.5).round()),
            Vec2::new(12.0, 7.0),
        ),
        uv,
        Color32::WHITE,
    );
    if layout_resp.clicked() {
        ui_state.layout_menu_open = !ui_state.layout_menu_open;
        ui_state.menu_open = false;
    }

    // Popups anchored to titlebar buttons.
    if ui_state.menu_open {
        show_main_menu_popup(ui, menu_rect, state, ui_state, editor_icons, cleartype_text, command);
    }
    if ui_state.layout_menu_open {
        show_layout_menu_popup(ui, rect, layout_rect, state, ui_state, editor_icons, cleartype_text);
    }
}

fn show_main_menu_popup(
    ui: &egui::Ui,
    anchor: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    command: &mut Option<EditorCommand>,
) {
    const MENU_W: f32 = 150.0;
    const ROW_H: f32 = 27.0;
    const ITEMS: &[(&str, bool)] = &[
        ("File", true),
        ("Edit", true),
        ("Layout", true),
        ("More", true),
        ("Help", true),
        ("Account", true),
        ("Settings", false),
        ("Back to home page", false),
        ("Quit", false),
    ];
    let menu_h = 8.0 + (ITEMS.len() as f32) * ROW_H;
    let popup_pos = Pos2::new(anchor.min.x.round(), (anchor.max.y + 4.0).round());
    let popup_rect = Rect::from_min_size(popup_pos, Vec2::new(MENU_W, menu_h));
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let mut close = false;
    let mut submenu_rect: Option<Rect> = None;

    egui::Area::new(egui::Id::NULL.with("ed_main_menu_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_rect.size(), Sense::hover());
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            paint_lv_menu_surface(ui.painter(), rect, 8);

            let mut y = rect.min.y + 4.0;
            for (idx, &(label, has_sub)) in ITEMS.iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, y),
                    Vec2::new(rect.width() - 8.0, ROW_H),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_mm_row", idx)), Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    if ui_state.main_menu_submenu != Some(idx) {
                        ui_state.main_menu_import_open = false;
                    }
                    ui_state.main_menu_submenu = has_sub.then_some(idx);
                }
                let active_sub = has_sub && ui_state.main_menu_submenu == Some(idx);
                let rbg = if resp.hovered() || active_sub {
                    let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                    ui.painter().rect_filled(row, CornerRadius::same(4), h);
                    h
                } else {
                    menu_bg
                };
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(row.min.x + 8.0, row.center().y.round()),
                    label,
                    11.5,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    rbg,
                );
                if has_sub {
                    ui.painter().image(
                        editor_icons.menu_sub_arrow.id(),
                        Rect::from_min_size(
                            Pos2::new((row.max.x - 14.0).round(), (row.center().y - 6.0).round()),
                            Vec2::new(8.0, 12.0),
                        ),
                        uv,
                        Color32::from_rgb(0xCC, 0xCC, 0xCC),
                    );
                }
                if resp.clicked() && !has_sub {
                    match label {
                        "Settings" => ui_state.modify_dialog_open = true,
                        "Back to home page" => *command = Some(EditorCommand::BackToHome),
                        "Quit" => ui.send_viewport_cmd(ViewportCommand::Close),
                        _ => {}
                    }
                    close = true;
                }
                y += ROW_H;
            }
        });

    let mut import_rect: Option<Rect> = None;
    if let Some(sub_idx) = ui_state.main_menu_submenu {
        // `(label, shortcut, has_nested_submenu)`
        let sub_items: &[(&str, &str, bool)] = match sub_idx {
            0 => &[
                ("New project", "", false),
                ("New timeline", "", false),
                ("Import", "", true),
                ("Export", "", false),
            ],
            1 => &[
                ("Undo", "", false),
                ("Recovery", "", false),
                ("Copy", "", false),
                ("Cut", "", false),
                ("Paste", "", false),
                ("Delete", "", false),
            ],
            2 => &[
                ("Default", "", false),
                ("Media", "", false),
                ("Generative", "", false),
                ("Attributes", "", false),
                ("Vertical", "", false),
                ("Reset current layout", "", false),
            ],
            3 => &[
                ("Terms of Service", "", false),
                ("Privacy Policy", "", false),
                ("Third-party copyright", "", false),
                ("Environment Testing", "", false),
                ("Version:9.9.0", "", false),
            ],
            4 => &[
                ("Feedback", "", false),
                ("Shortcuts", "", false),
                ("Walkthrough", "", false),
                ("About", "", false),
            ],
            5 => &[("Delete account", "", false)],
            _ => &[],
        };
        if !sub_items.is_empty() {
            let sub_w = match sub_idx {
                0 => 128.0,
                1 => 100.0,
                2 => 168.0,
                3 => 155.0,
                4 => 111.0,
                5 => 122.0,
                _ => 164.0,
            };
            let sub_h = if sub_idx == 2 {
                179.0
            } else {
                8.0 + (sub_items.len() as f32) * ROW_H
            };
            let sub_pos = Pos2::new(
                (popup_rect.max.x + 1.0).round(),
                (popup_rect.min.y + (sub_idx as f32) * ROW_H).round(),
            );
            let srect = Rect::from_min_size(sub_pos, Vec2::new(sub_w, sub_h));
            submenu_rect = Some(srect);
            egui::Area::new(egui::Id::NULL.with("ed_main_menu_submenu"))
                .order(egui::Order::Foreground)
                .fixed_pos(sub_pos)
                .interactable(true)
                .show(ui.ctx(), |ui| {
                    let (rect, _) = ui.allocate_exact_size(srect.size(), Sense::hover());
                    let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                    paint_lv_menu_surface(ui.painter(), rect, 8);
                    let mut sy = rect.min.y + if sub_idx == 2 { 2.0 } else { 4.0 };
                    for (s_idx, &(s_label, s_short, s_has_sub)) in sub_items.iter().enumerate() {
                        if sub_idx == 2 && s_idx == 4 {
                            ui.painter().rect_filled(
                                Rect::from_min_size(
                                    Pos2::new(rect.min.x + 8.0, (sy + 3.0).round()),
                                    Vec2::new(rect.width() - 16.0, 1.0),
                                ),
                                CornerRadius::ZERO,
                                Color32::from_rgb(0x3D, 0x3D, 0x42),
                            );
                            sy += 7.0;
                        }
                        let row_h = if sub_idx == 2 { 28.0 } else { ROW_H };
                        let s_enabled = !((sub_idx == 1 && s_idx > 0) || sub_idx == 5);
                        let srow = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, sy),
                            Vec2::new(rect.width() - 8.0, row_h),
                        );
                        let sresp = ui.interact(
                            srow,
                            egui::Id::NULL.with(("ed_mm_sub", sub_idx, s_idx)),
                            if s_enabled { Sense::click() } else { Sense::hover() },
                        );
                        if sresp.hovered() && s_enabled {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            if sub_idx == 0 {
                                ui_state.main_menu_import_open = s_has_sub;
                            }
                        }
                        let import_active = sub_idx == 0 && s_has_sub && ui_state.main_menu_import_open;
                        let rbg = if (sresp.hovered() && s_enabled) || import_active {
                            let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                            ui.painter().rect_filled(srow, CornerRadius::same(4), h);
                            h
                        } else {
                            menu_bg
                        };
                        if sub_idx == 2 {
                            let checked = matches!(
                                (s_idx, state.layout_mode),
                                (0, EditorLayoutMode::Default)
                                    | (1, EditorLayoutMode::Media)
                                    | (2, EditorLayoutMode::Generative)
                                    | (3, EditorLayoutMode::Attributes)
                                    | (4, EditorLayoutMode::Vertical)
                            );
                            if checked {
                                ui.painter().image(
                                    editor_icons.menu_check_cyan.id(),
                                    Rect::from_min_size(
                                        Pos2::new(rect.min.x + 4.0, (srow.center().y - 14.0).round()),
                                        Vec2::splat(28.0),
                                    ),
                                    uv,
                                    Color32::WHITE,
                                );
                            }
                        }
                        let label_fg = if s_enabled {
                            rgb(EditorPalette::TEXT_PRIMARY)
                        } else {
                            Color32::from_rgb(0x68, 0x68, 0x6C)
                        };
                        let text_x = if sub_idx == 2 {
                            rect.min.x + 34.0
                        } else {
                            srow.min.x + 8.0
                        };
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(text_x, srow.center().y.round()),
                            s_label,
                            11.5,
                            CtWeight::Regular,
                            label_fg,
                            rbg,
                        );
                        if s_has_sub {
                            ui.painter().image(
                                editor_icons.menu_sub_arrow.id(),
                                Rect::from_min_size(
                                    Pos2::new((srow.max.x - 14.0).round(), (srow.center().y - 6.0).round()),
                                    Vec2::new(8.0, 12.0),
                                ),
                                uv,
                                Color32::from_rgb(0xCC, 0xCC, 0xCC),
                            );
                        } else if !s_short.is_empty() {
                            let sw = cleartype_text.measure_width(
                                ui,
                                s_short,
                                10.5,
                                CtWeight::Regular,
                                rgb(EditorPalette::TEXT_MUTED),
                                rbg,
                            );
                            cleartype_text.paint_left_center_w(
                                ui,
                                Pos2::new((srow.max.x - 10.0 - sw).round(), srow.center().y.round()),
                                s_short,
                                10.5,
                                CtWeight::Regular,
                                rgb(EditorPalette::TEXT_MUTED),
                                rbg,
                            );
                        }
                        if sresp.clicked() && !s_has_sub {
                            match (sub_idx, s_label) {
                                (0, "New project") => *command = Some(EditorCommand::NewProject),
                                (2, "Default") => state.layout_mode = EditorLayoutMode::Default,
                                (2, "Media") => state.layout_mode = EditorLayoutMode::Media,
                                (2, "Generative") => state.layout_mode = EditorLayoutMode::Generative,
                                (2, "Attributes") => state.layout_mode = EditorLayoutMode::Attributes,
                                (2, "Vertical") | (2, "Reset current layout") => {
                                    state.layout_mode = EditorLayoutMode::Vertical;
                                }
                                (3, "Project settings") => ui_state.modify_dialog_open = true,
                                (4, "Shortcuts") => {
                                    ui_state.shortcuts_draft = None;
                                    ui_state.shortcuts_dialog_open = true;
                                }
                                _ => {}
                            }
                            close = true;
                        }
                        sy += row_h;
                    }
                });

            if sub_idx == 0 && ui_state.main_menu_import_open {
                let imp_items: &[&str] = &["Media", "Timeline"];
                let imp_pos = Pos2::new(
                    (srect.max.x + 1.0).round(),
                    (srect.min.y + 2.0 * ROW_H).round(),
                );
                let irect = Rect::from_min_size(
                    imp_pos,
                    Vec2::new(96.0, 8.0 + (imp_items.len() as f32) * ROW_H),
                );
                import_rect = Some(irect);
                egui::Area::new(egui::Id::NULL.with("ed_main_menu_import_sub"))
                    .order(egui::Order::Foreground)
                    .fixed_pos(imp_pos)
                    .interactable(true)
                    .show(ui.ctx(), |ui| {
                        let (rect, _) = ui.allocate_exact_size(irect.size(), Sense::hover());
                        let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                        paint_lv_menu_surface(ui.painter(), rect, 8);
                        let mut iy = rect.min.y + 4.0;
                        for (i_idx, &i_label) in imp_items.iter().enumerate() {
                            let irow = Rect::from_min_size(
                                Pos2::new(rect.min.x + 4.0, iy),
                                Vec2::new(rect.width() - 8.0, ROW_H),
                            );
                            let iresp = ui.interact(
                                irow,
                                egui::Id::NULL.with(("ed_mm_imp", i_idx)),
                                Sense::click(),
                            );
                            let rbg = if iresp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                                ui.painter().rect_filled(irow, CornerRadius::same(4), h);
                                h
                            } else {
                                menu_bg
                            };
                            cleartype_text.paint_left_center_w(
                                ui,
                                Pos2::new(irow.min.x + 8.0, irow.center().y.round()),
                                i_label,
                                11.5,
                                CtWeight::Regular,
                                rgb(EditorPalette::TEXT_PRIMARY),
                                rbg,
                            );
                            if iresp.clicked() {
                                if i_label == "Media" {
                                    let tx = ui_state.media_import_sender();
                                    let existing_keys = state.imported_media_path_keys();
                                    media_import::open_media_file_dialog_async(
                                        tx,
                                        ui.ctx().clone(),
                                        existing_keys,
                                    );
                                }
                                close = true;
                            }
                            iy += ROW_H;
                        }
                    });
            }
        }
    }

    if ui.input(|i| {
        i.pointer.interact_pos().is_some_and(|p| {
            popup_rect.contains(p)
                || submenu_rect.is_some_and(|sr| sr.contains(p))
                || import_rect.is_some_and(|ir| ir.contains(p))
        })
    }) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer.interact_pos().is_some_and(|p| {
                !popup_rect.contains(p)
                    && !anchor.contains(p)
                    && submenu_rect.is_none_or(|sr| !sr.contains(p))
                    && import_rect.is_none_or(|ir| !ir.contains(p))
            })
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.menu_open = false;
        ui_state.main_menu_submenu = None;
        ui_state.main_menu_import_open = false;
    }
}

/// Paints CapCut 10.0's `LVMenu.qml:157-190` popup chrome: deep soft `DropShadow`
/// (`verticalOffset: 30, radius: 50, Alpha50B = #80000000`), `#303030` (`Fill_Background_Level4`),
/// `0.5px` `#000000` outer border (`Line_Level0`), and `0.5px` `#1FFFFFFF` inner rim (`Line_Level3`).
pub(crate) fn paint_lv_menu_surface(painter: &egui::Painter, rect: Rect, radius: u8) {
    let corner = CornerRadius::same(radius);
    let shadow = egui::Shadow {
        offset: [0, 12],
        blur: 36,
        spread: 0,
        color: Color32::from_rgba_unmultiplied(0, 0, 0, 128),
    };
    painter.add(shadow.as_shape(rect, corner));
    painter.rect_filled(rect, corner, Color32::from_rgb(0x30, 0x30, 0x30));
    painter.rect_stroke(
        rect,
        corner,
        Stroke::new(0.5, Color32::BLACK),
        StrokeKind::Inside,
    );
    painter.rect_stroke(
        rect.shrink(0.5),
        CornerRadius::same(radius.saturating_sub(1)),
        Stroke::new(0.5, Color32::from_rgba_unmultiplied(255, 255, 255, 31)),
        StrokeKind::Inside,
    );
}

/// CapCut 9.9 `Layout` dropdown menu (`LVMenu.qml` + `LVCheckableMenuItem.qml`):
/// `168×179`, `#303030`, `r=8`, `Default / Media / Generative / Attributes | ✓ Vertical / Reset current layout`.
fn show_layout_menu_popup(
    ui: &egui::Ui,
    titlebar_rect: Rect,
    anchor: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let popup_size = Vec2::new(168.0, 179.0);
    // Align the 34px text column directly underneath the left edge of the Layout icon (matches CapCut 9.9).
    let popup_x = (anchor.min.x - 34.0)
        .clamp(titlebar_rect.min.x + 6.0, (titlebar_rect.max.x - popup_size.x - 6.0).max(6.0))
        .round();
    let popup_pos = Pos2::new(popup_x, (titlebar_rect.max.y - 1.0).round());
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_layout_menu_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            paint_lv_menu_surface(ui.painter(), rect, 8);

            let mut y = rect.min.y + 2.0;

            let paint_option = |ui: &mut egui::Ui,
                                ct: &mut ClearTypeTextCache,
                                id_salt: &str,
                                y: f32,
                                label: &str,
                                checked: bool| -> bool {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, y),
                    Vec2::new(rect.width() - 8.0, 28.0),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(id_salt), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    let h = Color32::from_rgb(0x3E, 0x3E, 0x42);
                    ui.painter().rect_filled(row, CornerRadius::same(4), h);
                    h
                } else {
                    menu_bg
                };
                if checked {
                    ui.painter().image(
                        editor_icons.menu_check_cyan.id(),
                        Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, (row.center().y - 14.0).round()),
                            Vec2::splat(28.0),
                        ),
                        uv,
                        Color32::WHITE,
                    );
                }
                ct.paint_left_center_w(
                    ui,
                    Pos2::new(rect.min.x + 34.0, row.center().y.round()),
                    label,
                    12.0,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    rbg,
                );
                resp.clicked()
            };

            // Top 4 presets: Default, Media, Generative, Attributes.
            for mode in EditorLayoutMode::TOP_GROUP {
                if paint_option(
                    ui,
                    cleartype_text,
                    mode.label(),
                    y,
                    mode.label(),
                    state.layout_mode == mode,
                ) {
                    state.layout_mode = mode;
                    if mode == EditorLayoutMode::Generative {
                        state.expanded_groups[MediaTreeGroup::Generate as usize] = true;
                    }
                    close = true;
                }
                y += 28.0;
            }

            // 1px horizontal divider (`#404040` at y = top + 117px, inset 6px).
            ui.painter().rect_filled(
                Rect::from_min_size(
                    Pos2::new(rect.min.x + 6.0, (y + 2.0).round()),
                    Vec2::new(rect.width() - 12.0, 1.0),
                ),
                CornerRadius::ZERO,
                Color32::from_rgb(0x40, 0x40, 0x40),
            );
            y += 5.0;

            // `Vertical` preset (checked with cyan `#00C1CD` checkmark by default).
            if paint_option(
                ui,
                cleartype_text,
                "Vertical",
                y,
                EditorLayoutMode::Vertical.label(),
                state.layout_mode == EditorLayoutMode::Vertical,
            ) {
                state.layout_mode = EditorLayoutMode::Vertical;
                close = true;
            }
            y += 28.0;

            // `Reset current layout` action.
            if paint_option(ui, cleartype_text, "Reset current layout", y, "Reset current layout", false) {
                state.reset_current_layout();
                ui_state.show_toast("Current layout reset", now);
                close = true;
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.layout_menu_open = false;
    }
}

fn handle_panel_splitters(
    ui: &egui::Ui,
    grid: Rect,
    rects: &EditorPanelRects,
    state: &mut EditorWorkspaceState,
) {
    let gap = EditorLayoutMetrics::PANEL_GAP;
    // 1. Vertical dividers for right-column full-height layouts (`Vertical` and `Attributes`).
    if matches!(state.layout_mode, EditorLayoutMode::Vertical | EditorLayoutMode::Attributes) {
        let r1 = ui.interact(
            rects.split_media_details,
            egui::Id::NULL.with("ed_split_md"),
            Sense::drag(),
        );
        if r1.hovered() || r1.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        if r1.dragged() {
            let left_total = (rects.timeline.width() - gap).max(200.0);
            state.media_details_ratio =
                (state.media_details_ratio + r1.drag_delta().x / left_total).clamp(0.32, 0.68);
        }

        // 2. Vertical divider between Left Column and Player.
        let r3 = ui.interact(
            rects.split_left_player,
            egui::Id::NULL.with("ed_split_lp"),
            Sense::drag(),
        );
        if r3.hovered() || r3.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
        }
        if r3.dragged() {
            let total_w = (grid.width() - gap).max(300.0);
            state.left_column_ratio =
                (state.left_column_ratio + r3.drag_delta().x / total_w).clamp(0.48, 0.78);
        }
    }

    // 3. Horizontal divider between Top panels and Timeline.
    let r2 = ui.interact(
        rects.split_top_timeline,
        egui::Id::NULL.with("ed_split_tt"),
        Sense::drag(),
    );
    if r2.hovered() || r2.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
    }
    if r2.dragged() {
        let total_h = (grid.height() - gap).max(240.0);
        state.top_timeline_ratio =
            (state.top_timeline_ratio + r2.drag_delta().y / total_h).clamp(0.32, 0.72);
    }
}

/// Paints a panel container with 8px rounded corners and a 42px `#303030` rounded top header bar.
fn paint_panel_shell(
    painter: &egui::Painter,
    rect: Rect,
    header_height: f32,
) -> (Rect, Rect) {
    let r = EditorLayoutMetrics::PANEL_RADIUS;
    painter.rect_filled(rect, CornerRadius::same(r), rgb(EditorPalette::PANEL_BG));
    let header_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), header_height));
    painter.rect_filled(
        header_rect,
        CornerRadius { nw: r, ne: r, sw: 0, se: 0 },
        rgb(EditorPalette::PANEL_HEADER_BG),
    );
    painter.rect_filled(
        Rect::from_min_size(
            Pos2::new(rect.min.x, (header_rect.max.y - 1.0).round()),
            Vec2::new(rect.width(), 1.0),
        ),
        CornerRadius::ZERO,
        rgb(EditorPalette::HAIRLINE_DARK),
    );
    let body_rect = Rect::from_min_max(
        Pos2::new(rect.min.x, header_rect.max.y),
        rect.max,
    );
    (header_rect, body_rect)
}

/// Renders CapCut 9.9's `QUITabControlPageBtn.qml`: `8px` horizontal alpha-fade gradient adjacent to
/// a solid `header_bg` `24px` backing (`radius: 8` on the outer corner) with a centered `24×24` pill icon.
fn paint_tab_scroll_page_btn(
    ui: &mut egui::Ui,
    btn_rect: Rect,
    is_right: bool,
    header_bg: Color32,
    tex: &egui::TextureHandle,
    uv: Rect,
    id_seed: &str,
) -> bool {
    let transparent = Color32::from_rgba_unmultiplied(header_bg.r(), header_bg.g(), header_bg.b(), 0);
    let grad_rect = if is_right {
        Rect::from_min_max(Pos2::new(btn_rect.min.x - 8.0, btn_rect.min.y), Pos2::new(btn_rect.min.x, btn_rect.max.y))
    } else {
        Rect::from_min_max(Pos2::new(btn_rect.max.x, btn_rect.min.y), Pos2::new(btn_rect.max.x + 8.0, btn_rect.max.y))
    };
    let (left_c, right_c) = if is_right {
        (transparent, header_bg)
    } else {
        (header_bg, transparent)
    };
    let mut mesh = egui::Mesh::default();
    mesh.colored_vertex(grad_rect.left_top(), left_c);
    mesh.colored_vertex(grad_rect.right_top(), right_c);
    mesh.colored_vertex(grad_rect.right_bottom(), right_c);
    mesh.colored_vertex(grad_rect.left_bottom(), left_c);
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(0, 2, 3);
    ui.painter().add(egui::Shape::mesh(mesh));

    let corner = CornerRadius {
        nw: if is_right { 0 } else { 8 },
        ne: if is_right { 8 } else { 0 },
        sw: 0,
        se: 0,
    };
    ui.painter().rect_filled(btn_rect, corner, header_bg);

    let resp = ui.interact(btn_rect, egui::Id::NULL.with(id_seed), Sense::click());
    let tint = if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        Color32::WHITE
    } else {
        Color32::from_rgb(0xEE, 0xEE, 0xF0)
    };
    ui.painter().image(
        tex.id(),
        Rect::from_center_size(btn_rect.center().round(), Vec2::splat(24.0)),
        uv,
        tint,
    );
    resp.clicked()
}

/// CapCut 10.0 `LocalMediaImport2.qml:964-1054` (`roughCutEnter`) + `AIClipperStatusBar.qml` +
/// `AIClipperGradientButton.qml` exact REA metrics and colors.
const AI_CLIPPER_CONTAINER_HEIGHT: f32 = 41.0;
const AI_CLIPPER_TOP_DIVIDER_HEIGHT: f32 = 2.0;
const AI_CLIPPER_DIVIDER_COLOR: Color32 = Color32::from_rgb(0x1C, 0x1C, 0x1C);
const AI_CLIPPER_BG: Color32 = Color32::from_rgb(0x30, 0x30, 0x30);
const AI_CLIPPER_DESC_FG: Color32 = Color32::from_rgb(0x98, 0x98, 0x98);
const AI_CLIPPER_BUTTON_HEIGHT: f32 = 22.0;
const AI_CLIPPER_BUTTON_MIN_WIDTH: f32 = 67.0;
const AI_CLIPPER_BUTTON_HPAD: f32 = 6.0;
const AI_CLIPPER_BUTTON_RADIUS: f32 = 4.0;
const AI_CLIPPER_FREE_BADGE_HEIGHT: f32 = 11.0;
const AI_CLIPPER_FREE_BADGE_MIN_WIDTH: f32 = 21.0;
const AI_CLIPPER_FREE_BADGE_RADIUS: f32 = 3.0;

const AI_CLIPPER_BUTTON_GRADIENT: [(f32, Color32); 5] = [
    (0.00, Color32::from_rgb(0x57, 0xD5, 0xFF)), // #57D5FF
    (0.25, Color32::from_rgb(0x34, 0xDB, 0xFB)), // #34DBFB
    (0.50, Color32::from_rgb(0x00, 0xE1, 0xEC)), // #00E1EC
    (0.75, Color32::from_rgb(0x00, 0xE5, 0xDB)), // #00E5DB
    (1.00, Color32::from_rgb(0x18, 0xE9, 0xC7)), // #18E9C7
];

const AI_CLIPPER_FREE_BADGE_GRADIENT: [(f32, Color32); 2] = [
    (0.00, Color32::from_rgb(0xA8, 0x75, 0xFF)), // #A875FF
    (1.00, Color32::from_rgb(0x6D, 0x8C, 0xFF)), // #6D8CFF
];

#[derive(Clone, Copy, Debug, PartialEq)]
struct AiClipperBarLayout {
    container_rect: Rect,
    top_divider_rect: Rect,
    bar_rect: Rect,
    fill_rect: Rect,
    icon_rect: Rect,
    title_pos: Pos2,
    desc_bounds: Rect,
    start_btn_rect: Rect,
    free_badge_rect: Rect,
}

fn compute_ai_clipper_bar_layout(
    content_rect: Rect,
    min_top_y: f32,
    title_w: f32,
    btn_text_w: f32,
    free_text_w: f32,
) -> AiClipperBarLayout {
    let container_top = (content_rect.max.y - AI_CLIPPER_CONTAINER_HEIGHT)
        .max(min_top_y)
        .round();
    let container_rect = Rect::from_min_max(
        Pos2::new(content_rect.min.x + 1.0, container_top),
        content_rect.max,
    );
    let top_divider_rect = Rect::from_min_size(
        container_rect.min,
        Vec2::new(container_rect.width(), AI_CLIPPER_TOP_DIVIDER_HEIGHT),
    );
    // `AIClipperStatusBar` (`height: 40`, anchored below `1px` `aicutSeperator`).
    let bar_rect = Rect::from_min_max(
        Pos2::new(container_rect.min.x, container_rect.min.y + 1.0),
        container_rect.max,
    );
    let fill_rect = Rect::from_min_max(
        Pos2::new(
            container_rect.min.x,
            container_rect.min.y + AI_CLIPPER_TOP_DIVIDER_HEIGHT,
        ),
        container_rect.max,
    );
    let bar_cy = bar_rect.center().y.round();
    let icon_rect = Rect::from_min_size(
        Pos2::new((bar_rect.min.x + 12.0).round(), (bar_cy - 10.0).round()),
        Vec2::splat(20.0),
    );
    let title_pos = Pos2::new((icon_rect.max.x + 4.0).round(), bar_cy);

    let btn_w = (btn_text_w + AI_CLIPPER_BUTTON_HPAD * 2.0)
        .ceil()
        .max(AI_CLIPPER_BUTTON_MIN_WIDTH);
    let btn_top = (bar_rect.min.y + ((bar_rect.height() - AI_CLIPPER_BUTTON_HEIGHT) * 0.5).floor())
        .round();
    let start_btn_rect = Rect::from_min_size(
        Pos2::new((bar_rect.max.x - 12.0 - btn_w).round(), btn_top),
        Vec2::new(btn_w, AI_CLIPPER_BUTTON_HEIGHT),
    );

    let badge_w = (free_text_w + 6.0)
        .ceil()
        .max(AI_CLIPPER_FREE_BADGE_MIN_WIDTH);
    let free_badge_rect = Rect::from_min_size(
        Pos2::new(
            (bar_rect.max.x - 12.0 - badge_w).round(),
            (bar_rect.min.y + 5.0).round(),
        ),
        Vec2::new(badge_w, AI_CLIPPER_FREE_BADGE_HEIGHT),
    );

    let desc_min_x = (title_pos.x + title_w + 16.0).round();
    let desc_max_x = (start_btn_rect.min.x - 16.0).round().max(desc_min_x);
    let desc_bounds = Rect::from_min_max(
        Pos2::new(desc_min_x, bar_rect.min.y),
        Pos2::new(desc_max_x, bar_rect.max.y),
    );

    AiClipperBarLayout {
        container_rect,
        top_divider_rect,
        bar_rect,
        fill_rect,
        icon_rect,
        title_pos,
        desc_bounds,
        start_btn_rect,
        free_badge_rect,
    }
}

fn sample_vertical_gradient(stops: &[(f32, Color32)], t: f32) -> Color32 {
    if stops.is_empty() {
        return Color32::TRANSPARENT;
    }
    let t = t.clamp(0.0, 1.0);
    if t <= stops[0].0 {
        return stops[0].1;
    }
    for pair in stops.windows(2) {
        let (t0, c0) = pair[0];
        let (t1, c1) = pair[1];
        if t <= t1 {
            let f = if (t1 - t0).abs() > 1e-6 {
                ((t - t0) / (t1 - t0)).clamp(0.0, 1.0)
            } else {
                0.0
            };
            let lerp = |a: u8, b: u8| -> u8 {
                (a as f32 + (b as f32 - a as f32) * f).round().clamp(0.0, 255.0) as u8
            };
            return Color32::from_rgb(
                lerp(c0.r(), c1.r()),
                lerp(c0.g(), c1.g()),
                lerp(c0.b(), c1.b()),
            );
        }
    }
    stops[stops.len() - 1].1
}

fn composite_white_overlay(base: Color32, alpha: u8) -> Color32 {
    let a = alpha as f32 / 255.0;
    let blend = |c: u8| -> u8 { (c as f32 * (1.0 - a) + 255.0 * a).round().clamp(0.0, 255.0) as u8 };
    Color32::from_rgb(blend(base.r()), blend(base.g()), blend(base.b()))
}

fn paint_vertical_gradient_rounded_rect(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    stops: &[(f32, Color32)],
    ppp: f32,
) {
    if !rect.is_positive() || stops.is_empty() {
        return;
    }
    let h = rect.height().max(1e-3);
    let r = radius.clamp(0.0, rect.width().min(rect.height()) * 0.5);

    // Collect every Y coordinate needed for smooth quarter-circle corners and exact multi-stop bands.
    let mut ys: Vec<f32> = Vec::with_capacity(32 + stops.len());
    ys.push(rect.min.y);
    ys.push(rect.max.y);
    if r > 0.0 {
        let steps = 12_usize;
        for i in 0..=steps {
            let angle = (i as f32 / steps as f32) * std::f32::consts::FRAC_PI_2;
            let off = r * (1.0 - angle.sin());
            ys.push(rect.min.y + off);
            ys.push(rect.max.y - off);
        }
    }
    for &(stop_t, _) in stops {
        ys.push(rect.min.y + stop_t.clamp(0.0, 1.0) * h);
    }
    ys.sort_by(|a, b| a.total_cmp(b));
    let mut uniq_ys: Vec<f32> = Vec::with_capacity(ys.len());
    for y in ys {
        if uniq_ys.last().is_none_or(|&prev| (y - prev).abs() > 1e-3) {
            uniq_ys.push(y);
        }
    }

    let x_inset = |y: f32| -> f32 {
        if r <= 0.0 {
            0.0
        } else if y < rect.min.y + r {
            let dy = (rect.min.y + r - y).clamp(0.0, r);
            r - (r * r - dy * dy).max(0.0).sqrt()
        } else if y > rect.max.y - r {
            let dy = (y - (rect.max.y - r)).clamp(0.0, r);
            r - (r * r - dy * dy).max(0.0).sqrt()
        } else {
            0.0
        }
    };

    let mut mesh = egui::Mesh::default();
    let mut prev_pair: Option<(u32, u32)> = None;
    for &y in &uniq_ys {
        let inset = x_inset(y);
        let lx = rect.min.x + inset;
        let rx = rect.max.x - inset;
        let t = ((y - rect.min.y) / h).clamp(0.0, 1.0);
        let col = sample_vertical_gradient(stops, t);
        let l_idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(Pos2::new(lx, y), col);
        let r_idx = mesh.vertices.len() as u32;
        mesh.colored_vertex(Pos2::new(rx, y), col);
        if let Some((pl, pr)) = prev_pair {
            mesh.add_triangle(pl, pr, r_idx);
            mesh.add_triangle(pl, r_idx, l_idx);
        }
        prev_pair = Some((l_idx, r_idx));
    }

    // Smooth subpixel AA fringe strictly along the 4 curved corner arcs (tapering to 0 at straight
    // integer-aligned horizontal/vertical edges so top/bottom/sides remain razor crisp).
    if r > 0.5 {
        let feather = 0.55 / ppp.max(1.0);
        let corner_specs = [
            (Pos2::new(rect.max.x - r, rect.min.y + r), -std::f32::consts::FRAC_PI_2, 0.0_f32),
            (Pos2::new(rect.max.x - r, rect.max.y - r), 0.0_f32, std::f32::consts::FRAC_PI_2),
            (Pos2::new(rect.min.x + r, rect.max.y - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
            (Pos2::new(rect.min.x + r, rect.min.y + r), std::f32::consts::PI, std::f32::consts::PI * 1.5),
        ];
        let arc_steps = 12_usize;
        for (center, a0, a1) in corner_specs {
            let mut prev_arc: Option<(u32, u32)> = None;
            for s in 0..=arc_steps {
                let f = s as f32 / arc_steps as f32;
                let a = a0 + (a1 - a0) * f;
                let nx = a.cos();
                let ny = a.sin();
                let diag = (2.0 * nx.abs() * ny.abs()).clamp(0.0, 1.0);
                let p_on = Pos2::new(center.x + r * nx, center.y + r * ny);
                let p_out = Pos2::new(p_on.x + nx * feather * diag, p_on.y + ny * feather * diag);
                let t = ((p_on.y - rect.min.y) / h).clamp(0.0, 1.0);
                let col = sample_vertical_gradient(stops, t);
                let in_idx = mesh.vertices.len() as u32;
                mesh.colored_vertex(p_on, col);
                let out_idx = mesh.vertices.len() as u32;
                mesh.colored_vertex(p_out, Color32::TRANSPARENT);
                if let Some((pi, po)) = prev_arc {
                    mesh.add_triangle(pi, po, out_idx);
                    mesh.add_triangle(pi, out_idx, in_idx);
                }
                prev_arc = Some((in_idx, out_idx));
            }
        }
    }

    painter.add(egui::Shape::mesh(mesh));
}

/// CapCut 10.0 `LocalMediaImport2.qml:2933-3453` + `SubtitlesImportItem.qml` + `GenAiButton.qml`
/// + `FusionUI.dll` exact metrics and colors for the empty Media panel (`Import` dropzone,
/// `"No media? Create with these tools"` divider with `2px` `CutLine`, and 3 `GenAiButton` cards).
const EMPTY_MEDIA_CARD_HEIGHT: f32 = 80.0;
const EMPTY_MEDIA_CARD_GAP: f32 = 7.0;
const EMPTY_MEDIA_DIVIDER_BOTTOM_MARGIN: f32 = 15.0;
const EMPTY_MEDIA_DIVIDER_TEXT_HEIGHT: f32 = 14.0;
const EMPTY_MEDIA_IMPORT_BOTTOM_MARGIN: f32 = 12.0;
const EMPTY_MEDIA_CUTLINE_HEIGHT: f32 = 2.0;
const EMPTY_MEDIA_IMPORT_ROW_VOFFSET: f32 = -12.0;
const EMPTY_MEDIA_IMPORT_PLUS_GAP: f32 = 9.0;
const EMPTY_MEDIA_IMPORT_TITLE_PX: f32 = 14.0;
const EMPTY_MEDIA_IMPORT_SUB_PX: f32 = 11.0;
const EMPTY_MEDIA_DIVIDER_TEXT_PX: f32 = 12.0;
/// `FusionUI.dll`: `LVColor.Text_Primary` `#E0E0E0`.
const EMPTY_MEDIA_IMPORT_TITLE_FG: Color32 = Color32::from_rgb(0xE0, 0xE0, 0xE0);
/// `FusionUI.dll`: `LVColor.Text_Tertiary` `#949494`.
const EMPTY_MEDIA_IMPORT_SUB_FG: Color32 = Color32::from_rgb(0x94, 0x94, 0x94);
/// `FusionUI.dll`: `LVColor.Text_Placeholder` `#7A7A7A`.
const EMPTY_MEDIA_DIVIDER_TEXT_FG: Color32 = Color32::from_rgb(0x7A, 0x7A, 0x7A);
/// `FusionUI.dll`: `LVColor.Line_Level2` `#14FFFFFF` composited over `#262626` (`#373737`).
const EMPTY_MEDIA_CUTLINE_COLOR: Color32 = Color32::from_rgb(0x37, 0x37, 0x37);
/// `FusionUI.dll`: `LVColor.Fill_Button_Level3` `#4F4F4F` (`SubtitlesImportItem.qml:87` hover).
const EMPTY_MEDIA_IMPORT_HOVER_BG: Color32 = Color32::from_rgb(0x4F, 0x4F, 0x4F);
/// `GenAiButton.qml:67` hover fill (`#333337`) and `LVColor.Text_Secondary` (`#CCCCCC`).
const GENAI_CARD_HOVER_BG: Color32 = Color32::from_rgb(0x33, 0x33, 0x37);
const GENAI_CARD_LABEL_FG: Color32 = Color32::from_rgb(0xCC, 0xCC, 0xCC);
/// `GenAiButton.qml:31` default `buttonTextTopMargin: 6` vs `LocalMediaImport2.qml:3443` `Record: 3`.
const GENAI_CARD_TEXT_TOP_MARGIN_DEFAULT: f32 = 6.0;
const GENAI_CARD_TEXT_TOP_MARGIN_RECORD: f32 = 3.0;

#[derive(Debug, Clone, Copy, PartialEq)]
struct EmptyMediaImportLayout {
    import_rect: Rect,
    divider_cy: f32,
    card_rects: [Rect; 3],
}

/// Computes exact empty-state rects inside `inner` (`12px` inset from the right Media content area):
/// `80px` bottom cards, `15px` bottomMargin + `14px` text + `12px` topMargin (`41px` divider band),
/// and remaining top height (`138px` at `1268×650`) for `barImportViewBtn2`.
fn compute_empty_media_import_layout(inner: Rect) -> EmptyMediaImportLayout {
    let card_h = EMPTY_MEDIA_CARD_HEIGHT
        .min((inner.height() * 0.35).max(58.0))
        .round();
    let cards_top = (inner.max.y - card_h).round();
    let divider_text_bottom = cards_top - EMPTY_MEDIA_DIVIDER_BOTTOM_MARGIN;
    let divider_text_top = divider_text_bottom - EMPTY_MEDIA_DIVIDER_TEXT_HEIGHT;
    let divider_cy = (divider_text_top + EMPTY_MEDIA_DIVIDER_TEXT_HEIGHT * 0.5).round();
    let import_bottom = (divider_text_top - EMPTY_MEDIA_IMPORT_BOTTOM_MARGIN)
        .max(inner.min.y + 60.0)
        .round();
    let import_rect = Rect::from_min_max(inner.min, Pos2::new(inner.max.x, import_bottom));

    // Exact CapCut `LocalMediaImport2.qml:3373-3441` 3-card row flush with `import_rect` left & right.
    let card_w_f = ((inner.width() - 2.0 * EMPTY_MEDIA_CARD_GAP) / 3.0).max(40.0);
    let c0_max_x = (inner.min.x + card_w_f).round();
    let c1_min_x = c0_max_x + EMPTY_MEDIA_CARD_GAP;
    let c1_max_x = (inner.min.x + 2.0 * card_w_f + EMPTY_MEDIA_CARD_GAP).round();
    let c2_min_x = c1_max_x + EMPTY_MEDIA_CARD_GAP;
    let card_rects = [
        Rect::from_min_max(Pos2::new(inner.min.x, cards_top), Pos2::new(c0_max_x, inner.max.y)),
        Rect::from_min_max(Pos2::new(c1_min_x, cards_top), Pos2::new(c1_max_x, inner.max.y)),
        Rect::from_min_max(Pos2::new(c2_min_x, cards_top), Pos2::new(inner.max.x, inner.max.y)),
    ];
    EmptyMediaImportLayout {
        import_rect,
        divider_cy,
        card_rects,
    }
}

/// Panel 1: Top-Left Media / Material Browser (`NewTabPanel.qml` + `NewMediaInspector.qml` + `LocalMediaImport2.qml`).
fn show_media_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let (header_rect, body_rect) =
        paint_panel_shell(ui.painter(), rect, EditorLayoutMetrics::PANEL_HEADER_HEIGHT);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let header_bg = rgb(EditorPalette::PANEL_HEADER_BG);
    let now = ui.input(|i| i.time);

    // --- 1A. Top Horizontal Category Tab Strip (`NewTabPanel.qml`, `NewTabItem.qml`) ---
    let tab_specs: [(MediaMainTab, &egui::TextureHandle, &egui::TextureHandle); 11] = [
        (MediaMainTab::Media, &editor_icons.tab_media, &editor_icons.tab_media_sel),
        (MediaMainTab::Audio, &editor_icons.tab_audio, &editor_icons.tab_audio_sel),
        (MediaMainTab::Text, &editor_icons.tab_text, &editor_icons.tab_text_sel),
        (MediaMainTab::Stickers, &editor_icons.tab_stickers, &editor_icons.tab_stickers_sel),
        (MediaMainTab::Effects, &editor_icons.tab_effects, &editor_icons.tab_effects_sel),
        (MediaMainTab::Transitions, &editor_icons.tab_transitions, &editor_icons.tab_transitions_sel),
        (MediaMainTab::Captions, &editor_icons.tab_captions, &editor_icons.tab_captions_sel),
        (MediaMainTab::Filters, &editor_icons.tab_filters, &editor_icons.tab_filters_sel),
        (MediaMainTab::Adjustment, &editor_icons.tab_adjust, &editor_icons.tab_adjust_sel),
        (MediaMainTab::Templates, &editor_icons.tab_templates, &editor_icons.tab_templates_sel),
        (MediaMainTab::AiAvatar, &editor_icons.tab_ai_avatar, &editor_icons.tab_ai_avatar_sel),
    ];

    // Exact CapCut `NewTabItem.qml` (`width: Math.max(40, title.implicitWidth)`, `font: LVFont.SubtitleSemibold10`)
    // and `NewTabPanel.qml` (`leftPadding: 4`, `rightPadding: 4`, `spacing: 9`).
    let tab_font_size = 10.0;
    let tab_widths: Vec<f32> = tab_specs
        .iter()
        .map(|(tab, _, _)| {
            let tw = cleartype_text.measure_width(
                ui,
                tab.label(),
                tab_font_size,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_PRIMARY),
                header_bg,
            );
            tw.max(40.0)
        })
        .collect();
    let tab_spacing = 9.0;
    let total_tabs_w: f32 =
        8.0 + tab_widths.iter().sum::<f32>() + tab_spacing * (tab_widths.len().saturating_sub(1) as f32);
    let needs_scroll = total_tabs_w > header_rect.width();
    let max_scroll_x = (total_tabs_w - header_rect.width()).max(0.0);
    if needs_scroll && ui.input(|i| i.pointer.hover_pos().is_some_and(|p| header_rect.contains(p))) {
        let delta = ui.input(|i| {
            if i.smooth_scroll_delta.x.abs() > 0.1 {
                -i.smooth_scroll_delta.x
            } else if i.smooth_scroll_delta.y.abs() > 0.1 {
                -i.smooth_scroll_delta.y
            } else {
                0.0
            }
        });
        if delta.abs() > 0.1 {
            ui_state.media_tab_scroll_x += delta;
        }
    }
    ui_state.media_tab_scroll_x = ui_state.media_tab_scroll_x.clamp(0.0, max_scroll_x);

    let show_left_arrow = needs_scroll && ui_state.media_tab_scroll_x > 0.5;
    let show_right_arrow = needs_scroll && ui_state.media_tab_scroll_x < max_scroll_x - 0.5;
    let left_arrow_hit = Rect::from_min_max(
        header_rect.min,
        Pos2::new(header_rect.min.x + 24.0, header_rect.max.y - 1.0),
    );
    let right_arrow_hit = Rect::from_min_max(
        Pos2::new(header_rect.max.x - 24.0, header_rect.min.y),
        Pos2::new(header_rect.max.x, header_rect.max.y - 1.0),
    );

    let tab_clip = header_rect;
    ui.scope_builder(egui::UiBuilder::new().max_rect(tab_clip), |ui| {
        ui.set_clip_rect(tab_clip);
        let mut tx = (header_rect.min.x + 4.0 - ui_state.media_tab_scroll_x).round();
        for (idx, &(tab, norm_tex, sel_tex)) in tab_specs.iter().enumerate() {
            let tw = tab_widths[idx];
            let trect = Rect::from_min_size(Pos2::new(tx, header_rect.min.y), Vec2::new(tw, header_rect.height()));
            let mut hit = trect.intersect(tab_clip);
            if show_left_arrow && hit.intersects(left_arrow_hit) {
                hit.min.x = hit.min.x.max(left_arrow_hit.max.x);
            }
            if show_right_arrow && hit.intersects(right_arrow_hit) {
                hit.max.x = hit.max.x.min(right_arrow_hit.min.x);
            }
            let resp = if hit.is_positive() {
                ui.interact(hit, egui::Id::NULL.with(("ed_mtab", idx)), Sense::click())
            } else {
                ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_mtab", idx)), Sense::hover())
            };
            let is_sel = state.active_media_tab == tab;
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                state.active_media_tab = tab;
            }
            let icon_tex = if is_sel { sel_tex } else { norm_tex };
            let icon_rect = Rect::from_min_size(
                Pos2::new((trect.center().x - 10.0).round(), (trect.min.y + 6.0).round()),
                Vec2::splat(20.0),
            );
            // SVGs already encode `#E5E5E5` / `#00C1CD`; keep full `#FFFFFF` tint so icons stay crisp.
            ui.painter().image(icon_tex.id(), icon_rect, uv, Color32::WHITE);
            let label_fg = if is_sel {
                rgb(EditorPalette::BRAND_CYAN)
            } else if resp.hovered() {
                Color32::WHITE
            } else {
                Color32::from_rgb(0xD5, 0xD5, 0xD8)
            };
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(trect.center().x.round(), (trect.min.y + 31.0).round()),
                tab.label(),
                tab_font_size,
                CtWeight::SemiBold,
                label_fg,
                header_bg,
            );
            tx += tw + tab_spacing;
        }
    });

    if show_left_arrow
        && paint_tab_scroll_page_btn(
            ui,
            left_arrow_hit,
            false,
            header_bg,
            &editor_icons.tab_scroll_left,
            uv,
            "ed_mtab_scroll_left",
        )
    {
        ui_state.media_tab_scroll_x = (ui_state.media_tab_scroll_x - header_rect.width()).max(0.0);
    }

    if show_right_arrow
        && paint_tab_scroll_page_btn(
            ui,
            right_arrow_hit,
            true,
            header_bg,
            &editor_icons.tab_scroll_right,
            uv,
            "ed_mtab_scroll_right",
        )
    {
        ui_state.media_tab_scroll_x = (ui_state.media_tab_scroll_x + header_rect.width()).min(max_scroll_x);
    }

    // --- 1B. Body Split: Left Accordion Tree (`108px`) + Right Import/AI Content ---
    let tree_w = EditorLayoutMetrics::MEDIA_TREE_WIDTH
        .min((body_rect.width() * 0.32).round())
        .max(88.0);
    let tree_rect = Rect::from_min_max(
        body_rect.min,
        Pos2::new(body_rect.min.x + tree_w, body_rect.max.y),
    );
    let content_rect = Rect::from_min_max(
        Pos2::new(tree_rect.max.x, body_rect.min.y),
        body_rect.max,
    );

    // Hairline vertical divider between left tree and right content (`#070709` measured 1:1 from CapCut 10.0).
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(tree_rect.max.x, body_rect.min.y),
            Vec2::new(1.0, body_rect.height()),
        ),
        CornerRadius::ZERO,
        Color32::from_rgb(0x07, 0x07, 0x09),
    );

    // Left Tree Accordion (`Import ^` -> Media / Timeline / Subprojects; `Yours v`; `Generate v [AI]`;
    // `Spaces v`; `Library v`; `Dreamina v`). Measured 1:1 from CapCut 10.0 at `1268×650`:
    // top margin `15px`, uniform `24px` pill height + `8px` gap (`32px` pitch) for all group & child
    // items (`relY = 15, 47, 79, 111, 143, 175, 207, 239, 271`), `#3B3B3B` pill fill on groups &
    // selected child (`Media`), clipping `Dreamina` cleanly at `relY = 282` (`12px` visible).
    let panel_bg = rgb(EditorPalette::PANEL_BG);
    let mut tree_row_count: usize = 0;
    for g in MediaTreeGroup::ALL {
        tree_row_count += 1;
        if state.is_group_expanded(g) {
            tree_row_count += g.children().len();
        }
    }
    let tree_content_h = 15.0 + (tree_row_count as f32) * 32.0;
    let tree_max_scroll = (tree_content_h - tree_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| tree_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            ui_state.media_tree_scroll_y = (ui_state.media_tree_scroll_y - dy).clamp(0.0, tree_max_scroll);
        }
    } else {
        ui_state.media_tree_scroll_y = ui_state.media_tree_scroll_y.clamp(0.0, tree_max_scroll);
    }

    ui.scope_builder(egui::UiBuilder::new().max_rect(tree_rect), |ui| {
        ui.set_clip_rect(tree_rect);
        let mut y = (tree_rect.min.y + 15.0 - ui_state.media_tree_scroll_y).round();
        let row_x = (tree_rect.min.x + 8.0).round();
        let row_w = (tree_rect.width() - 16.0).max(40.0);

        for group in MediaTreeGroup::ALL {
            let expanded = state.is_group_expanded(group);
            let group_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
            let hit = group_rect.intersect(tree_rect);
            let resp = if hit.is_positive() {
                ui.interact(hit, egui::Id::NULL.with(("ed_tgrp", group as usize)), Sense::click())
            } else {
                ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_tgrp", group as usize)), Sense::hover())
            };
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if resp.clicked() {
                state.toggle_group(group);
                if state.is_group_expanded(group) {
                    if group == MediaTreeGroup::Dreamina {
                        state.selected_tree_child = MediaTreeChild::DreaminaAssets;
                    } else if !group.children().contains(&state.selected_tree_child) {
                        if let Some(&first) = group.children().first() {
                            state.selected_tree_child = first;
                        }
                    }
                }
            }
            let group_bg = if resp.hovered() {
                Color32::from_rgb(0x45, 0x45, 0x48)
            } else {
                rgb(EditorPalette::TREE_GROUP_BG)
            };
            ui.painter().rect_filled(group_rect, CornerRadius::same(4), group_bg);
            let is_group_active = if group == MediaTreeGroup::Dreamina {
                state.selected_tree_child == MediaTreeChild::DreaminaAssets
            } else {
                group.children().contains(&state.selected_tree_child)
            };
            let text_fg = if is_group_active {
                rgb(EditorPalette::BRAND_CYAN)
            } else {
                rgb(EditorPalette::TEXT_PRIMARY)
            };
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(group_rect.min.x + 8.0, group_rect.center().y.round()),
                group.label(),
                11.0,
                if is_group_active { CtWeight::Medium } else { CtWeight::Regular },
                text_fg,
                group_bg,
            );
            // Tiny crisp chevron (`^` when expanded, `v` when collapsed).
            paint_small_chevron(
                ui.painter(),
                Pos2::new(group_rect.max.x - 11.0, group_rect.center().y.round()),
                expanded,
                if is_group_active {
                    rgb(EditorPalette::BRAND_CYAN)
                } else {
                    Color32::from_rgb(0x8E, 0x8E, 0x94)
                },
            );
            // Cyan `AI` corner badge on `Generate`.
            if group.has_ai_badge() {
                let badge = Rect::from_min_size(
                    Pos2::new((group_rect.max.x - 14.0).round(), (group_rect.min.y - 3.0).round()),
                    Vec2::new(15.0, 11.0),
                );
                let badge_bg = Color32::from_rgb(0x00, 0xD6, 0xE2);
                ui.painter().rect_filled(badge, CornerRadius::same(2), badge_bg);
                ui.painter().text(
                    badge.center(),
                    Align2::CENTER_CENTER,
                    "AI",
                    FontId::new(8.0, FontFamily::Proportional),
                    Color32::from_rgb(0x0B, 0x18, 0x1A),
                );
            }
            y += 32.0;

            if expanded {
                for &child in group.children() {
                    let child_rect = Rect::from_min_size(Pos2::new(row_x, y), Vec2::new(row_w, 24.0));
                    let chit = child_rect.intersect(tree_rect);
                    let cresp = if chit.is_positive() {
                        ui.interact(chit, egui::Id::NULL.with(("ed_tchild", child as usize)), Sense::click())
                    } else {
                        ui.interact(Rect::NOTHING, egui::Id::NULL.with(("ed_tchild", child as usize)), Sense::hover())
                    };
                    let selected = state.selected_tree_child == child;
                    if cresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if cresp.clicked() {
                        state.selected_tree_child = child;
                    }
                    let cbg = if selected {
                        let c = if cresp.hovered() {
                            Color32::from_rgb(0x45, 0x45, 0x48)
                        } else {
                            rgb(EditorPalette::TREE_ACTIVE_BG)
                        };
                        ui.painter().rect_filled(child_rect, CornerRadius::same(4), c);
                        c
                    } else if cresp.hovered() {
                        let c = Color32::from_rgb(0x2E, 0x2E, 0x32);
                        ui.painter().rect_filled(child_rect, CornerRadius::same(4), c);
                        c
                    } else {
                        panel_bg
                    };
                    let cfg = if selected {
                        rgb(EditorPalette::BRAND_CYAN)
                    } else {
                        rgb(EditorPalette::TEXT_SECONDARY)
                    };
                    let weight = if selected { CtWeight::Medium } else { CtWeight::Regular };
                    let max_lbl_w = (child_rect.width() - 14.0).max(24.0);
                    let raw_lbl = child.label();
                    let disp_lbl = if cleartype_text.measure_width(ui, raw_lbl, 11.0, weight, cfg, cbg) <= max_lbl_w {
                        raw_lbl.to_owned()
                    } else {
                        let mut s = String::new();
                        for ch in raw_lbl.chars() {
                            let cand = format!("{s}{ch}...");
                            if cleartype_text.measure_width(ui, &cand, 11.0, weight, cfg, cbg) > max_lbl_w {
                                break;
                            }
                            s.push(ch);
                        }
                        format!("{s}...")
                    };
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(child_rect.min.x + 8.0, child_rect.center().y.round()),
                        &disp_lbl,
                        11.0,
                        weight,
                        cfg,
                        cbg,
                    );
                    y += 32.0;
                }
            }
        }
    });

    // --- 1C. Right Content Area (`LocalMediaImport2.qml`: 12px padding -> 325×161 dropzone + 18px divider + 80px 3 cards) ---
    let pad_x = 12.0;
    let pad_top = 12.0;
    let pad_bot = 12.0;
    let inner = Rect::from_min_max(
        Pos2::new(content_rect.min.x + pad_x + 1.0, content_rect.min.y + pad_top),
        Pos2::new(content_rect.max.x - pad_x, content_rect.max.y - pad_bot),
    );
    if !inner.is_positive() {
        return;
    }

    if state.active_media_tab == MediaMainTab::Media
        && state.selected_tree_child == MediaTreeChild::Media
        && !state.imported_media.is_empty()
    {
        // CapCut 10.0 `LocalMediaImport.qml` populated toolbar:
        // Left: `+ Import` (`72×24`, `#3B3B3B`, dashed `[1,2]` -> `[2,1]` border, 12px cyan `+`, `5px` gap)
        //       + `8px` gap + `Record` (`64×24`, `#3B3B3B`, 14×14 camera, `#FFFFFF` label).
        // Right (`rightFunctionBar`, `width: 130`, `rightMargin: 12`):
        //       `Search` (`24×24`) `sep` (`1×8`) | `sep_ai` | `Grid/List` (`24×24`) | `Sort v` (`32×24`) | `Filter v` (`32×24`).
        let tb_layout = compute_media_toolbar_layout(content_rect);
        let top_y = tb_layout.top_y;
        let left_x = tb_layout.left_x;
        let btn_h = tb_layout.btn_h;
        let bar_cy = (top_y + btn_h * 0.5).round();

        // Rightmost `Filter v` button is present in both normal & search modes.
        let filter_rect = tb_layout.filter_btn;
        let imp_btn_rect = tb_layout.import_btn;
        let sort_btn_rect = tb_layout.sort_btn.unwrap_or(filter_rect);
        let toolbar_blank_gap = if ui_state.media_search_open {
            Rect::NOTHING
        } else {
            tb_layout.blank_gap
        };

        if ui_state.media_search_open {
            // CapCut `MaterialAISearchBar` (`Search media` + right `Filter v` button).
            let search_rect = Rect::from_min_max(
                Pos2::new(left_x, top_y),
                Pos2::new((filter_rect.min.x - 4.0).max(left_x + 80.0), top_y + btn_h),
            );
            let search_bg = Color32::from_rgb(0x14, 0x14, 0x14);
            ui.painter().rect(
                search_rect,
                CornerRadius::same(4),
                search_bg,
                Stroke::new(1.0, Color32::from_rgb(0x36, 0x36, 0x39)),
                StrokeKind::Inside,
            );
            ui.painter().image(
                editor_icons.media_bar_search.id(),
                Rect::from_center_size(
                    Pos2::new((search_rect.min.x + 12.0).round(), search_rect.center().y.round()),
                    Vec2::splat(13.0),
                ),
                uv,
                Color32::from_rgb(0x64, 0x64, 0x6A),
            );

            let is_empty = ui_state.media_search_query.is_empty();
            if is_empty {
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((search_rect.min.x + 24.0).round(), search_rect.center().y.round()),
                    "Search media",
                    10.5,
                    CtWeight::Regular,
                    Color32::from_rgb(0x74, 0x76, 0x74),
                    search_bg,
                );
            }
            let edit_rect = Rect::from_min_max(
                Pos2::new((search_rect.min.x + 20.0).round(), (search_rect.min.y + 5.0).round()),
                Pos2::new(
                    (search_rect.max.x - if is_empty { 6.0 } else { 22.0 }).max(search_rect.min.x + 24.0),
                    (search_rect.max.y - 3.0).round(),
                ),
            );
            let mut has_focus = false;
            ui.scope_builder(egui::UiBuilder::new().max_rect(edit_rect), |ui| {
                let mut visuals = ui.style().visuals.clone();
                visuals.extreme_bg_color = Color32::TRANSPARENT;
                visuals.selection.stroke = Stroke::NONE;
                visuals.text_cursor.stroke = if is_empty {
                    Stroke::NONE
                } else {
                    Stroke::new(1.0, Color32::from_rgb(0xE5, 0xE5, 0xE5))
                };
                ui.style_mut().visuals = visuals;
                let edit = ui.add(
                    egui::TextEdit::singleline(&mut ui_state.media_search_query)
                        .id(egui::Id::NULL.with("ed_media_search_input"))
                        .frame(egui::Frame::NONE)
                        .margin(egui::Margin::ZERO)
                        .desired_width(edit_rect.width())
                        .font(FontId::new(10.5, FontFamily::Proportional))
                        .text_color(Color32::from_rgb(0xE0, 0xE0, 0xE0)),
                );
                if ui_state.media_search_focus_req {
                    edit.request_focus();
                    ui_state.media_search_focus_req = false;
                }
                has_focus = edit.has_focus();
                if has_focus && ui.input(|i| i.key_pressed(egui::Key::Escape)) {
                    ui_state.media_search_query.clear();
                    ui_state.media_search_open = false;
                }
            });
            if is_empty && has_focus {
                let blink_on = ((now * 2.0).floor() as i64) % 2 == 0;
                if blink_on {
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            Pos2::new((search_rect.min.x + 20.0).round(), (search_rect.min.y + 6.0).round()),
                            Vec2::new(1.0, 12.0),
                        ),
                        CornerRadius::ZERO,
                        Color32::from_rgb(0xE5, 0xE5, 0xE5),
                    );
                }
                ui.ctx().request_repaint_after(std::time::Duration::from_millis(500));
            }
            if !is_empty {
                let clr_rect = Rect::from_center_size(
                    Pos2::new((search_rect.max.x - 10.0).round(), search_rect.center().y.round()),
                    Vec2::splat(14.0),
                );
                let clr_resp = ui.interact(clr_rect, egui::Id::NULL.with("ed_media_search_clr"), Sense::click());
                if clr_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let cc = clr_rect.center();
                ui.painter().circle_filled(cc, 6.0, Color32::from_rgb(0x2D, 0x2D, 0x31));
                ui.painter().line_segment(
                    [Pos2::new(cc.x - 2.5, cc.y - 2.5), Pos2::new(cc.x + 2.5, cc.y + 2.5)],
                    Stroke::new(1.1, Color32::from_rgb(0xA0, 0xA0, 0xA6)),
                );
                ui.painter().line_segment(
                    [Pos2::new(cc.x + 2.5, cc.y - 2.5), Pos2::new(cc.x - 2.5, cc.y + 2.5)],
                    Stroke::new(1.1, Color32::from_rgb(0xA0, 0xA0, 0xA6)),
                );
                if clr_resp.clicked() {
                    ui_state.media_search_query.clear();
                    ui_state.media_search_open = false;
                }
            } else if ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !search_rect.contains(p) && !filter_rect.contains(p))
            }) {
                ui_state.media_search_open = false;
            }
        } else {
            // Compact `[+ Import]` button (`72×24`, `LVColor.Fill_Button_Level2` `#3B3B3B`,
            // hover `#4F4F4F`, subtle dashed `White1A` border `[2, 1]` from `dashPattern: [1, 2]`).
            let imp_btn_resp = ui.interact(imp_btn_rect, egui::Id::NULL.with("ed_imp_bar_btn"), Sense::click());
            let imp_btn_bg = if imp_btn_resp.is_pointer_button_down_on() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x30, 0x30, 0x30)
            } else if imp_btn_resp.hovered() || ui_state.media_import_menu_open {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x4F, 0x4F, 0x4F)
            } else {
                Color32::from_rgb(0x3B, 0x3B, 0x3B)
            };
            ui.painter()
                .rect_filled(imp_btn_rect.shrink(0.5), CornerRadius::same(4), imp_btn_bg);
            paint_dashed_rounded_rect(
                ui.painter(),
                imp_btn_rect.shrink(0.5),
                3.5,
                1.0,
                Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x16),
                2.0,
                1.0,
            );
            let imp_label_w = cleartype_text.measure_width(
                ui,
                "Import",
                12.0,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_PRIMARY),
                imp_btn_bg,
            );
            let imp_row_w = (12.0 + 5.0 + imp_label_w).round();
            let imp_row_x = (imp_btn_rect.min.x + (imp_btn_rect.width() - imp_row_w) * 0.5).round();
            let imp_ic_c = Pos2::new((imp_row_x + 6.0).round(), bar_cy);
            ui.painter()
                .circle_filled(imp_ic_c, 6.0, rgb(EditorPalette::BRAND_CYAN));
            ui.painter().image(
                editor_icons.media_bar_import_plus.id(),
                Rect::from_center_size(imp_ic_c, Vec2::splat(12.0)),
                uv,
                Color32::WHITE,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((imp_row_x + 12.0 + 5.0).round(), bar_cy),
                "Import",
                12.0,
                CtWeight::SemiBold,
                rgb(EditorPalette::TEXT_PRIMARY),
                imp_btn_bg,
            );
            if imp_btn_resp.clicked() {
                ui_state.media_import_menu_open = !ui_state.media_import_menu_open;
                ui_state.media_sort_menu_open = false;
                ui_state.media_filter_menu_open = false;
            }

            // Compact `[Record]` button (`64×24`, `VEShellButton` `LVColor.White0A_Btn_Level2` `#3B3B3B`).
            let rec_btn_rect = tb_layout.record_btn;
            let rec_btn_resp = ui.interact(rec_btn_rect, egui::Id::NULL.with("ed_rec_bar_btn"), Sense::click());
            let rec_btn_bg = if rec_btn_resp.is_pointer_button_down_on() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x30, 0x30, 0x30)
            } else if rec_btn_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x4F, 0x4F, 0x4F)
            } else {
                Color32::from_rgb(0x3B, 0x3B, 0x3B)
            };
            ui.painter().rect_filled(rec_btn_rect, CornerRadius::same(4), rec_btn_bg);
            ui.painter().image(
                editor_icons.media_bar_record.id(),
                Rect::from_center_size(
                    Pos2::new((rec_btn_rect.min.x + 11.0).round(), bar_cy),
                    Vec2::splat(14.0),
                ),
                uv,
                Color32::WHITE,
            );
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((rec_btn_rect.min.x + 20.0).round(), bar_cy),
                "Record",
                12.0,
                CtWeight::SemiBold,
                Color32::WHITE,
                rec_btn_bg,
            );
            if rec_btn_resp.clicked() {
                ui_state.show_toast("Screen & camera recorder ready", now);
            }

            // Crisp `1×8` vertical dividers matching `LocalMediaImport.qml` (`sep` `White0A` `#373737`,
            // `MaterialIconSeparation` `rgba(255,255,255,0.12)` `#404040`).
            let paint_crisp_sep = |sep_rect: Option<Rect>, color: Color32| {
                if let Some(sr) = sep_rect {
                    let mut mesh = egui::Mesh::default();
                    push_crisp_quad(&mut mesh, sr, color);
                    ui.painter().add(egui::Shape::mesh(mesh));
                }
            };
            paint_crisp_sep(tb_layout.sep_search, Color32::from_rgb(0x37, 0x37, 0x37));
            paint_crisp_sep(tb_layout.sep_ai_leading, Color32::from_rgb(0x40, 0x40, 0x40));
            paint_crisp_sep(tb_layout.sep_view_sort, Color32::from_rgb(0x40, 0x40, 0x40));
            paint_crisp_sep(Some(tb_layout.sep_sort_filter), Color32::from_rgb(0x40, 0x40, 0x40));

            // Sort (`≡↓ v`) button (`32×24`: `material_order_left.svg` `20×20` + `compose_right_down.svg` `8×16`).
            if let Some(s_rect) = tb_layout.sort_btn {
                let sresp = ui.interact(s_rect, egui::Id::NULL.with("ed_mbar_sort"), Sense::click());
                if sresp.is_pointer_button_down_on() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        s_rect,
                        CornerRadius::same(4),
                        Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x1A),
                    );
                } else if sresp.hovered() || ui_state.media_sort_menu_open {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        s_rect,
                        CornerRadius::same(4),
                        if ui_state.media_sort_menu_open {
                            Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x26)
                        } else {
                            Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x1F)
                        },
                    );
                }
                ui.painter().image(
                    editor_icons.media_bar_sort.id(),
                    Rect::from_center_size(Pos2::new((s_rect.min.x + 12.0).round(), bar_cy), Vec2::splat(20.0)),
                    uv,
                    Color32::WHITE,
                );
                let sort_arrow = if ui_state.media_sort_menu_open {
                    editor_icons.media_bar_compose_up.id()
                } else {
                    editor_icons.media_bar_compose_down.id()
                };
                ui.painter().image(
                    sort_arrow,
                    Rect::from_center_size(Pos2::new((s_rect.min.x + 26.0).round(), bar_cy), Vec2::new(8.0, 16.0)),
                    uv,
                    Color32::WHITE,
                );
                if sresp.clicked() {
                    ui_state.media_sort_menu_open = !ui_state.media_sort_menu_open;
                    ui_state.media_filter_menu_open = false;
                    ui_state.media_import_menu_open = false;
                }
            }

            // Grid / List view toggle (`24×24`, `view_mode_grid.svg` / `view_mode_list.svg` `20×20`).
            if let Some(view_rect) = tb_layout.view_btn {
                let vresp = ui.interact(view_rect, egui::Id::NULL.with("ed_mbar_view"), Sense::click());
                if vresp.is_pointer_button_down_on() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        view_rect,
                        CornerRadius::same(4),
                        Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x1A),
                    );
                } else if vresp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        view_rect,
                        CornerRadius::same(4),
                        Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x1F),
                    );
                    let tip = if ui_state.media_list_mode { "List" } else { "Grid" };
                    let tip_bg = Color32::from_rgb(0x14, 0x14, 0x16);
                    let tip_w = cleartype_text.measure_width(ui, tip, 10.5, CtWeight::Regular, Color32::WHITE, tip_bg) + 14.0;
                    let tip_pos = Pos2::new((view_rect.center().x - tip_w * 0.5).round(), (view_rect.max.y + 6.0).round());
                    egui::Area::new(egui::Id::NULL.with("ed_mbar_view_tip"))
                        .order(egui::Order::Tooltip)
                        .fixed_pos(tip_pos)
                        .interactable(false)
                        .show(ui.ctx(), |ui| {
                            let (tr, _) = ui.allocate_exact_size(Vec2::new(tip_w, 22.0), Sense::hover());
                            ui.painter().rect(
                                tr,
                                CornerRadius::same(4),
                                tip_bg,
                                Stroke::new(1.0, Color32::from_rgb(0x2E, 0x2E, 0x32)),
                                StrokeKind::Inside,
                            );
                            cleartype_text.paint_center_w(ui, tr.center(), tip, 10.5, CtWeight::Regular, Color32::WHITE, tip_bg);
                        });
                }
                let vtex = if ui_state.media_list_mode {
                    editor_icons.media_bar_list.id()
                } else {
                    editor_icons.media_bar_grid.id()
                };
                ui.painter().image(
                    vtex,
                    Rect::from_center_size(view_rect.center(), Vec2::splat(20.0)),
                    uv,
                    Color32::WHITE,
                );
                if vresp.clicked() {
                    ui_state.media_list_mode = !ui_state.media_list_mode;
                }
            }

            // Search button (`24×24`, `HomeScene/resources/searchBtn.svg` `25×25`).
            if let Some(srch_rect) = tb_layout.search_btn {
                let qresp = ui.interact(srch_rect, egui::Id::NULL.with("ed_mbar_search"), Sense::click());
                if qresp.is_pointer_button_down_on() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        srch_rect,
                        CornerRadius::same(4),
                        Color32::from_rgb(0x1C, 0x1C, 0x1E),
                    );
                } else if qresp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(
                        srch_rect,
                        CornerRadius::same(4),
                        Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x14),
                    );
                }
                ui.painter().image(
                    editor_icons.media_bar_search_btn.id(),
                    srch_rect,
                    uv,
                    Color32::WHITE,
                );
                if qresp.clicked() {
                    ui_state.media_search_open = true;
                    ui_state.media_search_focus_req = true;
                    ui_state.media_sort_menu_open = false;
                    ui_state.media_filter_menu_open = false;
                    ui_state.media_import_menu_open = false;
                }
            }
        }

        // Rightmost `Filter v` button (`MaterialCommonFilterButton`: `32×24`, `filter_left.svg` `20×20`
        // + `compose_right_down.svg` `8×16`, always rendered in both normal & search modes).
        let fresp = ui.interact(filter_rect, egui::Id::NULL.with("ed_mbar_filter"), Sense::click());
        if fresp.is_pointer_button_down_on() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(
                filter_rect,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(0x00, 0x00, 0x00, 0x1A),
            );
        } else if fresp.hovered() || ui_state.media_filter_menu_open {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(
                filter_rect,
                CornerRadius::same(4),
                if ui_state.media_filter_menu_open {
                    Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x26)
                } else {
                    Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 0x1F)
                },
            );
        }
        let filter_active = ui_state.media_filter_kind != 0;
        let filter_tex = if filter_active {
            editor_icons.media_bar_filter_active.id()
        } else {
            editor_icons.media_bar_filter.id()
        };
        ui.painter().image(
            filter_tex,
            Rect::from_center_size(Pos2::new((filter_rect.min.x + 12.0).round(), bar_cy), Vec2::splat(20.0)),
            uv,
            Color32::WHITE,
        );
        let filter_arrow = match (filter_active, ui_state.media_filter_menu_open) {
            (false, false) => editor_icons.media_bar_compose_down.id(),
            (false, true) => editor_icons.media_bar_compose_up.id(),
            (true, false) => editor_icons.media_bar_compose_down_cyan.id(),
            (true, true) => editor_icons.media_bar_compose_up_cyan.id(),
        };
        ui.painter().image(
            filter_arrow,
            Rect::from_center_size(Pos2::new((filter_rect.min.x + 26.0).round(), bar_cy), Vec2::new(8.0, 16.0)),
            uv,
            Color32::WHITE,
        );
        if fresp.clicked() {
            ui_state.media_filter_menu_open = !ui_state.media_filter_menu_open;
            ui_state.media_sort_menu_open = false;
            ui_state.media_import_menu_open = false;
        }

        // Active filter breadcrumb (`All` / `Video` / `Audio` / `Image`, `Breadcrumb` `topMargin: 48, height: 16`).
        let filter_labels = ["All", "Video", "Audio", "Image"];
        let active_filter_label = filter_labels[ui_state.media_filter_kind.min(3)];
        let all_y = (content_rect.min.y + 48.0 + 8.0).round();
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, all_y),
            active_filter_label,
            11.0,
            CtWeight::Medium,
            rgb(EditorPalette::TEXT_PRIMARY),
            panel_bg,
        );

        // Bottom 41px `AI clipper` bar (`roughCutEnter`, `LocalMediaImport2.qml:964-1054` +
        // `AIClipperStatusBar.qml`). Starts 1px right of `tree_rect.max.x` so the vertical sidebar
        // divider (`#0E0E10`) runs unbroken all the way to the bottom of the Media panel.
        let clipper_rect = Rect::from_min_max(
            Pos2::new(
                content_rect.min.x + 1.0,
                (content_rect.max.y - AI_CLIPPER_CONTAINER_HEIGHT).max(all_y + 20.0).round(),
            ),
            content_rect.max,
        );

        // Filter & sort visible media indices.
        let query_lc = ui_state.media_search_query.trim().to_ascii_lowercase();
        let mut visible_indices: Vec<usize> = state
            .imported_media
            .iter()
            .enumerate()
            .filter(|(_, a)| {
                let kind_ok = match ui_state.media_filter_kind {
                    1 => a.kind == MediaAssetKind::Video,
                    2 => a.kind == MediaAssetKind::Audio,
                    3 => a.kind == MediaAssetKind::Photo,
                    _ => true,
                };
                let query_ok =
                    query_lc.is_empty() || a.file_name.to_ascii_lowercase().contains(&query_lc);
                kind_ok && query_ok
            })
            .map(|(i, _)| i)
            .collect();
        visible_indices.sort_by(|&ai, &bi| {
            let a = &state.imported_media[ai];
            let b = &state.imported_media[bi];
            let ord = match ui_state.media_sort_field {
                2 => a.file_name.to_ascii_lowercase().cmp(&b.file_name.to_ascii_lowercase()),
                3 => (a.kind as u8).cmp(&(b.kind as u8)),
                4 => a
                    .duration_secs
                    .partial_cmp(&b.duration_secs)
                    .unwrap_or(std::cmp::Ordering::Equal),
                _ => a.id.cmp(&b.id),
            };
            if ui_state.media_sort_latest_first { ord.reverse() } else { ord }
        });

        // Scrollable media asset area matching `LocalMediaImport2.qml` + `MediaInfoView.qml`:
        // Grid mode (`120×80`, `r=8`, `col_gap=16`, `row_pitch=112`) OR Filmstrip List mode (`full_w × 52`, `r=4`).
        let grid_rect = Rect::from_min_max(
            Pos2::new(content_rect.min.x, all_y + 12.0),
            Pos2::new(content_rect.max.x, clipper_rect.min.y),
        );
        let usable_w = (grid_rect.width() - 24.0).max(120.0);
        let (card_w, thumb_h, thumb_radius, cols, col_gap, row_gap) = if ui_state.media_list_mode {
            (usable_w, 52.0, 4_u8, 1_usize, 0.0, 12.0)
        } else {
            let cw = 120.0;
            let cg = 16.0;
            let c = (((usable_w + cg) / (cw + cg)).floor() as usize).max(1);
            (cw, 80.0, 8_u8, c, cg, 14.0)
        };
        let card_h = thumb_h + 18.0;
        let rows = visible_indices.len().div_ceil(cols);
        let total_grid_h = 4.0 + (rows as f32) * (card_h + row_gap);
        let max_grid_scroll = (total_grid_h - grid_rect.height()).max(0.0);
        if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| grid_rect.contains(p))) {
            let dy = ui.input(|i| i.smooth_scroll_delta.y);
            if dy.abs() > 0.1 {
                ui_state.media_grid_scroll_y =
                    (ui_state.media_grid_scroll_y - dy).clamp(0.0, max_grid_scroll);
            }
        } else {
            ui_state.media_grid_scroll_y = ui_state.media_grid_scroll_y.clamp(0.0, max_grid_scroll);
        }

        // Precompute visible card layout rects so CapCut 10.0 `VECollectionView` marquee box-selection
        // updates `state.selected_media_ids` on the exact same frame BEFORE cards render (zero-lag
        // cyan borders + `"N items selected"` footer), then overlays the translucent `selectedBox` on top.
        let card_entries: Vec<(u64, Rect, Rect)> = visible_indices
            .iter()
            .enumerate()
            .map(|(v_idx, &asset_idx)| {
                let col = v_idx % cols;
                let row = v_idx / cols;
                let cx = (left_x + (col as f32) * (card_w + col_gap)).round();
                let cy = (grid_rect.min.y + 4.0 - ui_state.media_grid_scroll_y
                    + (row as f32) * (card_h + row_gap))
                    .round();
                let thumb_rect = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(card_w, thumb_h));
                let card_rect = Rect::from_min_size(Pos2::new(cx, cy), Vec2::new(card_w, card_h));
                (state.imported_media[asset_idx].id, thumb_rect, card_rect)
            })
            .collect();

        // Advance active Media marquee box-selection (`VECollectionView` `selectedBox`).
        let mut media_marquee_box: Option<Rect> = None;
        if ui_state.dragging_media_id.is_some() || ui_state.media_click_over_popup {
            ui_state.media_marquee = None;
        } else if let Some(ref mut m) = ui_state.media_marquee {
            let (down, latest_pos, escape) = ui.input(|i| {
                (
                    i.pointer.primary_down(),
                    i.pointer.latest_pos(),
                    i.key_pressed(egui::Key::Escape),
                )
            });
            if escape || !down {
                ui_state.media_marquee = None;
            } else {
                if let Some(p) = latest_pos {
                    m.current_pos = p;
                }
                if !m.active && m.current_pos.distance(m.start_pos) >= MEDIA_MARQUEE_THRESHOLD_PX {
                    m.active = true;
                }
                if m.active {
                    let anchor_y = m.start_pos.y + (m.start_scroll_y - ui_state.media_grid_scroll_y);
                    let box_rect = Rect::from_two_pos(
                        Pos2::new(m.start_pos.x, anchor_y),
                        m.current_pos,
                    )
                    .intersect(grid_rect);
                    let pairs: Vec<(u64, Rect)> =
                        card_entries.iter().map(|&(id, _, cr)| (id, cr)).collect();
                    let next_sel = compute_media_marquee_selected_ids(
                        box_rect,
                        &pairs,
                        m.additive,
                        &m.base_selection,
                    );
                    let was_previewing = state.selected_media_id.is_some();
                    state.set_media_box_selection(next_sel);
                    if was_previewing {
                        state.is_playing = false;
                        state.preview_time_secs = 0.0;
                        ui_state.reset_player_cache();
                    }
                    media_marquee_box = Some(box_rect);
                    ui.ctx().request_repaint();
                }
            }
        }
        let marquee_active = media_marquee_box.is_some();

        // Deferred Media card selection/seek/autoplay event + hover tooltips.
        let mut media_action: Option<(u64, MediaCardClickOutcome)> = None;
        let mut media_ctrl_toggle: Option<u64> = None;
        let mut media_shift_range: Option<u64> = None;
        let mut rough_cut_tooltip: Option<(Pos2, String)> = None;
        let mut add_btn_tooltip: Option<Pos2> = None;
        let mut add_btn_add: Option<(u64, f32, f32)> = None;
        let mut drag_candidate: Option<MediaDragCandidate> = None;
        let dragging_media = ui_state.dragging_media_id.is_some();
        let mut hit_any_media_card = false;
        let (ctrl_mod, shift_mod) = ui.input(|i| (i.modifiers.ctrl || i.modifiers.command, i.modifiers.shift));
        ui.scope_builder(egui::UiBuilder::new().max_rect(grid_rect), |ui| {
            ui.set_clip_rect(grid_rect);
            if visible_indices.is_empty() {
                cleartype_text.paint_center_w(
                    ui,
                    grid_rect.center(),
                    "No matching media",
                    11.0,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_MUTED),
                    panel_bg,
                );
            }
            for (v_idx, &asset_idx) in visible_indices.iter().enumerate() {
                let asset = &state.imported_media[asset_idx];
                let (_, thumb_rect, card_rect) = card_entries[v_idx];
                let cx = thumb_rect.min.x;
                let keep_rect = card_rect.expand2(Vec2::new(5.0, 0.0)).intersect(grid_rect);
                if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| keep_rect.contains(p))) {
                    hit_any_media_card = true;
                }

                let is_selected = state.is_media_selected(asset.id);
                let is_preview_selected = state.selected_media_id == Some(asset.id);
                let is_dragging_this = ui_state.dragging_media_id == Some(asset.id)
                    || ui_state.dragging_media_ids.contains(&asset.id);
                let show_selected_chrome = is_selected && !is_dragging_this;
                let (mut in_ratio, mut out_ratio) = ui_state
                    .media_trim_ranges
                    .get(&asset.id)
                    .copied()
                    .unwrap_or((0.0, 1.0));
                let sel_min_x = (thumb_rect.min.x + in_ratio * thumb_rect.width()).round();
                let sel_max_x = (thumb_rect.min.x + out_ratio * thumb_rect.width()).round();
                let mut sel_rect = Rect::from_min_max(
                    Pos2::new(sel_min_x, thumb_rect.min.y),
                    Pos2::new(sel_max_x, thumb_rect.max.y),
                );

                // Priority interactive rough-cut trim handles (`ResourceInfoView.qml` L126-484).
                // Register the base card interaction FIRST (bottom hit layer) so outside trim
                // handles and the hover `+` (`Add to track`) circle button registered above it
                // always win hover, tooltip, and click priority (`ResourceInfoView.qml`).
                let hit_rect = card_rect.intersect(grid_rect);
                let resp = ui.interact(
                    hit_rect,
                    egui::Id::NULL.with(("ed_media_item", asset.id)),
                    Sense::click_and_drag(),
                );

                let mut handle_active = false;
                let mut handle_dragging = false;
                if show_selected_chrome && asset.kind != MediaAssetKind::Photo {
                    let min_span = (10.0 / thumb_rect.width().max(1.0)).min(0.4);
                    let left_hit = Rect::from_min_max(
                        Pos2::new(sel_rect.min.x - 4.0, sel_rect.min.y),
                        Pos2::new(sel_rect.min.x + 3.0, sel_rect.max.y),
                    )
                    .intersect(grid_rect);
                    let right_hit = Rect::from_min_max(
                        Pos2::new(sel_rect.max.x - 3.0, sel_rect.min.y),
                        Pos2::new(sel_rect.max.x + 4.0, sel_rect.max.y),
                    )
                    .intersect(grid_rect);
                    let l_resp = ui.interact(
                        left_hit,
                        egui::Id::NULL.with(("ed_media_trim_l", asset.id)),
                        Sense::drag(),
                    );
                    let r_resp = ui.interact(
                        right_hit,
                        egui::Id::NULL.with(("ed_media_trim_r", asset.id)),
                        Sense::drag(),
                    );
                    if l_resp.hovered() || l_resp.dragged() {
                        ui.ctx()
                            .set_cursor_image(Some(editor_icons.cursor_cut_left.clone()));
                        handle_active = true;
                        hit_any_media_card = true;
                    } else if r_resp.hovered() || r_resp.dragged() {
                        ui.ctx()
                            .set_cursor_image(Some(editor_icons.cursor_cut_right.clone()));
                        handle_active = true;
                        hit_any_media_card = true;
                    }
                    handle_dragging = l_resp.dragged() || r_resp.dragged();
                    if l_resp.dragged() || l_resp.drag_stopped() {
                        if let Some(p) = l_resp.interact_pointer_pos() {
                            in_ratio = ((p.x - thumb_rect.min.x) / thumb_rect.width().max(1.0))
                                .clamp(0.0, (out_ratio - min_span).max(0.0));
                            ui_state.media_trim_ranges.insert(asset.id, (in_ratio, out_ratio));
                            let t = (in_ratio as f64) * asset.duration_secs;
                            media_action = Some((
                                asset.id,
                                MediaCardClickOutcome::ScrubSelected {
                                    target_secs: t,
                                    immediate: l_resp.drag_stopped(),
                                },
                            ));
                            if l_resp.dragged() {
                                rough_cut_tooltip = Some((
                                    Pos2::new(p.x, thumb_rect.min.y - 6.0),
                                    ImportedMediaAsset::format_timecode(t, asset.fps),
                                ));
                            }
                        }
                    } else if r_resp.dragged() || r_resp.drag_stopped() {
                        if let Some(p) = r_resp.interact_pointer_pos() {
                            out_ratio = ((p.x - thumb_rect.min.x) / thumb_rect.width().max(1.0))
                                .clamp((in_ratio + min_span).min(1.0), 1.0);
                            ui_state.media_trim_ranges.insert(asset.id, (in_ratio, out_ratio));
                            let t = (out_ratio as f64) * asset.duration_secs;
                            media_action = Some((
                                asset.id,
                                MediaCardClickOutcome::ScrubSelected {
                                    target_secs: t,
                                    immediate: r_resp.drag_stopped(),
                                },
                            ));
                            if r_resp.dragged() {
                                rough_cut_tooltip = Some((
                                    Pos2::new(p.x, thumb_rect.min.y - 6.0),
                                    ImportedMediaAsset::format_timecode(t, asset.fps),
                                ));
                            }
                        }
                    }
                    sel_rect = Rect::from_min_max(
                        Pos2::new((thumb_rect.min.x + in_ratio * thumb_rect.width()).round(), thumb_rect.min.y),
                        Pos2::new((thumb_rect.min.x + out_ratio * thumb_rect.width()).round(), thumb_rect.max.y),
                    );
                }

                // Priority hover `+` button (`ResourceInfoView.qml` L546-594 `importBtn`, `18×18` cyan circle).
                // CapCut keeps `Qt.ArrowCursor` (`CursorIcon::Default`) over both the card body and `importBtnArea`
                // (`MediaInfoView.qml` L751/L830/L879 & `ResourceInfoView.qml` L586).
                let add_btn_rect = compute_media_add_btn_rect(thumb_rect, sel_rect, show_selected_chrome);
                let thumb_hit = thumb_rect.intersect(grid_rect);
                let pointer_over_thumb = !handle_active
                    && !handle_dragging
                    && !dragging_media
                    && !marquee_active
                    && ui.input(|i| i.pointer.hover_pos().is_some_and(|p| thumb_hit.contains(p)));
                let mut add_btn_hovered = false;
                let mut add_btn_clicked = false;
                if pointer_over_thumb {
                    let add_hit = add_btn_rect.intersect(grid_rect);
                    if add_hit.is_positive() {
                        let add_resp = ui.interact(
                            add_hit,
                            egui::Id::NULL.with(("ed_media_add_btn", asset.id)),
                            Sense::click(),
                        );
                        if add_resp.hovered() {
                            add_btn_hovered = true;
                            hit_any_media_card = true;
                            add_btn_tooltip =
                                Some(Pos2::new(add_btn_rect.center().x, add_btn_rect.max.y + 4.0));
                        }
                        if add_resp.clicked() {
                            add_btn_clicked = true;
                            hit_any_media_card = true;
                            add_btn_add = Some((asset.id, in_ratio, out_ratio));
                        }
                    }
                }

                let card_hovered =
                    (pointer_over_thumb || add_btn_hovered) && !handle_active && !dragging_media;
                // Record a potential drag-out press (left or right button) on the card thumbnail (`VEDataItem.qml`).
                if !handle_active && !add_btn_hovered && !dragging_media {
                    let (prim, sec, press) = ui.input(|i| {
                        (
                            i.pointer.primary_pressed(),
                            i.pointer.secondary_pressed(),
                            i.pointer.interact_pos(),
                        )
                    });
                    if let Some(p) = press.filter(|p| (prim || sec) && thumb_hit.contains(*p)) {
                        drag_candidate = Some(MediaDragCandidate {
                            media_id: asset.id,
                            press_pos: p,
                        });
                    }
                }
                if !handle_active && !add_btn_hovered && !add_btn_clicked && !dragging_media && !marquee_active {
                    if resp.clicked() && ctrl_mod {
                        hit_any_media_card = true;
                        media_ctrl_toggle = Some(asset.id);
                    } else if resp.clicked() && shift_mod && state.has_media_selection() {
                        hit_any_media_card = true;
                        media_shift_range = Some(asset.id);
                    } else if let Some(outcome) = resolve_media_card_interaction(
                        is_preview_selected,
                        state.is_playing,
                        asset.kind == MediaAssetKind::Photo,
                        asset.duration_secs,
                        in_ratio,
                        out_ratio,
                        thumb_rect,
                        resp.interact_pointer_pos(),
                        resp.clicked(),
                        resp.dragged(),
                        resp.drag_stopped(),
                    ) {
                        hit_any_media_card = true;
                        media_action = Some((asset.id, outcome));
                    }
                }

                // Thumbnail container (`LVColor.Fill_Background_Level5` = `#3B3B3B`, `r=8` Grid / `r=4` List).
                let card_bg = Color32::from_rgb(0x3B, 0x3B, 0x3B);
                ui.painter()
                    .rect_filled(thumb_rect, CornerRadius::same(thumb_radius), card_bg);

                if ui_state.media_list_mode {
                    // Filmstrip row mode: rounded multi-frame contact strip (matching CapCut List view).
                    if let Some(strip) = ui_state.media_filmstrips.get(&asset.id) {
                        let ts = strip.resolution_vec2();
                        let scale = thumb_rect.height() / ts.y.max(1.0);
                        let draw_w = (ts.x * scale).max(1.0);
                        let u_max = (thumb_rect.width() / draw_w).min(1.0);
                        let strip_uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(u_max, 1.0));
                        egui::Image::from_texture((strip.id(), thumb_rect.size()))
                            .uv(strip_uv)
                            .corner_radius(CornerRadius::same(thumb_radius))
                            .paint_at(ui, thumb_rect);
                    } else if let Some(tex) = ui_state.media_textures.get(&asset.id) {
                        egui::Image::from_texture((tex.id(), thumb_rect.size()))
                            .corner_radius(CornerRadius::same(thumb_radius))
                            .paint_at(ui, thumb_rect);
                    }
                } else if let Some(tex) = ui_state.media_textures.get(&asset.id) {
                    let ts = tex.resolution_vec2();
                    if ts.x > 0.0 && ts.y > 0.0 {
                        let scale = (thumb_rect.width() / ts.x).min(thumb_rect.height() / ts.y);
                        let draw_sz = Vec2::new((ts.x * scale).round(), (ts.y * scale).round());
                        let draw_rect = Rect::from_center_size(thumb_rect.center(), draw_sz);
                        let touches_edge = (draw_sz.x >= thumb_rect.width() - 2.0)
                            && (draw_sz.y >= thumb_rect.height() - 2.0);
                        if touches_edge {
                            egui::Image::from_texture((tex.id(), draw_sz))
                                .corner_radius(CornerRadius::same(thumb_radius))
                                .paint_at(ui, draw_rect);
                        } else {
                            ui.painter().image(tex.id(), draw_rect, uv, Color32::WHITE);
                        }
                    }
                } else {
                    cleartype_text.paint_center_w(
                        ui,
                        thumb_rect.center(),
                        if asset.kind == MediaAssetKind::Audio { "Audio" } else { "Media" },
                        10.0,
                        CtWeight::Medium,
                        rgb(EditorPalette::TEXT_MUTED),
                        card_bg,
                    );
                }

                // Clean top-right duration label (`00:14`, `MediaInfoView.qml` L591-616: `rightMargin: 4, topMargin: 4`).
                if state.is_media_added_to_timeline(asset.id) {
                    // `ResourceInfoView.qml` `addedTag`: dark translucent `"Added"` pill at `leftMargin: 4, topMargin: 4`.
                    let tag_bg = Color32::from_rgba_unmultiplied(0, 0, 0, 175);
                    let tag_w = cleartype_text.measure_width(
                        ui,
                        "Added",
                        9.5,
                        CtWeight::Regular,
                        Color32::WHITE,
                        Color32::from_rgb(0x1E, 0x1E, 0x1E),
                    ) + 8.0;
                    let tag_rect = Rect::from_min_size(
                        Pos2::new(thumb_rect.min.x + 4.0, thumb_rect.min.y + 4.0),
                        Vec2::new(tag_w.round(), 16.0),
                    );
                    ui.painter().rect_filled(tag_rect, CornerRadius::same(3), tag_bg);
                    cleartype_text.paint_center_w(
                        ui,
                        tag_rect.center().round(),
                        "Added",
                        9.5,
                        CtWeight::Regular,
                        Color32::WHITE,
                        Color32::from_rgb(0x1E, 0x1E, 0x1E),
                    );
                }
                if asset.kind != MediaAssetKind::Photo {
                    let dur_str = asset.format_card_duration();
                    if ui_state.media_list_mode {
                        let dur_pos = Pos2::new((thumb_rect.max.x - 5.0).round(), (thumb_rect.min.y + 10.0).round());
                        let dur_font = FontId::new(10.0, FontFamily::Proportional);
                        ui.painter().text(
                            Pos2::new(dur_pos.x + 1.0, dur_pos.y + 1.0),
                            Align2::RIGHT_CENTER,
                            &dur_str,
                            dur_font.clone(),
                            Color32::from_rgba_unmultiplied(0, 0, 0, 175),
                        );
                        ui.painter().text(
                            dur_pos,
                            Align2::RIGHT_CENTER,
                            &dur_str,
                            dur_font,
                            Color32::from_rgb(0xF2, 0xF2, 0xF5),
                        );
                    } else {
                        let dur_w = cleartype_text.measure_width(
                            ui,
                            &dur_str,
                            10.0,
                            CtWeight::Regular,
                            Color32::from_rgb(0xE8, 0xE8, 0xEC),
                            card_bg,
                        );
                        let dur_x = (thumb_rect.max.x - dur_w - 5.0).round();
                        let dur_y = (thumb_rect.min.y + 10.5).round();
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(dur_x, dur_y),
                            &dur_str,
                            10.0,
                            CtWeight::Regular,
                            Color32::from_rgb(0xE8, 0xE8, 0xEC),
                            card_bg,
                        );
                    }
                }

                // Selected state (`ResourceInfoView.qml` L59-275, L486-506):
                // 1) Dim trimmed regions outside `[in_ratio, out_ratio]`,
                // 2) `#00C1CD` 2px cyan rounded border (`r=8` Grid / `r=4` List),
                // 3) `playLine` white vertical seek bar (`z: 3`, on top of border, clipped to rounded card),
                // 4) `L-S.svg` & `R-S.svg` (`3×18`) white pill tabs OUTSIDE the left & right cyan edges.
                // Hidden on the underlying card while that asset is actively being dragged (`grabDragger`).
                if show_selected_chrome {
                    let trim_dim = Color32::from_rgba_unmultiplied(0, 0, 0, 130);
                    if sel_rect.min.x > thumb_rect.min.x + 0.5 {
                        ui.painter().rect_filled(
                            Rect::from_min_max(thumb_rect.min, Pos2::new(sel_rect.min.x, thumb_rect.max.y)),
                            CornerRadius { nw: thumb_radius, sw: thumb_radius, ne: 0, se: 0 },
                            trim_dim,
                        );
                    }
                    if sel_rect.max.x < thumb_rect.max.x - 0.5 {
                        ui.painter().rect_filled(
                            Rect::from_min_max(Pos2::new(sel_rect.max.x, thumb_rect.min.y), thumb_rect.max),
                            CornerRadius { nw: 0, sw: 0, ne: thumb_radius, se: thumb_radius },
                            trim_dim,
                        );
                    }
                    ui.painter().rect_stroke(
                        sel_rect,
                        CornerRadius::same(thumb_radius),
                        Stroke::new(2.0, Color32::from_rgb(0x00, 0xC1, 0xCD)),
                        StrokeKind::Inside,
                    );

                    // White vertical seek axle (`ResourceInfoView.qml` `playLine`, `z: 3`), shown only
                    // for the single active previewed media card (hidden during marquee/multi-select).
                    if is_preview_selected && asset.kind != MediaAssetKind::Photo {
                        let (disp_time, disp_playing) = match media_action {
                            Some((id, MediaCardClickOutcome::SelectAndAutoPlay { target_secs, auto_play }))
                                if id == asset.id =>
                            {
                                (target_secs, auto_play)
                            }
                            Some((id, MediaCardClickOutcome::SeekSelected { target_secs, keep_playing, .. }))
                                if id == asset.id =>
                            {
                                (target_secs, keep_playing)
                            }
                            Some((id, MediaCardClickOutcome::ScrubSelected { target_secs, .. }))
                                if id == asset.id =>
                            {
                                (target_secs, state.is_playing)
                            }
                            _ => (state.preview_time_secs, state.is_playing),
                        };
                        let progress = (disp_time / asset.duration_secs.max(0.001)).clamp(0.0, 1.0) as f32;
                        if let Some(lx) = compute_media_playline_x(
                            thumb_rect,
                            progress,
                            disp_playing,
                            handle_dragging,
                        ) {
                            let r = thumb_radius as f32;
                            let inset_y = if lx < thumb_rect.min.x + r {
                                let dx = (thumb_rect.min.x + r) - lx;
                                r - (r * r - dx * dx).max(0.0).sqrt()
                            } else if lx > thumb_rect.max.x - r {
                                let dx = lx - (thumb_rect.max.x - r);
                                r - (r * r - dx * dx).max(0.0).sqrt()
                            } else {
                                0.0
                            };
                            ui.painter().vline(
                                lx,
                                (thumb_rect.min.y + inset_y)..=(thumb_rect.max.y - inset_y),
                                Stroke::new(1.5, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 215)),
                            );
                        }
                    }

                    // Outside `3×18` `L-S.svg` & `R-S.svg` rough-cut trim handles (`leftMargin: -3, rightMargin: -3`).
                    let handle_y = (sel_rect.center().y - 9.0).round();
                    let left_handle_rect = Rect::from_min_size(
                        Pos2::new((sel_rect.min.x - 3.0).round(), handle_y),
                        Vec2::new(3.0, 18.0),
                    );
                    let right_handle_rect = Rect::from_min_size(
                        Pos2::new(sel_rect.max.x.round(), handle_y),
                        Vec2::new(3.0, 18.0),
                    );
                    ui.painter().image(
                        editor_icons.media_handle_left.id(),
                        left_handle_rect,
                        uv,
                        Color32::WHITE,
                    );
                    ui.painter().image(
                        editor_icons.media_handle_right.id(),
                        right_handle_rect,
                        uv,
                        Color32::WHITE,
                    );
                } else if card_hovered {
                    ui.painter().rect_stroke(
                        thumb_rect,
                        CornerRadius::same(thumb_radius),
                        Stroke::new(1.0, Color32::from_rgb(0x5A, 0x5A, 0x60)),
                        StrokeKind::Inside,
                    );
                }

                // CapCut hover `18×18` cyan `+` circle (`ResourceInfoView.qml` L546-594 `importBtn` + `add.svg`).
                if card_hovered && !handle_dragging {
                    let btn_fill = if add_btn_hovered {
                        rgb(EditorPalette::BRAND_CYAN_HOVER)
                    } else {
                        rgb(EditorPalette::BRAND_CYAN)
                    };
                    ui.painter().circle_filled(add_btn_rect.center(), 9.0, btn_fill);
                    ui.painter().image(
                        editor_icons.media_card_add.id(),
                        add_btn_rect,
                        uv,
                        Color32::WHITE,
                    );
                }

                // Filename below thumbnail (`MediaInfoView.qml` L642, L808-819: `topMargin: 4, leftMargin: 4`, `OverlineRegular10`).
                let fname_fg = Color32::from_rgb(0x9E, 0x9E, 0xA4);
                let disp_name = elide_middle_filename(
                    ui,
                    cleartype_text,
                    &asset.file_name,
                    10.0,
                    (card_w - 8.0).max(40.0),
                    fname_fg,
                    panel_bg,
                );
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((cx + 4.0).round(), (thumb_rect.max.y + 11.0).round()),
                    &disp_name,
                    10.0,
                    CtWeight::Regular,
                    fname_fg,
                    panel_bg,
                );
            }

            // CapCut 10.0 `VECollectionView` translucent marquee rubber-band rectangle (`selectedBox`,
            // `r=2`, `LVColor.White0A` fill `#363636` / `LVColor.White1A` border `#3E3E3E`).
            if let Some(box_rect) = media_marquee_box {
                if box_rect.width() >= 1.0 && box_rect.height() >= 1.0 {
                    ui.painter().rect(
                        box_rect,
                        CornerRadius::same(2),
                        MEDIA_MARQUEE_FILL,
                        Stroke::new(1.0, MEDIA_MARQUEE_BORDER),
                        StrokeKind::Inside,
                    );
                }
            }
        });
        if let Some((tip_anchor, tip_text)) = rough_cut_tooltip {
            let tip_bg = Color32::from_rgb(0x14, 0x14, 0x16);
            let tip_w = cleartype_text.measure_width(ui, &tip_text, 10.0, CtWeight::Regular, Color32::WHITE, tip_bg) + 12.0;
            let tip_pos = Pos2::new((tip_anchor.x - tip_w * 0.5).round(), (tip_anchor.y - 20.0).round());
            egui::Area::new(egui::Id::NULL.with("ed_media_roughcut_tip"))
                .order(egui::Order::Tooltip)
                .fixed_pos(tip_pos)
                .interactable(false)
                .show(ui.ctx(), |ui| {
                    let (tr, _) = ui.allocate_exact_size(Vec2::new(tip_w, 20.0), Sense::hover());
                    ui.painter().rect(
                        tr,
                        CornerRadius::same(4),
                        tip_bg,
                        Stroke::new(1.0, Color32::from_rgb(0x2E, 0x2E, 0x32)),
                        StrokeKind::Inside,
                    );
                    cleartype_text.paint_center_w(ui, tr.center(), &tip_text, 10.0, CtWeight::Regular, Color32::WHITE, tip_bg);
                });
        }
        if let Some(tip_anchor) = add_btn_tooltip {
            let tip_text = "Add to track";
            let tip_bg = Color32::from_rgb(0x14, 0x14, 0x16);
            let tip_w =
                cleartype_text.measure_width(ui, tip_text, 10.0, CtWeight::Regular, Color32::WHITE, tip_bg)
                    + 12.0;
            let tip_pos = Pos2::new((tip_anchor.x - tip_w * 0.5).round(), tip_anchor.y.round());
            egui::Area::new(egui::Id::NULL.with("ed_media_add_btn_tip"))
                .order(egui::Order::Tooltip)
                .fixed_pos(tip_pos)
                .interactable(false)
                .show(ui.ctx(), |ui| {
                    let (tr, _) = ui.allocate_exact_size(Vec2::new(tip_w, 20.0), Sense::hover());
                    ui.painter().rect(
                        tr,
                        CornerRadius::same(4),
                        tip_bg,
                        Stroke::new(1.0, Color32::from_rgb(0x2E, 0x2E, 0x32)),
                        StrokeKind::Inside,
                    );
                    cleartype_text.paint_center_w(
                        ui,
                        tr.center(),
                        tip_text,
                        10.0,
                        CtWeight::Regular,
                        Color32::WHITE,
                        tip_bg,
                    );
                });
        }
        if let Some((id, in_r, out_r)) = add_btn_add {
            let selected = state.selected_media_ids_effective();
            let batch: Vec<(u64, f32, f32)> = if selected.len() > 1 && selected.contains(&id) {
                selected
                    .iter()
                    .map(|&mid| {
                        let (lo, hi) = ui_state
                            .media_trim_ranges
                            .get(&mid)
                            .copied()
                            .unwrap_or((0.0, 1.0));
                        (mid, lo, hi)
                    })
                    .collect()
            } else {
                vec![(id, in_r, out_r)]
            };
            if !state
                .add_media_batch_to_timeline(&batch, media_import::local_time_hms())
                .is_empty()
            {
                ui_state.reset_player_cache();
                for &(mid, _, _) in &batch {
                    if let Some(asset) = state.media_by_id(mid) {
                        ui_state.ensure_asset_scrub_cache(asset, ui.ctx().clone());
                    }
                }
                media_action = None;
            }
        }
        if let Some(toggle_id) = media_ctrl_toggle {
            let was_previewing = state.selected_media_id.is_some();
            state.toggle_media_selected(toggle_id);
            if was_previewing && state.selected_media_id.is_none() {
                state.is_playing = false;
                state.preview_time_secs = 0.0;
                ui_state.reset_player_cache();
            }
            media_action = None;
        } else if let Some(target_id) = media_shift_range {
            let existing = state.selected_media_ids_effective();
            let anchor_id = existing.first().copied().unwrap_or(target_id);
            let ordered_ids: Vec<u64> = card_entries.iter().map(|&(id, _, _)| id).collect();
            if let (Some(a), Some(b)) = (
                ordered_ids.iter().position(|&id| id == anchor_id),
                ordered_ids.iter().position(|&id| id == target_id),
            ) {
                let (lo, hi) = if a <= b { (a, b) } else { (b, a) };
                let was_previewing = state.selected_media_id.is_some();
                state.set_media_box_selection(ordered_ids[lo..=hi].to_vec());
                if was_previewing {
                    state.is_playing = false;
                    state.preview_time_secs = 0.0;
                    ui_state.reset_player_cache();
                }
            }
            media_action = None;
        }
        if drag_candidate.is_some() {
            ui_state.media_drag_candidate = drag_candidate;
        }
        if let Some((id, outcome)) = media_action {
            ui_state.playback_clip_id = None;
            match outcome {
                MediaCardClickOutcome::SelectAndAutoPlay {
                    target_secs,
                    auto_play,
                } => {
                    state.select_single_media(id);
                    state.clear_timeline_selection();
                    state.preview_time_secs = target_secs;
                    state.is_playing = auto_play;
                    ui_state.stop_playback();
                    ui_state.seek_worker.flush_and_cancel();
                    ui_state.scrub_cache.set_playback_active(state.is_playing);
                    ui_state.player_live_texture = None;
                    ui_state.player_still_req_key = None;
                    ui_state.last_scrub_frame_key = None;
                    ui_state.audio_levels = [0.0, 0.0];
                    if state.is_playing
                        && ui_state.player_target_phys_size.0 > 0
                        && ui_state.player_target_phys_size.1 > 0
                    {
                        if let Some(asset) = state.selected_media().cloned() {
                            if asset.kind != MediaAssetKind::Photo {
                                let desired_phys =
                                    media_playback::compute_viewport_playback_dimensions(
                                        asset.width,
                                        asset.height,
                                        ui_state.player_target_phys_size.0,
                                        ui_state.player_target_phys_size.1,
                                    );
                                ui_state.playback = Some(VideoPlaybackEngine::start(
                                    &asset,
                                    state.preview_time_secs,
                                    desired_phys,
                                    ui.ctx().clone(),
                                ));
                            }
                        }
                    }
                    ui.ctx().request_repaint();
                }
                MediaCardClickOutcome::SeekSelected {
                    target_secs,
                    reset_trim,
                    keep_playing,
                } => {
                    if reset_trim {
                        ui_state.media_trim_ranges.insert(id, (0.0, 1.0));
                    }
                    state.preview_time_secs = target_secs;
                    state.is_playing = keep_playing;
                    if let Some(asset) = state.selected_media().cloned() {
                        let desired_phys = media_playback::compute_viewport_playback_dimensions(
                            asset.width,
                            asset.height,
                            ui_state.player_target_phys_size.0,
                            ui_state.player_target_phys_size.1,
                        );
                        if state.is_playing && asset.kind != MediaAssetKind::Photo {
                            ui_state.seek_worker.flush_and_cancel();
                            ui_state.stop_playback();
                            ui_state.scrub_cache.set_playback_active(true);
                            ui_state.playback = Some(VideoPlaybackEngine::start(
                                &asset,
                                state.preview_time_secs,
                                desired_phys,
                                ui.ctx().clone(),
                            ));
                            ui.ctx().request_repaint();
                        } else if asset.kind == MediaAssetKind::Video {
                            ui_state.stop_playback();
                            ui_state.scrub_cache.set_playback_active(false);
                            ui_state.player_still_req_key =
                                Some((asset.id, desired_phys.0, desired_phys.1));
                            let _ = ui_state.apply_cached_scrub_frame(
                                ui.ctx(),
                                asset.id,
                                state.preview_time_secs,
                                0.35,
                            );
                            ui_state.seek_worker.request(
                                asset.id,
                                asset.path.clone(),
                                state.preview_time_secs,
                                desired_phys,
                                SeekMode::Exact,
                                ui.ctx().clone(),
                            );
                        }
                    }
                }
                MediaCardClickOutcome::ScrubSelected {
                    target_secs,
                    immediate,
                } => {
                    state.is_playing = false;
                    ui_state.stop_playback();
                    ui_state.scrub_cache.set_playback_active(false);
                    ui_state.audio_levels = [0.0, 0.0];
                    state.preview_time_secs = target_secs;
                    if let Some(asset) = state.selected_media().cloned() {
                        if asset.kind == MediaAssetKind::Video {
                            let desired_phys = media_playback::compute_viewport_playback_dimensions(
                                asset.width,
                                asset.height,
                                ui_state.player_target_phys_size.0,
                                ui_state.player_target_phys_size.1,
                            );
                            ui_state.player_still_req_key =
                                Some((asset.id, desired_phys.0, desired_phys.1));
                            let hit = ui_state.apply_cached_scrub_frame(
                                ui.ctx(),
                                asset.id,
                                state.preview_time_secs,
                                0.35,
                            );
                            if immediate {
                                ui_state.last_fast_scrub_key = None;
                                ui_state.seek_worker.request(
                                    asset.id,
                                    asset.path.clone(),
                                    state.preview_time_secs,
                                    desired_phys,
                                    SeekMode::Exact,
                                    ui.ctx().clone(),
                                );
                            } else if !hit {
                                let bucket = (state.preview_time_secs * 30.0).round() as i64;
                                if ui_state.last_fast_scrub_key != Some((asset.id, bucket)) {
                                    ui_state.last_fast_scrub_key = Some((asset.id, bucket));
                                    ui_state.seek_worker.request(
                                        asset.id,
                                        asset.path.clone(),
                                        state.preview_time_secs,
                                        desired_phys,
                                        SeekMode::FastScrub,
                                        ui.ctx().clone(),
                                    );
                                }
                            }
                            ui.ctx().request_repaint();
                        }
                    }
                }
            }
        }

        // CapCut `VECollectionView.qml:217` + `LocalMediaImport2.qml:1843-1857,3214`:
        // clicking blank Media grid space starts a potential marquee rubber-band multi-select (and
        // deselects on click when not holding Ctrl); clicking the toolbar blank gap deselects.
        let (is_prim, is_sec, press_pos) = ui.input(|i| {
            (
                i.pointer.primary_pressed(),
                i.pointer.secondary_pressed(),
                i.pointer.interact_pos(),
            )
        });
        if let Some(pos) = press_pos {
            if is_prim
                && grid_rect.contains(pos)
                && !hit_any_media_card
                && !dragging_media
                && !ui_state.media_click_over_popup
            {
                ui_state.media_marquee = Some(MediaMarqueeState {
                    start_pos: pos,
                    start_scroll_y: ui_state.media_grid_scroll_y,
                    current_pos: pos,
                    active: false,
                    additive: ctrl_mod,
                    base_selection: if ctrl_mod {
                        state.selected_media_ids_effective()
                    } else {
                        Vec::new()
                    },
                });
            }
            if !ctrl_mod
                && classify_media_deselect_click(
                    pos,
                    is_prim,
                    is_sec,
                    grid_rect,
                    toolbar_blank_gap,
                    Rect::NOTHING,
                    hit_any_media_card,
                    false,
                )
            {
                ui_state.media_click_deselect_requested = true;
            }
        }

        // Paint CapCut 10.0 `roughCutEnter` (`LocalMediaImport2.qml:964-1080`) +
        // `AIClipperStatusBar.qml` (`41px` total: `2px` `#1C1C1C` top separator + `39px` `#303030`
        // body with square corners, `20×20` `ai_clipper.svg`, horizontal gradient `"AI clipper"`,
        // right-aligned `#80FFFFFF` elided hint + hover tooltip, vertical 5-stop cyan-mint
        // `"Start clipping"` button, and vertical `#A875FF -> #6D8CFF` `"Try free"` pill).
        let title_measure_w = cleartype_text.measure_width(
            ui,
            "AI clipper",
            12.0,
            CtWeight::Medium,
            Color32::from_rgb(0x00, 0xE1, 0xEC),
            AI_CLIPPER_BG,
        );
        let btn_text_w = cleartype_text.measure_width(
            ui,
            "Start clipping",
            12.0,
            CtWeight::Medium,
            Color32::BLACK,
            Color32::from_rgb(0x00, 0xE1, 0xEC),
        );
        let free_text_w = cleartype_text.measure_width(
            ui,
            "Try free",
            8.0,
            CtWeight::SemiBold,
            Color32::WHITE,
            Color32::from_rgb(0x8B, 0x80, 0xFF),
        );
        let clipper_layout = compute_ai_clipper_bar_layout(
            content_rect,
            all_y + 20.0,
            title_measure_w,
            btn_text_w,
            free_text_w,
        );

        // Background bar interaction (`z: -1`, `AIClipperStatusBar.qml:100-108`) registered before
        // the button so `"Start clipping"` wins hit-testing and `PointingHand` cursor on top.
        let bar_resp = ui.interact(
            clipper_layout.bar_rect,
            egui::Id::NULL.with("ed_ai_clipper_bar"),
            Sense::click(),
        );
        let start_resp = ui.interact(
            clipper_layout.start_btn_rect,
            egui::Id::NULL.with("ed_ai_clipper_start"),
            Sense::click(),
        );

        // Top 2px `#1C1C1C` divider (`1px` `aicutSeperator` + `1px` `AIClipperStatusBar` border)
        // + `#303030` bar fill (`radius: 0`).
        ui.painter().rect_filled(
            clipper_layout.top_divider_rect,
            CornerRadius::ZERO,
            AI_CLIPPER_DIVIDER_COLOR,
        );
        ui.painter().rect_filled(
            clipper_layout.fill_rect,
            CornerRadius::ZERO,
            AI_CLIPPER_BG,
        );

        // Left group: `20×20` `ai_clipper.svg` + `4px` spacing + horizontal gradient `"AI clipper"`.
        ui.painter().image(
            editor_icons.ai_clipper.id(),
            clipper_layout.icon_rect,
            uv,
            Color32::WHITE,
        );
        let rendered_title_w = cleartype_text.paint_left_center_ai_clipper(
            ui,
            clipper_layout.title_pos,
            "AI clipper",
            12.0,
            CtWeight::Medium,
            AI_CLIPPER_BG,
        );

        // Right CTA button: `AIClipperGradientButton.qml` (`h=22`, `r=4`, 5-stop vertical gradient,
        // `#33FFFFFF` hover / `#99FFFFFF` pressed overlay, `#000000` 12px Medium centered text).
        let start_pressed = start_resp.is_pointer_button_down_on();
        let start_hovered = start_resp.hovered();
        if start_hovered || start_pressed {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let ppp = ui.ctx().pixels_per_point().max(1.0);
        paint_vertical_gradient_rounded_rect(
            ui.painter(),
            clipper_layout.start_btn_rect,
            AI_CLIPPER_BUTTON_RADIUS,
            &AI_CLIPPER_BUTTON_GRADIENT,
            ppp,
        );
        let btn_overlay_alpha: u8 = if start_pressed {
            0x99
        } else if start_hovered {
            0x33
        } else {
            0x00
        };
        if btn_overlay_alpha > 0 {
            ui.painter().rect_filled(
                clipper_layout.start_btn_rect,
                CornerRadius::same(AI_CLIPPER_BUTTON_RADIUS as u8),
                Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, btn_overlay_alpha),
            );
        }
        let btn_h = clipper_layout.start_btn_rect.height().max(1.0);
        let btn_bg_tag: u64 = match btn_overlay_alpha {
            0x99 => 0xA1C1_0003,
            0x33 => 0xA1C1_0002,
            _ => 0xA1C1_0001,
        };
        cleartype_text.paint_center_w_bg_fn(
            ui,
            clipper_layout.start_btn_rect.center(),
            Pos2::new(clipper_layout.start_btn_rect.width() * 0.5, btn_h * 0.5),
            "Start clipping",
            12.0,
            CtWeight::Medium,
            Color32::BLACK,
            0xFF,
            btn_bg_tag,
            move |_rx, ry| {
                let base = sample_vertical_gradient(&AI_CLIPPER_BUTTON_GRADIENT, (ry / btn_h).clamp(0.0, 1.0));
                if btn_overlay_alpha > 0 {
                    composite_white_overlay(base, btn_overlay_alpha)
                } else {
                    base
                }
            },
        );

        // `"Try free"` pill badge (`AIClipperStatusBar.qml:503-525`): `topMargin: 5`, `rightMargin: 12`
        // (flush with `"Start clipping"` right edge), `r=3`, vertical `#A875FF -> #6D8CFF`,
        // `#E6FFFFFF` 8px SemiBold centered text.
        paint_vertical_gradient_rounded_rect(
            ui.painter(),
            clipper_layout.free_badge_rect,
            AI_CLIPPER_FREE_BADGE_RADIUS,
            &AI_CLIPPER_FREE_BADGE_GRADIENT,
            ppp,
        );
        let badge_h = clipper_layout.free_badge_rect.height().max(1.0);
        cleartype_text.paint_center_w_bg_fn(
            ui,
            clipper_layout.free_badge_rect.center(),
            Pos2::new(clipper_layout.free_badge_rect.width() * 0.5, badge_h * 0.5),
            "Try free",
            8.0,
            CtWeight::SemiBold,
            Color32::WHITE,
            0xE6,
            0xA1C1_0010,
            move |_rx, ry| {
                sample_vertical_gradient(&AI_CLIPPER_FREE_BADGE_GRADIENT, (ry / badge_h).clamp(0.0, 1.0))
            },
        );

        if start_resp.clicked() || bar_resp.clicked() {
            ui_state.show_toast("AI clipper ready for selected media", now);
        }

        // Middle description (`AIClipperStatusBar.qml:318-371`): 11px Regular `#80FFFFFF` over
        // `#303030` (`#989898`), right-aligned inside `descriptionBox` (`16px` gap on both sides),
        // `ElideRight` (`...`) with hover tooltip when truncated.
        let desc_min_x = (clipper_layout.title_pos.x + rendered_title_w + 16.0).round();
        let desc_max_x = (clipper_layout.start_btn_rect.min.x - 16.0).round().max(desc_min_x);
        let avail_status_w = (desc_max_x - desc_min_x).max(0.0);
        let sel_count = if ui_state.dragging_media_id.is_some() {
            0
        } else {
            state.selected_media_count()
        };
        let status_owned = if sel_count > 0 {
            format!("{sel_count} items selected")
        } else {
            "Select media to get started".to_owned()
        };
        let raw_status = status_owned.as_str();
        if avail_status_w >= 12.0 {
            let full_w = cleartype_text.measure_width(
                ui,
                raw_status,
                11.0,
                CtWeight::Regular,
                AI_CLIPPER_DESC_FG,
                AI_CLIPPER_BG,
            );
            let (disp_status, truncated) = if full_w <= avail_status_w {
                (raw_status.to_owned(), false)
            } else {
                let mut s = String::new();
                for ch in raw_status.chars() {
                    let cand = format!("{s}{ch}...");
                    if cleartype_text.measure_width(
                        ui,
                        &cand,
                        11.0,
                        CtWeight::Regular,
                        AI_CLIPPER_DESC_FG,
                        AI_CLIPPER_BG,
                    ) > avail_status_w
                    {
                        break;
                    }
                    s.push(ch);
                }
                (format!("{s}..."), true)
            };
            let sw = cleartype_text.measure_width(
                ui,
                &disp_status,
                11.0,
                CtWeight::Regular,
                AI_CLIPPER_DESC_FG,
                AI_CLIPPER_BG,
            );
            let sx = (desc_max_x - sw).max(desc_min_x).round();
            let clip_cy = clipper_layout.bar_rect.center().y.round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(sx, clip_cy),
                &disp_status,
                11.0,
                CtWeight::Regular,
                AI_CLIPPER_DESC_FG,
                AI_CLIPPER_BG,
            );

            // `LVToolTip` (`AIClipperStatusBar.qml:361-368`): shown 4px above description when truncated & hovered.
            if truncated {
                let desc_hit = Rect::from_min_size(
                    Pos2::new(sx, (clip_cy - 8.0).round()),
                    Vec2::new(sw.min(avail_status_w), 16.0),
                );
                let hovered_desc = ui.input(|i| {
                    i.pointer
                        .hover_pos()
                        .is_some_and(|p| desc_hit.contains(p))
                });
                if hovered_desc {
                    let tip_bg = Color32::from_rgb(0x14, 0x14, 0x16);
                    let tip_w = cleartype_text.measure_width(
                        ui,
                        raw_status,
                        10.0,
                        CtWeight::Regular,
                        Color32::WHITE,
                        tip_bg,
                    ) + 12.0;
                    let screen = ui.ctx().content_rect();
                    let tip_x = (desc_hit.center().x - tip_w * 0.5)
                        .clamp(screen.min.x + 6.0, (screen.max.x - tip_w - 6.0).max(screen.min.x + 6.0))
                        .round();
                    let tip_y = (desc_hit.min.y - 4.0 - 20.0).round();
                    egui::Area::new(egui::Id::NULL.with("ed_ai_clipper_desc_tip"))
                        .order(egui::Order::Tooltip)
                        .fixed_pos(Pos2::new(tip_x, tip_y))
                        .interactable(false)
                        .show(ui.ctx(), |ui| {
                            let (tr, _) = ui.allocate_exact_size(Vec2::new(tip_w, 20.0), Sense::hover());
                            ui.painter().rect(
                                tr,
                                CornerRadius::same(4),
                                tip_bg,
                                Stroke::new(1.0, Color32::from_rgb(0x2E, 0x2E, 0x32)),
                                StrokeKind::Inside,
                            );
                            cleartype_text.paint_center_w(
                                ui,
                                tr.center(),
                                raw_status,
                                10.0,
                                CtWeight::Regular,
                                Color32::WHITE,
                                tip_bg,
                            );
                        });
                }
            }
        }

        // Popups: `+ Import` (`From device` / `From library`), `Sort v`, and `Filter v`.
        if ui_state.media_import_menu_open && !ui_state.media_search_open {
            show_media_import_popup(
                ui,
                imp_btn_rect,
                compute_media_import_popup_pos_for_toolbar(imp_btn_rect),
                state,
                ui_state,
                editor_icons,
                cleartype_text,
                uv,
            );
        }

        if ui_state.media_sort_menu_open && !ui_state.media_search_open {
            // CapCut `LocalMediaImport2.qml` `SortMenu`: `listItemHeight: 28`, `spacing: 4`, `padding: 6`, `radius: 8`.
            let pop_w = 160.0;
            let row_h = 28.0;
            let row_gap = 4.0;
            let pop_h = 12.0 + 5.0 * row_h + 4.0 * row_gap + 11.0 + 2.0 * row_h + row_gap;
            let pop_pos = Pos2::new(
                (sort_btn_rect.max.x - pop_w + 46.0)
                    .clamp(content_rect.min.x + 4.0, (content_rect.max.x - pop_w - 4.0).max(content_rect.min.x + 4.0))
                    .round(),
                (sort_btn_rect.max.y + 8.0).round(),
            );
            let pop_rect = Rect::from_min_size(pop_pos, Vec2::new(pop_w, pop_h));
            if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| pop_rect.contains(p))) {
                ui_state.media_click_over_popup = true;
            }
            let mut close_sort = ui.input(|i| i.key_pressed(egui::Key::Escape));
            egui::Area::new(egui::Id::NULL.with("ed_media_sort_popup"))
                .order(egui::Order::Tooltip)
                .fixed_pos(pop_pos)
                .interactable(true)
                .show(ui.ctx(), |ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(pop_w, pop_h), Sense::hover());
                    let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                    paint_lv_menu_surface(ui.painter(), rect, 8);
                    let mut ry = rect.min.y + 6.0;
                    for (idx, label) in ["Time imported", "Time created", "Name", "Type", "Duration"].into_iter().enumerate() {
                        let row = Rect::from_min_size(Pos2::new(rect.min.x + 6.0, ry), Vec2::new(rect.width() - 12.0, row_h));
                        let resp = ui.interact(row, egui::Id::NULL.with(("ed_msort_f", idx)), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                            ui.painter().rect_filled(row, CornerRadius::same(4), h);
                            h
                        } else {
                            menu_bg
                        };
                        if ui_state.media_sort_field == idx {
                            let c = Pos2::new((row.min.x + 17.0).round(), row.center().y.round());
                            let cyan = rgb(EditorPalette::BRAND_CYAN);
                            ui.painter().line_segment([Pos2::new(c.x - 3.8, c.y + 0.3), Pos2::new(c.x - 1.0, c.y + 3.2)], Stroke::new(1.6, cyan));
                            ui.painter().line_segment([Pos2::new(c.x - 1.0, c.y + 3.2), Pos2::new(c.x + 4.2, c.y - 2.8)], Stroke::new(1.6, cyan));
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new((row.min.x + 35.0).round(), row.center().y.round()),
                            label,
                            11.0,
                            CtWeight::SemiBold,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            rbg,
                        );
                        if resp.clicked() {
                            ui_state.media_sort_field = idx;
                            close_sort = true;
                        }
                        ry += row_h + if idx < 4 { row_gap } else { 0.0 };
                    }
                    // Divider line between sort field & sort direction.
                    ui.painter().hline(
                        (rect.min.x + 8.0)..=(rect.max.x - 8.0),
                        (ry + 5.0).round(),
                        Stroke::new(1.0, Color32::from_rgb(0x3F, 0x3F, 0x43)),
                    );
                    ry += 11.0;
                    for (d_idx, (is_latest, label)) in [(true, "Latest to earliest"), (false, "Earliest to latest")].into_iter().enumerate() {
                        let row = Rect::from_min_size(Pos2::new(rect.min.x + 6.0, ry), Vec2::new(rect.width() - 12.0, row_h));
                        let resp = ui.interact(row, egui::Id::NULL.with(("ed_msort_d", is_latest)), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                            ui.painter().rect_filled(row, CornerRadius::same(4), h);
                            h
                        } else {
                            menu_bg
                        };
                        if ui_state.media_sort_latest_first == is_latest {
                            let c = Pos2::new((row.min.x + 17.0).round(), row.center().y.round());
                            let cyan = rgb(EditorPalette::BRAND_CYAN);
                            ui.painter().line_segment([Pos2::new(c.x - 3.8, c.y + 0.3), Pos2::new(c.x - 1.0, c.y + 3.2)], Stroke::new(1.6, cyan));
                            ui.painter().line_segment([Pos2::new(c.x - 1.0, c.y + 3.2), Pos2::new(c.x + 4.2, c.y - 2.8)], Stroke::new(1.6, cyan));
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new((row.min.x + 35.0).round(), row.center().y.round()),
                            label,
                            11.0,
                            CtWeight::SemiBold,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            rbg,
                        );
                        if resp.clicked() {
                            ui_state.media_sort_latest_first = is_latest;
                            close_sort = true;
                        }
                        ry += row_h + if d_idx == 0 { row_gap } else { 0.0 };
                    }
                });
            let click_away = ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !pop_rect.contains(p) && !sort_btn_rect.contains(p))
            });
            if close_sort || click_away {
                ui_state.media_sort_menu_open = false;
            }
        }

        if ui_state.media_filter_menu_open {
            // CapCut `LocalMediaImport2.qml` `filterModeOptionMenu`: `listItemHeight: 28`, `spacing: 4`, `padding: 6`, `radius: 8`.
            let pop_w = 112.0;
            let row_h = 28.0;
            let row_gap = 4.0;
            let pop_h = 12.0 + 4.0 * row_h + 3.0 * row_gap;
            let pop_pos = Pos2::new(
                (filter_rect.max.x - pop_w + 10.0).round(),
                (filter_rect.max.y + 8.0).round(),
            );
            let pop_rect = Rect::from_min_size(pop_pos, Vec2::new(pop_w, pop_h));
            if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| pop_rect.contains(p))) {
                ui_state.media_click_over_popup = true;
            }
            let mut close_flt = ui.input(|i| i.key_pressed(egui::Key::Escape));
            egui::Area::new(egui::Id::NULL.with("ed_media_filter_popup"))
                .order(egui::Order::Tooltip)
                .fixed_pos(pop_pos)
                .interactable(true)
                .show(ui.ctx(), |ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(pop_w, pop_h), Sense::hover());
                    let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                    paint_lv_menu_surface(ui.painter(), rect, 8);
                    for (idx, label) in ["All", "Video", "Audio", "Image"].into_iter().enumerate() {
                        let row = Rect::from_min_size(
                            Pos2::new(rect.min.x + 6.0, rect.min.y + 6.0 + (idx as f32) * (row_h + row_gap)),
                            Vec2::new(rect.width() - 12.0, row_h),
                        );
                        let resp = ui.interact(row, egui::Id::NULL.with(("ed_mflt_opt", idx)), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                            ui.painter().rect_filled(row, CornerRadius::same(4), h);
                            h
                        } else {
                            menu_bg
                        };
                        if ui_state.media_filter_kind == idx {
                            let c = Pos2::new((row.min.x + 17.0).round(), row.center().y.round());
                            let cyan = rgb(EditorPalette::BRAND_CYAN);
                            ui.painter().line_segment([Pos2::new(c.x - 3.8, c.y + 0.3), Pos2::new(c.x - 1.0, c.y + 3.2)], Stroke::new(1.6, cyan));
                            ui.painter().line_segment([Pos2::new(c.x - 1.0, c.y + 3.2), Pos2::new(c.x + 4.2, c.y - 2.8)], Stroke::new(1.6, cyan));
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new((row.min.x + 35.0).round(), row.center().y.round()),
                            label,
                            11.0,
                            CtWeight::SemiBold,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            rbg,
                        );
                        if resp.clicked() {
                            ui_state.media_filter_kind = idx;
                            close_flt = true;
                        }
                    }
                });
            let click_away = ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !pop_rect.contains(p) && !filter_rect.contains(p))
            });
            if close_flt || click_away {
                ui_state.media_filter_menu_open = false;
            }
        }
    } else if state.active_media_tab == MediaMainTab::Media
        && state.selected_tree_child == MediaTreeChild::Media
    {
        // Exact CapCut 10.0 `LocalMediaImport2.qml:2933-3453` + `SubtitlesImportItem.qml` + `GenAiButton.qml`:
        // `138px` Import dropzone, `41px` `"No media? Create with these tools"` band (`12 + 14 + 15`), `80px` 3 cards.
        let empty_layout = compute_empty_media_import_layout(inner);
        let import_rect = empty_layout.import_rect;

        // Large Import dropzone (`SubtitlesImportItem.qml:85-93`: radius 8, `#3B3B3B` idle / `#4F4F4F` hover,
        // `1px` dashed `[1, 2]` border).
        let imp_resp = ui.interact(import_rect, egui::Id::NULL.with("ed_import_box"), Sense::click());
        let imp_bg = if imp_resp.hovered() && !ui_state.media_import_menu_open {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            EMPTY_MEDIA_IMPORT_HOVER_BG
        } else {
            rgb(EditorPalette::IMPORT_BOX_BG)
        };
        ui.painter().rect_filled(import_rect, CornerRadius::same(8), imp_bg);
        paint_dashed_rounded_rect(
            ui.painter(),
            import_rect.shrink(0.5),
            7.5,
            1.0,
            Color32::from_rgb(0x46, 0x46, 0x49),
            1.0,
            2.0,
        );

        let sub_fg = EMPTY_MEDIA_IMPORT_SUB_FG;
        let sub_single = "Drag and drop videos, photos, and audio files here";
        let sub_single_w = cleartype_text.measure_width(
            ui,
            sub_single,
            EMPTY_MEDIA_IMPORT_SUB_PX,
            CtWeight::Regular,
            sub_fg,
            imp_bg,
        );
        let fits_single_line = sub_single_w <= (import_rect.width() - 48.0);

        // Center lockup (`LocalMediaImport2.qml:2959-2982`): `18×18` cyan circle (`+`), `9px` gap,
        // `Import` (`14px` SemiBold `#E0E0E0`), `verticalCenterOffset: -12`.
        let imp_label = "Import";
        let imp_tw = cleartype_text.measure_width(
            ui,
            imp_label,
            EMPTY_MEDIA_IMPORT_TITLE_PX,
            CtWeight::SemiBold,
            EMPTY_MEDIA_IMPORT_TITLE_FG,
            imp_bg,
        );
        let row_w = 18.0 + EMPTY_MEDIA_IMPORT_PLUS_GAP + imp_tw;
        let row_cy = (import_rect.center().y + EMPTY_MEDIA_IMPORT_ROW_VOFFSET).round();
        let circle_center = Pos2::new((import_rect.center().x - row_w * 0.5 + 9.0).round(), row_cy);
        ui.painter()
            .circle_filled(circle_center, 9.0, rgb(EditorPalette::BRAND_CYAN));
        ui.painter().image(
            editor_icons.import_plus.id(),
            Rect::from_center_size(circle_center, Vec2::splat(18.0)),
            uv,
            Color32::WHITE,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((circle_center.x + 9.0 + EMPTY_MEDIA_IMPORT_PLUS_GAP).round(), row_cy),
            imp_label,
            EMPTY_MEDIA_IMPORT_TITLE_PX,
            CtWeight::SemiBold,
            EMPTY_MEDIA_IMPORT_TITLE_FG,
            imp_bg,
        );

        // Subtitle below (`SubtitlesImportItem.qml:313-331`: `11px` Regular `#949494`, `topMargin: 8` below `importRow`).
        let sub_y = (row_cy + 24.0).round();
        if fits_single_line {
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(import_rect.center().x.round(), sub_y),
                sub_single,
                EMPTY_MEDIA_IMPORT_SUB_PX,
                CtWeight::Regular,
                sub_fg,
                imp_bg,
            );
        } else {
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(import_rect.center().x.round(), sub_y),
                "Drag and drop videos, photos, and",
                EMPTY_MEDIA_IMPORT_SUB_PX,
                CtWeight::Regular,
                sub_fg,
                imp_bg,
            );
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(import_rect.center().x.round(), (sub_y + 15.0).round()),
                "audio files here",
                EMPTY_MEDIA_IMPORT_SUB_PX,
                CtWeight::Regular,
                sub_fg,
                imp_bg,
            );
        }
        if imp_resp.clicked() {
            ui_state.media_import_menu_open = !ui_state.media_import_menu_open;
        }
        if ui_state.media_import_menu_open {
            show_media_import_popup(
                ui,
                import_rect,
                compute_media_import_popup_pos_for_dropzone(import_rect),
                state,
                ui_state,
                editor_icons,
                cleartype_text,
                uv,
            );
        }

        // Divider row (`LocalMediaImport2.qml:3261-3335`): `NoMaterialText` (`12px` Regular `#7A7A7A`,
        // `bottomMargin: 15`) + `2px` `CutLine` (`#373737` = `Line_Level2` over `#262626`, `8px` gaps).
        let div_cy = empty_layout.divider_cy;
        let div_label = "No media? Create with these tools";
        let div_tw = cleartype_text.measure_width(
            ui,
            div_label,
            EMPTY_MEDIA_DIVIDER_TEXT_PX,
            CtWeight::Regular,
            EMPTY_MEDIA_DIVIDER_TEXT_FG,
            panel_bg,
        );
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(inner.center().x.round(), div_cy),
            div_label,
            EMPTY_MEDIA_DIVIDER_TEXT_PX,
            CtWeight::Regular,
            EMPTY_MEDIA_DIVIDER_TEXT_FG,
            panel_bg,
        );
        let line_gap = 8.0;
        let left_line_end = (inner.center().x - div_tw * 0.5 - line_gap).round();
        let right_line_start = (inner.center().x + div_tw * 0.5 + line_gap).round();
        let line_top = (div_cy - EMPTY_MEDIA_CUTLINE_HEIGHT * 0.5).round();
        if left_line_end > inner.min.x + 4.0 {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(inner.min.x, line_top),
                    Pos2::new(left_line_end, line_top + EMPTY_MEDIA_CUTLINE_HEIGHT),
                ),
                CornerRadius::ZERO,
                EMPTY_MEDIA_CUTLINE_COLOR,
            );
        }
        if inner.max.x > right_line_start + 4.0 {
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(right_line_start, line_top),
                    Pos2::new(inner.max.x, line_top + EMPTY_MEDIA_CUTLINE_HEIGHT),
                ),
                CornerRadius::ZERO,
                EMPTY_MEDIA_CUTLINE_COLOR,
            );
        }

        // 3 Equal-width AI tool cards (`GenAiButton.qml` + `LocalMediaImport2.qml:3363-3453`):
        // `Generate` (`topMargin 6`), `AI avatars` (`topMargin 6`), `Record` (`topMargin 3`).
        let cards: [(&str, &egui::TextureHandle, f32); 3] = [
            ("Generate", &editor_icons.ai_generate, GENAI_CARD_TEXT_TOP_MARGIN_DEFAULT),
            ("AI avatars", &editor_icons.ai_avatars, GENAI_CARD_TEXT_TOP_MARGIN_DEFAULT),
            ("Record", &editor_icons.record, GENAI_CARD_TEXT_TOP_MARGIN_RECORD),
        ];
        for (i, &(label, tex, text_top_margin)) in cards.iter().enumerate() {
            let crect = empty_layout.card_rects[i];
            let card_h = crect.height();
            let cresp = ui.interact(crect, egui::Id::NULL.with(("ed_ai_card", i)), Sense::click());
            let cbg = if cresp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                GENAI_CARD_HOVER_BG
            } else {
                rgb(EditorPalette::PANEL_HEADER_BG)
            };
            ui.painter().rect(
                crect,
                CornerRadius::same(8),
                cbg,
                Stroke::new(1.0, rgb(EditorPalette::CARD_BORDER)),
                StrokeKind::Inside,
            );
            let icon_y = (crect.min.y + 20.0_f32.min((card_h * 0.25).round())).round();
            ui.painter().image(
                tex.id(),
                Rect::from_min_size(
                    Pos2::new((crect.center().x - 9.0).round(), icon_y),
                    Vec2::splat(18.0),
                ),
                uv,
                Color32::WHITE,
            );
            // `GenAiButton.qml`: `image` (`18px`) + `buttonTextTopMargin` (`6px` / `3px` for Record) + half line (`8px`).
            let label_cy = (icon_y + 18.0 + text_top_margin + 8.0).round();
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(crect.center().x.round(), label_cy),
                label,
                12.0,
                CtWeight::Regular,
                GENAI_CARD_LABEL_FG,
                cbg,
            );
            if cresp.clicked() {
                ui_state.show_toast(format!("{label} tool selected"), now);
            }
        }
    } else if state.active_media_tab == MediaMainTab::Media
        && matches!(state.selected_tree_child, MediaTreeChild::Timeline | MediaTreeChild::Subprojects)
    {
        let is_subprojects = state.selected_tree_child == MediaTreeChild::Subprojects;
        let import_rect = compute_empty_media_import_layout(inner).import_rect;
        let imp_resp = ui.interact(
            import_rect,
            egui::Id::NULL.with(("ed_import_cat_box", is_subprojects)),
            Sense::click(),
        );
        let imp_bg = if imp_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            rgb(EditorPalette::IMPORT_BOX_HOVER)
        } else {
            rgb(EditorPalette::IMPORT_BOX_BG)
        };
        ui.painter().rect_filled(import_rect, CornerRadius::same(8), imp_bg);

        let imp_label = "Import";
        let imp_tw = cleartype_text.measure_width(
            ui,
            imp_label,
            13.0,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_PRIMARY),
            imp_bg,
        );
        let row_w = 18.0 + 8.0 + imp_tw;
        let row_cy = (import_rect.center().y - 10.0).round();
        let circle_center = Pos2::new((import_rect.center().x - row_w * 0.5 + 9.0).round(), row_cy);
        ui.painter()
            .circle_filled(circle_center, 9.0, rgb(EditorPalette::BRAND_CYAN));
        ui.painter().image(
            editor_icons.import_plus.id(),
            Rect::from_center_size(circle_center, Vec2::splat(16.0)),
            uv,
            Color32::WHITE,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((circle_center.x + 9.0 + 8.0).round(), row_cy),
            imp_label,
            13.0,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_PRIMARY),
            imp_bg,
        );
        let sub_y = (row_cy + 22.0).round();
        if is_subprojects {
            let prefix = "Import subprojects (compound clips). ";
            let link = "Learn more";
            let muted_fg = rgb(EditorPalette::TEXT_MUTED);
            let cyan_fg = rgb(EditorPalette::BRAND_CYAN);
            let pw = cleartype_text.measure_width(ui, prefix, 10.5, CtWeight::Regular, muted_fg, imp_bg);
            let lw = cleartype_text.measure_width(ui, link, 10.5, CtWeight::Regular, cyan_fg, imp_bg);
            let start_x = (import_rect.center().x - (pw + lw) * 0.5).round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(start_x, sub_y),
                prefix,
                10.5,
                CtWeight::Regular,
                muted_fg,
                imp_bg,
            );
            let link_rect = Rect::from_min_size(
                Pos2::new((start_x + pw).round(), (sub_y - 8.0).round()),
                Vec2::new(lw, 16.0),
            );
            let link_resp = ui.interact(link_rect, egui::Id::NULL.with("ed_subproj_learn"), Sense::click());
            if link_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((start_x + pw).round(), sub_y),
                link,
                10.5,
                CtWeight::Regular,
                cyan_fg,
                imp_bg,
            );
            if link_resp.clicked() {
                ui_state.show_toast("Subprojects let you nest reusable compound clips", now);
            } else if imp_resp.clicked() {
                ui_state.show_toast("Subproject importer ready — select a draft to import", now);
            }
        } else {
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(import_rect.center().x.round(), sub_y),
                "Drag and drop XML, FCPXML, AAF files here",
                10.5,
                CtWeight::Regular,
                rgb(EditorPalette::TEXT_MUTED),
                imp_bg,
            );
            if imp_resp.clicked() {
                ui_state.show_toast("Timeline importer ready — drag XML, FCPXML, or AAF files", now);
            }
        }
    } else if state.active_media_tab == MediaMainTab::Media && state.selected_tree_child == MediaTreeChild::Favorites {
        // Top-right filter dropdown button (`[funnel + bars] v`).
        let flt_rect = Rect::from_min_size(
            Pos2::new((inner.max.x - 32.0).round(), (inner.min.y + 4.0).round()),
            Vec2::new(30.0, 22.0),
        );
        let flt_resp = ui.interact(flt_rect, egui::Id::NULL.with("ed_fav_filter"), Sense::click());
        if flt_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if flt_resp.hovered() || ui_state.favorites_filter_open {
            ui.painter().rect_filled(flt_rect, CornerRadius::same(4), Color32::from_rgb(0x3B, 0x3B, 0x3F));
        }
        ui.painter().image(
            editor_icons.filter_funnel_bars.id(),
            Rect::from_min_size(Pos2::new(flt_rect.min.x + 3.0, flt_rect.center().y - 8.0), Vec2::splat(16.0)),
            uv,
            Color32::WHITE,
        );
        let flt_arrow_tex = if ui_state.favorites_filter_open {
            editor_icons.menu_arrow_up.id()
        } else {
            editor_icons.menu_arrow_down.id()
        };
        ui.painter().image(
            flt_arrow_tex,
            Rect::from_min_size(Pos2::new(flt_rect.max.x - 10.0, flt_rect.center().y - 2.5), Vec2::new(7.0, 5.0)),
            uv,
            Color32::from_rgb(0xB4, 0xB4, 0xBC),
        );
        if flt_resp.clicked() {
            ui_state.favorites_filter_open = !ui_state.favorites_filter_open;
        }
        if ui_state.favorites_filter_open {
            let pop_w = 116.0;
            let pop_h = 72.0;
            let pop_pos = Pos2::new((flt_rect.max.x - pop_w).round(), (flt_rect.max.y + 4.0).round());
            let pop_rect = Rect::from_min_size(pop_pos, Vec2::new(pop_w, pop_h));
            let mut close_flt = ui.input(|i| i.key_pressed(egui::Key::Escape));
            egui::Area::new(egui::Id::NULL.with("ed_fav_filter_popup"))
                .order(egui::Order::Tooltip)
                .fixed_pos(pop_pos)
                .interactable(true)
                .show(ui.ctx(), |ui| {
                    let (rect, _) = ui.allocate_exact_size(Vec2::new(pop_w, pop_h), Sense::hover());
                    let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                    paint_lv_menu_surface(ui.painter(), rect, 6);
                    for (idx, (label, is_comm)) in [("All", false), ("Commercial", true)].into_iter().enumerate() {
                        let row = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, rect.min.y + 8.0 + (idx as f32) * 28.0),
                            Vec2::new(rect.width() - 8.0, 28.0),
                        );
                        let resp = ui.interact(row, egui::Id::NULL.with(("ed_fav_flt_opt", idx)), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                            ui.painter().rect_filled(row, CornerRadius::same(4), h);
                            h
                        } else {
                            menu_bg
                        };
                        if ui_state.favorites_filter_commercial == is_comm {
                            ui.painter().image(
                                editor_icons.menu_check_cyan.id(),
                                Rect::from_min_size(
                                    Pos2::new(rect.min.x + 4.0, (row.center().y - 14.0).round()),
                                    Vec2::splat(28.0),
                                ),
                                uv,
                                Color32::WHITE,
                            );
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new((row.min.x + 30.0).round(), row.center().y.round()),
                            label,
                            11.5,
                            CtWeight::Regular,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            rbg,
                        );
                        if resp.clicked() {
                            ui_state.favorites_filter_commercial = is_comm;
                            close_flt = true;
                        }
                    }
                });
            let click_away = ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !pop_rect.contains(p) && !flt_rect.contains(p))
            });
            if close_flt || click_away {
                ui_state.favorites_filter_open = false;
            }
        }

        // Centered empty state: star tray icon + `"Your favorite items will appear here. Go to Library"`.
        let cy = (inner.center().y + 12.0).round();
        ui.painter().image(
            editor_icons.favorites_empty_box.id(),
            Rect::from_center_size(Pos2::new(inner.center().x.round(), (cy - 22.0).round()), Vec2::new(36.0, 30.0)),
            uv,
            Color32::WHITE,
        );
        let prefix = "Your favorite items will appear here. ";
        let link = "Go to Library";
        let muted_fg = rgb(EditorPalette::TEXT_MUTED);
        let cyan_fg = rgb(EditorPalette::BRAND_CYAN);
        let pw = cleartype_text.measure_width(ui, prefix, 11.0, CtWeight::Regular, muted_fg, panel_bg);
        let lw = cleartype_text.measure_width(ui, link, 11.0, CtWeight::Regular, cyan_fg, panel_bg);
        let start_x = (inner.center().x - (pw + lw) * 0.5).round();
        let text_y = (cy + 14.0).round();
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(start_x, text_y),
            prefix,
            11.0,
            CtWeight::Regular,
            muted_fg,
            panel_bg,
        );
        let link_rect = Rect::from_min_size(
            Pos2::new((start_x + pw).round(), (text_y - 8.0).round()),
            Vec2::new(lw, 16.0),
        );
        let link_resp = ui.interact(link_rect, egui::Id::NULL.with("ed_fav_go_lib"), Sense::click());
        if link_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((start_x + pw).round(), text_y),
            link,
            11.0,
            CtWeight::Regular,
            cyan_fg,
            panel_bg,
        );
        if link_resp.clicked() {
            if !state.is_group_expanded(MediaTreeGroup::Library) {
                state.toggle_group(MediaTreeGroup::Library);
            }
            state.selected_tree_child = MediaTreeChild::Trending;
        }
    } else if state.active_media_tab == MediaMainTab::Media && state.selected_tree_child == MediaTreeChild::Presets {
        let cy = (inner.center().y - 6.0).round();
        ui.painter().image(
            editor_icons.presets_empty_icon.id(),
            Rect::from_center_size(Pos2::new(inner.center().x.round(), (cy - 22.0).round()), Vec2::splat(32.0)),
            uv,
            Color32::WHITE,
        );
        let line1 = "Save your frequently used clips as presets for";
        let line2 = "quick use.";
        let link = "Learn how";
        let muted_fg = rgb(EditorPalette::TEXT_MUTED);
        let cyan_fg = rgb(EditorPalette::BRAND_CYAN);
        let l1_w = cleartype_text.measure_width(ui, line1, 11.0, CtWeight::Regular, muted_fg, panel_bg);
        let link_w = cleartype_text.measure_width(ui, link, 11.0, CtWeight::Regular, cyan_fg, panel_bg);
        let block_w = l1_w.min((inner.width() - 24.0).max(180.0));
        let start_x = (inner.center().x - block_w * 0.5).round();
        let y1 = (cy + 14.0).round();
        let y2 = (y1 + 16.0).round();
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(start_x, y1),
            line1,
            11.0,
            CtWeight::Regular,
            muted_fg,
            panel_bg,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(start_x, y2),
            line2,
            11.0,
            CtWeight::Regular,
            muted_fg,
            panel_bg,
        );
        let link_x = (start_x + block_w - link_w).round();
        let link_rect = Rect::from_min_size(
            Pos2::new(link_x, (y2 - 8.0).round()),
            Vec2::new(link_w, 16.0),
        );
        let link_resp = ui.interact(link_rect, egui::Id::NULL.with("ed_presets_learn"), Sense::click());
        if link_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(link_x, y2),
            link,
            11.0,
            CtWeight::Regular,
            cyan_fg,
            panel_bg,
        );
        if link_resp.clicked() {
            ui_state.show_toast("Right-click a timeline clip and choose Create preset", now);
        }
    } else if state.active_media_tab == MediaMainTab::Media && state.selected_tree_child == MediaTreeChild::BrandAssets {
        // Header row: space name on left + refresh & settings icons on right.
        let hdr_y = (inner.min.y + 12.0).round();
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(inner.min.x, hdr_y),
            "doa ibu778 ruang",
            11.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_PRIMARY),
            panel_bg,
        );
        let set_rect = Rect::from_center_size(Pos2::new((inner.max.x - 10.0).round(), hdr_y), Vec2::splat(22.0));
        let sep_x = (set_rect.min.x - 6.0).round();
        let ref_rect = Rect::from_center_size(Pos2::new((sep_x - 16.0).round(), hdr_y), Vec2::splat(22.0));
        ui.painter().vline(sep_x, (hdr_y - 6.0)..=(hdr_y + 6.0), Stroke::new(1.0, Color32::from_rgb(0x3B, 0x3B, 0x3F)));

        let ref_resp = ui.interact(ref_rect, egui::Id::NULL.with("ed_brand_refresh"), Sense::click());
        if ref_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(ref_rect, CornerRadius::same(4), Color32::from_rgb(0x2E, 0x2E, 0x32));
        }
        ui.painter().image(editor_icons.brand_refresh.id(), Rect::from_center_size(ref_rect.center(), Vec2::splat(16.0)), uv, Color32::WHITE);
        if ref_resp.clicked() {
            ui_state.show_toast("Brand assets synced", now);
        }

        let set_resp = ui.interact(set_rect, egui::Id::NULL.with("ed_brand_settings"), Sense::click());
        if set_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            ui.painter().rect_filled(set_rect, CornerRadius::same(4), Color32::from_rgb(0x2E, 0x2E, 0x32));
        }
        ui.painter().image(editor_icons.brand_settings.id(), Rect::from_center_size(set_rect.center(), Vec2::splat(16.0)), uv, Color32::WHITE);
        if set_resp.clicked() {
            ui_state.show_toast("Brand kit settings ready", now);
        }

        // Centered empty state: brand tag icon + 2-line message.
        let cy = (inner.center().y + 12.0).round();
        ui.painter().image(
            editor_icons.brand_assets_empty_icon.id(),
            Rect::from_center_size(Pos2::new(inner.center().x.round(), (cy - 22.0).round()), Vec2::new(36.0, 32.0)),
            uv,
            Color32::WHITE,
        );
        let line1 = "Your brand assets will appear here. Upload media in Brand";
        let line2 = "kit.";
        let muted_fg = rgb(EditorPalette::TEXT_MUTED);
        let l1_w = cleartype_text.measure_width(ui, line1, 11.0, CtWeight::Regular, muted_fg, panel_bg);
        let block_w = l1_w.min((inner.width() - 24.0).max(180.0));
        let start_x = (inner.center().x - block_w * 0.5).round();
        let y1 = (cy + 14.0).round();
        let y2 = (y1 + 16.0).round();
        cleartype_text.paint_left_center_w(ui, Pos2::new(start_x, y1), line1, 11.0, CtWeight::Regular, muted_fg, panel_bg);
        cleartype_text.paint_left_center_w(ui, Pos2::new(start_x, y2), line2, 11.0, CtWeight::Regular, muted_fg, panel_bg);
    } else if state.active_media_tab == MediaMainTab::Media && state.selected_tree_child == MediaTreeChild::DreaminaAssets {
        let box_h = (inner.height() * 0.58).clamp(118.0, 156.0).round();
        let dreamina_rect = Rect::from_min_size(inner.min, Vec2::new(inner.width(), box_h.min(inner.height())));
        let resp = ui.interact(dreamina_rect, egui::Id::NULL.with("ed_dreamina_sync_box"), Sense::click());
        let box_bg = if resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::from_rgb(0x40, 0x40, 0x42)
        } else {
            Color32::from_rgb(0x38, 0x38, 0x38)
        };
        ui.painter().rect_filled(dreamina_rect, CornerRadius::same(8), box_bg);
        paint_dashed_rounded_rect(
            ui.painter(),
            dreamina_rect.shrink(0.5),
            7.5,
            1.0,
            Color32::from_rgb(0x4E, 0x4E, 0x52),
            1.0,
            3.0,
        );

        let label = "Sync from Dreamina";
        let tw = cleartype_text.measure_width(
            ui,
            label,
            12.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_PRIMARY),
            box_bg,
        );
        let row_w = 18.0 + 7.0 + tw;
        let row_cy = (dreamina_rect.center().y - 10.0).round();
        let circle_center = Pos2::new((dreamina_rect.center().x - row_w * 0.5 + 9.0).round(), row_cy);
        ui.painter().circle_filled(circle_center, 9.0, rgb(EditorPalette::BRAND_CYAN));
        ui.painter().image(
            editor_icons.import_plus.id(),
            Rect::from_center_size(circle_center, Vec2::splat(15.0)),
            uv,
            Color32::WHITE,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new((circle_center.x + 9.0 + 7.0).round(), row_cy),
            label,
            12.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_PRIMARY),
            box_bg,
        );
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(dreamina_rect.center().x.round(), (row_cy + 21.0).round()),
            "You can sync assets from your same account.",
            10.5,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            box_bg,
        );
        if resp.clicked() {
            ui_state.show_toast("Syncing assets from Dreamina...", now);
        }
    } else {
        // Clean empty state when switching to Audio / Text / Stickers / Effects / Subprojects.
        let heading = format!(
            "{} · {}",
            state.active_media_tab.label(),
            state.selected_tree_child.label()
        );
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(inner.center().x.round(), (inner.center().y - 8.0).round()),
            &heading,
            12.5,
            CtWeight::SemiBold,
            rgb(EditorPalette::TEXT_SECONDARY),
            panel_bg,
        );
        cleartype_text.paint_center_w(
            ui,
            Pos2::new(inner.center().x.round(), (inner.center().y + 12.0).round()),
            "No items in this category yet",
            11.0,
            CtWeight::Regular,
            rgb(EditorPalette::TEXT_MUTED),
            panel_bg,
        );
    }
}

/// Panel 2: Top-Center `Details` Inspector (`PanelSettingCommonView.qml` + `ProjectConfigView.qml`).
fn show_details_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let (header_rect, body_rect) =
        paint_panel_shell(ui.painter(), rect, EditorLayoutMetrics::PANEL_HEADER_HEIGHT);

    // Header tab: cyan `"Details"` (`VESettingPanelMainTabControl.qml`: `SubtitleSemibold12`, `Brand_Primary_Default`).
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((header_rect.min.x + 12.0).round(), header_rect.center().y.round()),
        "Details",
        12.0,
        CtWeight::SemiBold,
        rgb(EditorPalette::BRAND_CYAN),
        rgb(EditorPalette::PANEL_HEADER_BG),
    );

    show_details_body(ui, body_rect, state, ui_state, editor_icons, cleartype_text);
}

/// Shared scrollable project metadata body + `Modify` footer (`ProjectConfigView.qml`),
/// used by both the empty-timeline `Details` panel and the `Project | Details` inspector tab.
fn show_details_body(
    ui: &mut egui::Ui,
    body_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let r = EditorLayoutMetrics::PANEL_RADIUS;

    // Bottom footer (`ProjectConfigView.qml`: `controlItem.height: 36`, `Fill_Background_Level4`, bottom `r=8`).
    let footer_h = EditorLayoutMetrics::DETAILS_FOOTER_HEIGHT;
    let footer_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x, (body_rect.max.y - footer_h).max(body_rect.min.y)),
        body_rect.max,
    );
    let list_rect = Rect::from_min_max(body_rect.min, Pos2::new(body_rect.max.x, footer_rect.min.y));

    ui.painter().rect_filled(
        footer_rect,
        CornerRadius { nw: 0, ne: 0, sw: r, se: r },
        rgb(EditorPalette::PANEL_HEADER_BG),
    );

    // `Modify` button (`ProjectConfigView.qml:295-300`: `width: 72`, `height: 20`, `rightMargin: 12`, `#4F4F4F`).
    let mod_rect = Rect::from_min_size(
        Pos2::new((footer_rect.max.x - 12.0 - 72.0).round(), (footer_rect.center().y - 10.0).round()),
        Vec2::new(72.0, 20.0),
    );
    let mod_resp = ui.interact(mod_rect, egui::Id::NULL.with("ed_details_modify"), Sense::click());
    let mod_bg = if mod_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        rgb(EditorPalette::MODIFY_BTN_HOVER)
    } else {
        rgb(EditorPalette::MODIFY_BTN_BG)
    };
    ui.painter().rect_filled(mod_rect, CornerRadius::same(4), mod_bg);
    cleartype_text.paint_center_w(
        ui,
        mod_rect.center().round(),
        "Modify",
        11.5,
        CtWeight::SemiBold,
        rgb(EditorPalette::TEXT_PRIMARY),
        mod_bg,
    );
    if mod_resp.clicked() {
        ui_state.modify_dialog_open = true;
    }

    // Scrollable project metadata key-value rows (`ProjectConfigView.qml`: firstColumnWidth 132, hmargin 12, vmargin 16, vSpacing 16).
    let full_path = state.details.full_path();
    let label_col_w = 132.0_f32.min((list_rect.width() * 0.38).max(96.0)).round();
    let val_x = (list_rect.min.x + 12.0 + label_col_w + 8.0).round();
    let val_max_w = (list_rect.max.x - 12.0 - val_x).max(60.0);
    let path_lines = wrap_text_lines(
        ui,
        cleartype_text,
        &full_path,
        11.5,
        val_max_w,
        rgb(EditorPalette::TEXT_SECONDARY),
        rgb(EditorPalette::PANEL_BG),
    );
    let total_rows_h = 15.0
        + 16.0 + 16.0 // Name
        + (path_lines.len().max(1) as f32 * 14.0) + 16.0 // Path
        + 16.0 + 16.0 // Imported media
        + 16.0 + 16.0 // Arrange layers
        + 16.0 + 16.0 // Proxy
        + 1.0 + 16.0  // Separator
        + 16.0 + 16.0 // Aspect ratio
        + 16.0 + 16.0 // Resolution
        + 16.0 + 8.0; // Frame rate

    let max_scroll = (total_rows_h - list_rect.height()).max(0.0);
    if ui.input(|i| i.pointer.hover_pos().is_some_and(|p| list_rect.contains(p))) {
        let dy = ui.input(|i| i.smooth_scroll_delta.y);
        if dy.abs() > 0.1 {
            ui_state.details_scroll_y = (ui_state.details_scroll_y - dy).clamp(0.0, max_scroll);
        }
    } else {
        ui_state.details_scroll_y = ui_state.details_scroll_y.clamp(0.0, max_scroll);
    }

    let bg = rgb(EditorPalette::PANEL_BG);
    let key_fg = rgb(EditorPalette::TEXT_MUTED);
    let val_fg = rgb(EditorPalette::TEXT_SECONDARY);
    let left_x = (list_rect.min.x + 12.0).round();

    ui.scope_builder(egui::UiBuilder::new().max_rect(list_rect), |ui| {
        ui.set_clip_rect(list_rect);
        let mut y = (list_rect.min.y + 15.0 - ui_state.details_scroll_y).round();

        // Helper for single-line detail row with optional `?` tooltip icon.
        let paint_row = |ui: &mut egui::Ui,
                         ct: &mut ClearTypeTextCache,
                         key: &str,
                         val: &str,
                         help_tip: Option<&str>,
                         y: &mut f32| {
            let cy = (*y + 8.0).round();
            ct.paint_left_center_w(
                ui,
                Pos2::new(left_x, cy),
                key,
                11.5,
                CtWeight::Regular,
                key_fg,
                bg,
            );
            if let Some(tip) = help_tip {
                let kw = ct.measure_width(ui, key, 11.5, CtWeight::Regular, key_fg, bg);
                let icon_rect = Rect::from_min_size(
                    Pos2::new((left_x + kw + 5.0).round(), (cy - 5.0).round()),
                    Vec2::splat(10.0),
                );
                ui.painter()
                    .image(editor_icons.help_tip.id(), icon_rect, uv, Color32::WHITE);
                let hit = icon_rect.intersect(list_rect);
                if hit.is_positive() {
                    let resp = ui.interact(hit, egui::Id::NULL.with(("ed_det_tip", key)), Sense::hover());
                    if resp.hovered() {
                        paint_instant_lv_tooltip(
                            ui,
                            Pos2::new(icon_rect.center().x, icon_rect.max.y - 2.0),
                            ui.ctx().content_rect(),
                            tip,
                            ct,
                        );
                    }
                }
            }
            ct.paint_left_center_w(
                ui,
                Pos2::new(val_x, cy),
                val,
                11.5,
                CtWeight::Regular,
                val_fg,
                bg,
            );
            *y += 32.0;
        };

        paint_row(ui, cleartype_text, "Name:", &state.details.name, None, &mut y);

        // Multi-line wrapped `Path:` row.
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, (y + 8.0).round()),
            "Path:",
            11.5,
            CtWeight::Regular,
            key_fg,
            bg,
        );
        for (li, line) in path_lines.iter().enumerate() {
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(val_x, (y + 8.0 + (li as f32) * 14.0).round()),
                line,
                11.5,
                CtWeight::Regular,
                val_fg,
                bg,
            );
        }
        y += (path_lines.len().max(1) as f32) * 14.0 + 16.0;

        paint_row(ui, cleartype_text, "Imported media:", &state.details.imported_media, None, &mut y);
        paint_row(
            ui,
            cleartype_text,
            "Arrange layers",
            state.details.arrange_layers_label(),
            Some("Layers can be reordered in every new project by default."),
            &mut y,
        );
        paint_row(
            ui,
            cleartype_text,
            "Proxy:",
            state.details.proxy_label(),
            Some("Turn on proxy mode to improve editing fluidity without\naffecting the final exported video quality"),
            &mut y,
        );

        // `LVColor.Line_Level2` 1px separator (`ProjectConfigView.qml` line 105, `#373737` at `relY = 202`).
        ui.painter().rect_filled(
            Rect::from_min_size(
                Pos2::new(left_x, (y + 1.0).round()),
                Vec2::new((list_rect.width() - 24.0).max(10.0), 1.0),
            ),
            CornerRadius::ZERO,
            Color32::from_rgb(0x37, 0x37, 0x37),
        );
        y += 17.0;

        paint_row(ui, cleartype_text, "Aspect ratio:", &state.details.aspect_ratio, None, &mut y);
        paint_row(ui, cleartype_text, "Resolution:", &state.details.resolution, None, &mut y);
        paint_row(ui, cleartype_text, "Frame rate:", &state.details.frame_rate, None, &mut y);
    });
}

/// Panel 3: Bottom-Left+Center Timeline (`MainTimeLine.qml` + `MainTimeLineToolBar.qml`).
fn show_timeline_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let r = EditorLayoutMetrics::PANEL_RADIUS;
    let panel_bg = rgb(EditorPalette::PANEL_BG);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);

    ui.painter().rect_filled(rect, CornerRadius::same(r), panel_bg);

    // --- 3A. Top 32px Timeline Toolbar (`MainTimeLineToolBar.qml`) ---
    let tb_h = EditorLayoutMetrics::TIMELINE_TOOLBAR_HEIGHT;
    let tb_rect = Rect::from_min_size(rect.min, Vec2::new(rect.width(), tb_h));
    ui.painter().rect_filled(
        tb_rect,
        CornerRadius { nw: r, ne: r, sw: 0, se: 0 },
        panel_bg,
    );
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(tb_rect.min.x, (tb_rect.max.y - 1.0).round()),
            Vec2::new(tb_rect.width(), 1.0),
        ),
        CornerRadius::ZERO,
        Color32::from_rgb(0x1E, 0x1E, 0x1F),
    );

    // Pre-compute exact right-toolbar and CapCut 10.0 selection-aware left-toolbar geometry
    // (`MainTimeLineToolBar.qml`: `toolHeaderButtons` `leftMargin: 4, spacing: 8`,
    // `leftTabBar` `leftMargin: 8` + `spacing: 12`, `leftSwitchBtn` `32×32`,
    // and `toolRightButtons` `spacing: 12, rightMargin: 4`).
    let right_tb = compute_timeline_right_toolbar_layout(tb_rect);
    let left_items = build_timeline_left_items(state.selected_timeline_clip_kind());
    let pre_left_tb = compute_timeline_left_toolbar_layout(
        tb_rect,
        right_tb.voiceover.min.x,
        &left_items,
        ui_state.timeline_left_scroll_x,
    );
    if pre_left_tb.switch_btn.is_some() {
        let pointer_in_left = ui.input(|i| {
            i.pointer
                .hover_pos()
                .is_some_and(|p| pre_left_tb.viewport.contains(p))
        });
        if pointer_in_left {
            let wheel_delta = ui.input(|i| {
                if i.smooth_scroll_delta.x.abs() > 0.5 {
                    -i.smooth_scroll_delta.x
                } else if i.smooth_scroll_delta.y.abs() > 0.5 {
                    -i.smooth_scroll_delta.y
                } else {
                    0.0
                }
            });
            if wheel_delta.abs() > 0.5 {
                ui_state.timeline_left_scroll_x =
                    (ui_state.timeline_left_scroll_x + wheel_delta).clamp(0.0, pre_left_tb.max_wheel_scroll);
                ui_state.left_tb_popup_item = None;
                ui_state.left_tb_popup_anchor = None;
            }
        }
        ui_state.timeline_left_scroll_x = ui_state
            .timeline_left_scroll_x
            .clamp(0.0, pre_left_tb.max_wheel_scroll);
    } else {
        ui_state.timeline_left_scroll_x = 0.0;
    }
    let left_tb = compute_timeline_left_toolbar_layout(
        tb_rect,
        right_tb.voiceover.min.x,
        &left_items,
        ui_state.timeline_left_scroll_x,
    );
    if let Some(open_item) = ui_state.left_tb_popup_item {
        if !left_items.contains(&open_item) {
            ui_state.left_tb_popup_item = None;
            ui_state.left_tb_popup_anchor = None;
        }
    }

    // Timeline select-mode shortcuts (`A`, `B`, `[`, `]`) are now dispatched dynamically from
    // `ui_state.shortcuts_state` in `dispatch_editor_shortcuts`.

    let mut tl_hovered_tip: Option<(Pos2, &'static str)> = None;

    // --- Left Header Buttons (`MainTimeLineToolBar.qml` `toolHeaderButtons`: `leftMargin: 4, spacing: 8`) ---
    // 1. Add timeline (`+`, `addTimeline.svg`, native 24×24).
    let add_resp = ui.interact(left_tb.add_btn, egui::Id::NULL.with("tl_add"), Sense::click());
    if add_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(
            left_tb.add_btn,
            CornerRadius::same(4),
            Color32::from_rgb(0x3B, 0x3B, 0x3B),
        );
    }
    ui.painter().image(editor_icons.tl_add.id(), left_tb.add_btn, uv, Color32::WHITE);
    if add_resp.hovered() {
        tl_hovered_tip = Some((Pos2::new(left_tb.add_btn.center().x, left_tb.add_btn.max.y - 8.0), "New timeline"));
    }
    if add_resp.clicked() {
        ui_state.show_toast("Main timeline active", now);
    }

    // 2. Vertical separator (`1×16`, vertically centered, `#3B3B3B`).
    ui.painter().rect_filled(
        left_tb.sep_1,
        CornerRadius::ZERO,
        Color32::from_rgb(0x3B, 0x3B, 0x3B),
    );

    // 3. `IconComboBox` (`statusSwitchBtn`, `44×24`, active tool `24×24` + `new_color_table_downPull/upPull.svg` `14×8`).
    let sel_rect = left_tb.select_combo;
    let sel_resp = ui.interact(sel_rect, egui::Id::NULL.with("tl_select_mode"), Sense::click());
    if sel_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let active_tool_tex = select_tool_icon(editor_icons, state.timeline.select_tool);
    let combo_icon_rect = Rect::from_min_size(sel_rect.min, Vec2::splat(24.0));
    ui.painter().image(active_tool_tex.id(), combo_icon_rect, uv, Color32::WHITE);
    let (combo_arrow_tex, arrow_y_off) = if ui_state.select_tool_menu_open {
        (&editor_icons.tl_combo_arrow_up, 9.0)
    } else {
        (&editor_icons.tl_combo_arrow_down, 10.0)
    };
    let combo_arrow_rect = Rect::from_min_size(
        Pos2::new((sel_rect.max.x - 2.0 - 14.0).round(), (sel_rect.min.y + arrow_y_off).round()),
        Vec2::new(14.0, 8.0),
    );
    ui.painter().image(combo_arrow_tex.id(), combo_arrow_rect, uv, Color32::WHITE);
    if sel_resp.hovered() && !ui_state.select_tool_menu_open {
        tl_hovered_tip = Some((
            Pos2::new(sel_rect.center().x, sel_rect.max.y - 8.0),
            "Select or split",
        ));
    }
    if sel_resp.clicked() {
        ui_state.select_tool_menu_open = !ui_state.select_tool_menu_open;
        if ui_state.select_tool_menu_open {
            ui_state.select_tool_highlight_idx = TimelineSelectTool::ALL
                .iter()
                .position(|&t| t == state.timeline.select_tool)
                .unwrap_or(0);
        }
        ui_state.linkage_menu_open = false;
        ui_state.preview_axis_menu_open = false;
    }

    // 4. Second vertical separator (`seqLine`, `1×16`, vertically centered, `#3B3B3B`).
    ui.painter().rect_filled(
        left_tb.sep_2,
        CornerRadius::ZERO,
        Color32::from_rgb(0x3B, 0x3B, 0x3B),
    );

    // --- Scrollable `leftTabBar` (`MainTimeLineToolBar.qml` L298-377 + CapCut 10.0 dynamic lists) ---
    let sel_clip_unlocked = state
        .selected_timeline_clip()
        .filter(|c| !state.is_track_locked(c.track_index));
    let has_sel_clip = sel_clip_unlocked.is_some();
    let sel_qt = sel_clip_unlocked.map(|c| c.quick_tools).unwrap_or_default();
    let can_undo = !state.timeline_undo_stack.is_empty();
    let can_redo = !state.timeline_redo_stack.is_empty();
    let has_any_clips = !state.timeline_clips.is_empty();
    let marker_at_playhead = has_any_clips && state.has_timeline_marker_at_playhead();
    // Exact CapCut 10.0 `VEAnimBaseButton.qml:150-156`: `disabledBgColor: Clear`, `disabledMaskColor: #262626 @ 0.7`
    // -> draw disabled glyph directly at 30% alpha (`77/255`) with ZERO grey background box!
    let disabled_tint = Color32::from_rgba_unmultiplied(255, 255, 255, 77);
    let left_clip_painter = ui.painter().with_clip_rect(left_tb.viewport);
    let mut left_clicked: Option<(TimelineLeftItem, Rect)> = None;
    let mut hovered_rich_btn: Option<(TimelineLeftItem, Rect)> = None;

    for (idx, &item) in left_items.iter().enumerate() {
        let brect = left_tb.item_rects[idx];
        let hit = brect.intersect(left_tb.viewport);
        if !hit.is_positive() {
            continue;
        }
        if matches!(item, TimelineLeftItem::Separator) {
            left_clip_painter.rect_filled(brect, CornerRadius::ZERO, Color32::from_rgb(0x3B, 0x3B, 0x3B));
            continue;
        }
        let (tex, is_on, enabled, plain_tip): (&egui::TextureHandle, bool, bool, &'static str) =
            match item {
                TimelineLeftItem::Undo => (&editor_icons.tl_undo, false, can_undo, "Undo(Ctrl+Z)"),
                TimelineLeftItem::Redo => (&editor_icons.tl_redo, false, can_redo, "Redo(Ctrl+Shift+Z)"),
                TimelineLeftItem::Split => (&editor_icons.tl_split, false, has_sel_clip, "Split(C)"),
                TimelineLeftItem::DeleteLeft => {
                    (&editor_icons.tl_delete_left, false, has_sel_clip, "Delete left(Q)")
                }
                TimelineLeftItem::DeleteRight => {
                    (&editor_icons.tl_delete_right, false, has_sel_clip, "Delete right(W)")
                }
                TimelineLeftItem::Delete => (&editor_icons.tl_delete, false, has_sel_clip, "Delete(D)"),
                TimelineLeftItem::Marker => {
                    if marker_at_playhead {
                        (&editor_icons.tl_marker_delete, false, has_any_clips, "Delete marker(M)")
                    } else {
                        (&editor_icons.tl_marker, false, has_any_clips, "Add marker(M)")
                    }
                }
                TimelineLeftItem::Crop => (&editor_icons.tl_crop, false, has_sel_clip, "Crop"),
                TimelineLeftItem::MoreActions => {
                    (&editor_icons.tl_more_actions, false, has_sel_clip, "More actions")
                }
                TimelineLeftItem::Mirror => {
                    (&editor_icons.tl_mirror, false, has_sel_clip, "Mirror")
                }
                TimelineLeftItem::Rotate => {
                    (&editor_icons.tl_rotate, false, has_sel_clip, "Rotate")
                }
                TimelineLeftItem::AiExtend => {
                    (&editor_icons.tl_video_expand, false, true, "AI extend")
                }
                TimelineLeftItem::AiEdit => {
                    (&editor_icons.tl_ai_smart_edit, false, true, "AI edit")
                }
                TimelineLeftItem::SplitScenes => {
                    (&editor_icons.tl_split_scenes, false, has_sel_clip, "Split scenes")
                }
                TimelineLeftItem::RemoveBackground => (
                    if sel_qt.auto_removal {
                        &editor_icons.tl_auto_removal_on
                    } else {
                        &editor_icons.tl_auto_removal
                    },
                    sel_qt.auto_removal,
                    has_sel_clip,
                    "Remove background",
                ),
                TimelineLeftItem::AutoAdjust => (
                    if sel_qt.auto_adjust {
                        &editor_icons.tl_auto_adjust_on
                    } else {
                        &editor_icons.tl_auto_adjust
                    },
                    sel_qt.auto_adjust,
                    has_sel_clip,
                    "Auto adjust",
                ),
                TimelineLeftItem::EnhanceVisuals => {
                    let on = sel_qt.enhance_visuals_active();
                    (
                        if on {
                            &editor_icons.tl_enhance_visuals_on
                        } else {
                            &editor_icons.tl_enhance_visuals
                        },
                        on,
                        has_sel_clip,
                        "Enhance visuals",
                    )
                }
                TimelineLeftItem::ExtractAudio => {
                    let on = sel_qt.extract_audio_group_active();
                    (
                        if on {
                            &editor_icons.tl_extract_audio_on
                        } else {
                            &editor_icons.tl_extract_audio
                        },
                        on,
                        has_sel_clip,
                        "Extract audio",
                    )
                }
                TimelineLeftItem::EnhanceAudio => {
                    let on = sel_qt.enhance_audio_active();
                    (
                        if on {
                            &editor_icons.tl_enhance_audio_on
                        } else {
                            &editor_icons.tl_enhance_audio
                        },
                        on,
                        has_sel_clip,
                        "Enhance audio",
                    )
                }
                TimelineLeftItem::EnhanceQuality => (
                    if sel_qt.enhance_quality {
                        &editor_icons.tl_enhance_quality_on
                    } else {
                        &editor_icons.tl_enhance_quality
                    },
                    sel_qt.enhance_quality,
                    has_sel_clip,
                    "Enhance quality",
                ),
                TimelineLeftItem::AutoMarkBeats => {
                    let on = sel_qt.ai_beat_mode.is_some();
                    (
                        if on {
                            &editor_icons.tl_ai_beat_on
                        } else {
                            &editor_icons.tl_ai_beat
                        },
                        on,
                        has_sel_clip,
                        "Auto mark beats",
                    )
                }
                TimelineLeftItem::NormalizeLoudness => (
                    if sel_qt.normalize_loudness {
                        &editor_icons.tl_normalize_loudness_on
                    } else {
                        &editor_icons.tl_normalize_loudness
                    },
                    sel_qt.normalize_loudness,
                    has_sel_clip,
                    "Normalize loudness",
                ),
                TimelineLeftItem::EnhanceVoice => (
                    if sel_qt.enhance_voice {
                        &editor_icons.tl_enhance_voice_on
                    } else {
                        &editor_icons.tl_enhance_voice
                    },
                    sel_qt.enhance_voice,
                    has_sel_clip,
                    "Enhance voice",
                ),
                TimelineLeftItem::ReduceNoise => (
                    if sel_qt.reduce_noise {
                        &editor_icons.tl_reduce_noise_on
                    } else {
                        &editor_icons.tl_reduce_noise
                    },
                    sel_qt.reduce_noise,
                    has_sel_clip,
                    "Reduce noise",
                ),
                TimelineLeftItem::VocalIsolation => (
                    if sel_qt.vocal_isolation {
                        &editor_icons.tl_vocal_isolation_on
                    } else {
                        &editor_icons.tl_vocal_isolation
                    },
                    sel_qt.vocal_isolation,
                    has_sel_clip,
                    "Vocal isolation",
                ),
                TimelineLeftItem::Separator => unreachable!(),
            };

        if enabled {
            let resp = ui.interact(hit, egui::Id::NULL.with(item.widget_id()), Sense::click());
            let popup_active = ui_state.left_tb_popup_item == Some(item);
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            if (resp.hovered() || popup_active) && !is_on {
                left_clip_painter.rect_filled(
                    brect,
                    CornerRadius::same(4),
                    Color32::from_rgb(0x3B, 0x3B, 0x3B),
                );
            }
            left_clip_painter.image(tex.id(), brect, uv, Color32::WHITE);
            if resp.hovered() {
                if item.has_rich_popup() {
                    hovered_rich_btn = Some((item, hit));
                } else {
                    tl_hovered_tip = Some((Pos2::new(brect.center().x, brect.max.y - 8.0), plain_tip));
                }
            }
            if resp.clicked() {
                left_clicked = Some((item, hit));
            }
        } else {
            left_clip_painter.image(tex.id(), brect, uv, disabled_tint);
            let resp = ui.interact(hit, egui::Id::NULL.with(item.widget_id()), Sense::hover());
            if resp.hovered() {
                tl_hovered_tip = Some((Pos2::new(brect.center().x, brect.max.y - 8.0), plain_tip));
            }
        }
    }

    // Hover delay state machine matching `MainTimelineToolbarPopup.qml` (`200ms` open delay,
    // `0ms` instant switch within `500ms` of last popup).
    if let Some((rich_item, rich_anchor)) = hovered_rich_btn {
        if ui_state.left_tb_popup_item == Some(rich_item) {
            ui_state.left_tb_popup_anchor = Some(rich_anchor);
            ui_state.left_tb_popup_leave_since = None;
        } else if ui_state.left_tb_popup_item.is_some()
            || (ui_state.left_tb_popup_last_open_at > 0.0
                && (now - ui_state.left_tb_popup_last_open_at) <= 0.50)
        {
            ui_state.left_tb_popup_item = Some(rich_item);
            ui_state.left_tb_popup_anchor = Some(rich_anchor);
            ui_state.left_tb_popup_leave_since = None;
            ui_state.left_tb_popup_hover_item = Some(rich_item);
            ui_state.left_tb_popup_hover_since = now;
        } else {
            if ui_state.left_tb_popup_hover_item != Some(rich_item) {
                ui_state.left_tb_popup_hover_item = Some(rich_item);
                ui_state.left_tb_popup_hover_since = now;
            }
            let elapsed = now - ui_state.left_tb_popup_hover_since;
            if elapsed >= 0.20 {
                ui_state.left_tb_popup_item = Some(rich_item);
                ui_state.left_tb_popup_anchor = Some(rich_anchor);
                ui_state.left_tb_popup_leave_since = None;
            } else {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f64((0.20 - elapsed).max(0.01)));
            }
        }
    } else {
        ui_state.left_tb_popup_hover_item = None;
    }

    if let Some((item, anchor)) = left_clicked {
        let mut cache_dirty = false;
        match item {
            TimelineLeftItem::Undo => {
                if state.undo_timeline() {
                    cache_dirty = true;
                } else {
                    ui_state.show_toast("Nothing to undo", now);
                }
            }
            TimelineLeftItem::Redo => {
                cache_dirty = state.redo_timeline();
            }
            TimelineLeftItem::Split => {
                cache_dirty = state.split_timeline_at_playhead();
            }
            TimelineLeftItem::DeleteLeft => {
                cache_dirty = state.delete_left_of_playhead();
            }
            TimelineLeftItem::DeleteRight => {
                cache_dirty = state.delete_right_of_playhead();
            }
            TimelineLeftItem::Delete => {
                if state.delete_selected_timeline_clip() {
                    cache_dirty = true;
                } else {
                    ui_state.show_toast("Select a clip to delete", now);
                }
            }
            TimelineLeftItem::Marker => {
                let added = state.toggle_timeline_marker_at_playhead();
                ui_state.show_toast(
                    if added { "Marker added" } else { "Marker deleted" },
                    now,
                );
            }
            TimelineLeftItem::Crop => {
                state.video_inspector_tab = VideoInspectorTab::Video;
                state.video_sub_tab = capcut_core::editor::VideoBasicSubTab::Basic;
                ui_state.show_toast("Crop mode", now);
            }
            TimelineLeftItem::MoreActions
            | TimelineLeftItem::EnhanceVisuals
            | TimelineLeftItem::EnhanceAudio => {
                ui_state.left_tb_popup_item = Some(item);
                ui_state.left_tb_popup_anchor = Some(anchor);
                ui_state.left_tb_popup_leave_since = None;
            }
            TimelineLeftItem::Mirror => {
                let _ = state.mirror_selected_timeline_clip();
            }
            TimelineLeftItem::Rotate => {
                let _ = state.rotate_selected_timeline_clip_90();
            }
            TimelineLeftItem::AiExtend => {
                let has_video = state.timeline_clips.iter().any(|c| {
                    state.effective_clip_kind(c) == Some(MediaAssetKind::Video)
                });
                if has_video {
                    ui_state.show_toast("AI extend ready", now);
                } else {
                    ui_state.show_toast("Add a video to the timeline first", now);
                }
            }
            TimelineLeftItem::AiEdit => {
                let has_visual = state.timeline_clips.iter().any(|c| {
                    matches!(
                        state.effective_clip_kind(c),
                        Some(MediaAssetKind::Video | MediaAssetKind::Photo)
                    )
                });
                if has_visual {
                    ui_state.show_toast("AI edit ready", now);
                } else {
                    ui_state.show_toast("Add an image or video to the timeline first", now);
                }
            }
            TimelineLeftItem::SplitScenes => {
                let parts = state.split_scenes_selected_clip();
                if parts > 1 {
                    cache_dirty = true;
                    ui_state.show_toast(&format!("Split into {parts} scenes"), now);
                } else {
                    ui_state.show_toast("Clip is too short to split scenes", now);
                }
            }
            TimelineLeftItem::RemoveBackground => {
                let _ = state.mutate_selected_clip_quick_tools(true, |q| {
                    q.auto_removal = !q.auto_removal;
                });
                ui_state.left_tb_popup_item = Some(item);
                ui_state.left_tb_popup_anchor = Some(anchor);
                ui_state.left_tb_popup_leave_since = None;
            }
            TimelineLeftItem::AutoAdjust => {
                let _ = state.mutate_selected_clip_quick_tools(true, |q| {
                    q.auto_adjust = !q.auto_adjust;
                });
                ui_state.left_tb_popup_item = Some(item);
                ui_state.left_tb_popup_anchor = Some(anchor);
                ui_state.left_tb_popup_leave_since = None;
            }
            TimelineLeftItem::ExtractAudio => {
                if let Some(extracted) = state.extract_or_restore_audio_selected_clip() {
                    cache_dirty = true;
                    ui_state.show_toast(
                        if extracted { "Audio extracted" } else { "Audio restored" },
                        now,
                    );
                }
            }
            TimelineLeftItem::EnhanceQuality => {
                let _ = state.mutate_selected_clip_quick_tools(true, |q| {
                    q.enhance_quality = !q.enhance_quality;
                });
            }
            TimelineLeftItem::AutoMarkBeats => {
                let _ = state.mutate_selected_clip_quick_tools(true, |q| {
                    q.ai_beat_mode = if q.ai_beat_mode.is_some() { None } else { Some(0) };
                });
                ui_state.left_tb_popup_item = Some(item);
                ui_state.left_tb_popup_anchor = Some(anchor);
                ui_state.left_tb_popup_leave_since = None;
            }
            TimelineLeftItem::NormalizeLoudness => {
                let _ = state.mutate_selected_clip_quick_tools(true, |q| {
                    q.normalize_loudness = !q.normalize_loudness;
                });
            }
            TimelineLeftItem::EnhanceVoice => {
                let _ = state.mutate_selected_clip_quick_tools(true, |q| {
                    q.enhance_voice = !q.enhance_voice;
                });
            }
            TimelineLeftItem::ReduceNoise => {
                let _ = state.mutate_selected_clip_quick_tools(true, |q| {
                    q.reduce_noise = !q.reduce_noise;
                });
            }
            TimelineLeftItem::VocalIsolation => {
                let _ = state.mutate_selected_clip_quick_tools(true, |q| {
                    q.vocal_isolation = !q.vocal_isolation;
                });
            }
            TimelineLeftItem::Separator => {}
        }
        if cache_dirty {
            ui_state.reset_player_cache();
        }
    }

    // --- Scroll toggle pill (`leftSwitchBtn`, `MainTimeLineToolBar.qml` L745-785: `32×32`, `24×24` `<` / `>`) ---
    if let Some(sw_rect) = left_tb.switch_btn {
        let sw_resp = ui.interact(sw_rect, egui::Id::NULL.with("tl_left_switch"), Sense::click());
        let sw_tint = if sw_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::WHITE
        } else {
            Color32::from_rgb(0xEB, 0xEB, 0xEB)
        };
        let is_scrolled = ui_state.timeline_left_scroll_x > 0.5;
        let sw_tex = if is_scrolled {
            &editor_icons.tl_scroll_right
        } else {
            &editor_icons.tl_scroll_left
        };
        let sw_icon_rect = Rect::from_center_size(sw_rect.center().round(), Vec2::splat(24.0));
        ui.painter().image(sw_tex.id(), sw_icon_rect, uv, sw_tint);
        if sw_resp.clicked() {
            ui_state.timeline_left_scroll_x = if is_scrolled { 0.0 } else { left_tb.max_scroll };
            ui_state.left_tb_popup_item = None;
            ui_state.left_tb_popup_anchor = None;
        }
    } else if ui_state.timeline_left_scroll_x > 0.0 {
        ui_state.timeline_left_scroll_x = 0.0;
    }

    // --- Right Toolbar (`MainTimeLineToolBar.qml` `toolRightButtons`, `spacing: 12`, `rightMargin: 4`) ---
    // Native 24×24 icon button helper matching `MainTimeLineToolBarBtn.qml` (`radius: 4`, hover `#3B3B3B`,
    // `opacity: 0.4` when disabled).
    let mut draw_right_btn = |ui: &mut egui::Ui,
                              id: &str,
                              brect: Rect,
                              tex: &egui::TextureHandle,
                              checked: bool,
                              enabled: bool,
                              tip: &'static str| -> egui::Response {
        let resp = ui.interact(
            brect,
            egui::Id::NULL.with(id),
            if enabled { Sense::click() } else { Sense::hover() },
        );
        if enabled && resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            if !checked {
                ui.painter().rect_filled(
                    brect,
                    CornerRadius::same(4),
                    Color32::from_rgb(0x3B, 0x3B, 0x3B),
                );
            }
        }
        let tint = if enabled {
            Color32::WHITE
        } else {
            Color32::from_rgba_unmultiplied(255, 255, 255, 102)
        };
        ui.painter().image(tex.id(), brect, uv, tint);
        if enabled && resp.hovered() && checked {
            ui.painter().rect_filled(
                brect,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            );
        }
        if enabled && resp.hovered() && !tip.is_empty() {
            tl_hovered_tip = Some((Pos2::new(brect.center().x, brect.max.y - 8.0), tip));
        }
        resp
    };

    // 1. Voiceover microphone (`audioRecord`, `voiceover.svg`, 24×24 -> `RecordDialog.qml`).
    if draw_right_btn(
        ui,
        "tl_voiceover",
        right_tb.voiceover,
        &editor_icons.tl_voiceover,
        false,
        true,
        "Voiceover",
    )
    .clicked()
    {
        if ui_state.voiceover_dialog.open {
            ui_state.voiceover_dialog.close();
        } else {
            ui_state.voiceover_dialog.open_and_scan();
        }
    }

    // 2. Top-anchored vertical separator (`MainTimeLineToolBar.qml` L957-962: `1×16`, `#3B3B3B`, y = 0).
    ui.painter().rect_filled(
        right_tb.sep_left,
        CornerRadius::ZERO,
        Color32::from_rgb(0x3B, 0x3B, 0x3B),
    );

    // 3. Main track magnet (`mainTrackAdsorb`, `24×24`, cyan `#00C1CD` on `#1B1B1C` when ON).
    let mag_tex = if state.timeline.main_track_magnet {
        &editor_icons.tl_magnet_on
    } else {
        &editor_icons.tl_magnet_off
    };
    let mag_tip = if state.timeline.main_track_magnet {
        "Turn off main track magnet(P)"
    } else {
        "Turn on main track magnet(P)"
    };
    if draw_right_btn(
        ui,
        "tl_magnet",
        right_tb.magnet,
        mag_tex,
        state.timeline.main_track_magnet,
        true,
        mag_tip,
    )
    .clicked()
    {
        handle_toggle_main_track_magnet(state, ui_state, now);
    }

    // 4. Auto snapping (`adsorb`, `24×24`, cyan `#00C1CD` on `#1B1B1C` when ON).
    let snap_tex = if state.timeline.auto_snapping {
        &editor_icons.tl_snap_on
    } else {
        &editor_icons.tl_snap_off
    };
    let snap_tip = if state.timeline.auto_snapping {
        "Turn off auto snapping(N)"
    } else {
        "Turn on auto snapping(N)"
    };
    if draw_right_btn(
        ui,
        "tl_snap",
        right_tb.snapping,
        snap_tex,
        state.timeline.auto_snapping,
        true,
        snap_tip,
    )
    .clicked()
    {
        state.timeline.auto_snapping = !state.timeline.auto_snapping;
    }

    // 5. Linkage split button (`VEAnimSwitchMenuButton.qml`: `24×24` + `1px #262626` gap + `13×24` `#141414` chevron cap).
    let link_tip = if state.timeline.linkage {
        "Turn off linkage(~)"
    } else {
        "Turn on linkage(~)"
    };
    let (link_toggle, link_arrow, link_hov) = paint_timeline_split_switch(
        ui,
        "tl_linkage",
        right_tb.linkage_main,
        right_tb.linkage_arrow,
        state.timeline.linkage,
        ui_state.linkage_menu_open,
        &editor_icons.tl_linkage_on,
        &editor_icons.tl_linkage_off,
        &editor_icons.tl_split_arrow_down,
        &editor_icons.tl_split_arrow_up,
    );
    let mut split_hovered_tip: Option<(Pos2, &'static str)> = None;
    if link_hov {
        split_hovered_tip = Some((Pos2::new(right_tb.linkage_main.center().x, right_tb.linkage_main.max.y - 8.0), link_tip));
    }
    if link_toggle {
        state.timeline.linkage = !state.timeline.linkage;
    }
    if link_arrow {
        ui_state.linkage_menu_open = !ui_state.linkage_menu_open;
        ui_state.preview_axis_menu_open = false;
        ui_state.select_tool_menu_open = false;
    }

    // 6. Preview axis split button (`VEAnimSwitchMenuButton.qml`: `24×24` + `1px` gap + `13×24` chevron cap).
    let prev_tip = if state.timeline.preview_axis {
        "Turn off preview axis(S)"
    } else {
        "Turn on preview axis(S)"
    };
    let (prev_toggle, prev_arrow, prev_hov) = paint_timeline_split_switch(
        ui,
        "tl_preview_axis",
        right_tb.preview_main,
        right_tb.preview_arrow,
        state.timeline.preview_axis,
        ui_state.preview_axis_menu_open,
        &editor_icons.tl_preview_on,
        &editor_icons.tl_preview_off,
        &editor_icons.tl_split_arrow_down,
        &editor_icons.tl_split_arrow_up,
    );
    if prev_hov {
        split_hovered_tip = Some((Pos2::new(right_tb.preview_main.center().x, right_tb.preview_main.max.y - 8.0), prev_tip));
    }
    if prev_toggle {
        handle_toggle_preview_axis(state, ui_state, now);
    }
    if prev_arrow {
        ui_state.preview_axis_menu_open = !ui_state.preview_axis_menu_open;
        ui_state.linkage_menu_open = false;
        ui_state.select_tool_menu_open = false;
    }

    // 7. Second top-anchored vertical separator (`MainTimeLineToolBar.qml` L1125-1129: `1×16`, `#3B3B3B`, y = 0).
    ui.painter().rect_filled(
        right_tb.sep_right,
        CornerRadius::ZERO,
        Color32::from_rgb(0x3B, 0x3B, 0x3B),
    );

    // 8. Zoom to fit timeline (`quicklyAdjustZoomFit`, `/TimeLine/resources/ToolBar/timeline.svg`, 24×24).
    // 9. Zoom out (`-`, `zoom_in.svg`, 24×24), 10. Optional `VESlider`, 11. Zoom in (`+`, `zoom_out.svg`).
    // All zoom controls are disabled (`opacity: 0.4`) when the Timeline is empty, matching CapCut 10.0.
    let has_timeline_clips = !state.timeline_clips.is_empty();
    let zoom_before_tb = state.timeline.zoom_level;
    let mut did_zoom_fit = false;
    if draw_right_btn(
        ui,
        "tl_zoom_fit",
        right_tb.zoom_fit,
        &editor_icons.tl_zoom_fit,
        false,
        has_timeline_clips,
        "Zoom to fit timeline(Shift+Z)",
    )
    .clicked()
    {
        did_zoom_fit = true;
    }

    let can_zoom_out = has_timeline_clips && state.timeline.zoom_level > 0.001;
    if draw_right_btn(
        ui,
        "tl_zoom_out",
        right_tb.zoom_out,
        &editor_icons.tl_zoom_out,
        false,
        can_zoom_out,
        "Zoom out(Ctrl+-)",
    )
    .clicked()
    {
        state.timeline.zoom_out();
    }

    // 10. Optional `VESlider` (`96px` wide, `button.svg` `8×12` thumb, shown when Timeline width >= 944px).
    if let Some(slider_rect) = right_tb.zoom_slider {
        paint_timeline_zoom_slider(
            ui,
            slider_rect,
            &mut state.timeline.zoom_level,
            has_timeline_clips,
            &editor_icons.player_scale_slider,
        );
    }

    // 11. Zoom in (`+`, `zoom_out.svg`, 24×24).
    let can_zoom_in = has_timeline_clips && state.timeline.zoom_level < 0.999;
    if draw_right_btn(
        ui,
        "tl_zoom_in",
        right_tb.zoom_in,
        &editor_icons.tl_zoom_in,
        false,
        can_zoom_in,
        "Zoom in(Ctrl++)",
    )
    .clicked()
    {
        state.timeline.zoom_in();
    }

    // Keyboard zoom shortcuts (`tl_zoom_in`, `tl_zoom_out`, `tl_zoom_fit`) read live from `shortcuts_state`.
    if !ui_state.editing_title
        && !ui_state.modify_dialog_open
        && !ui_state.shortcuts_dialog_open
        && !ui_state.linkage_dialog_open
        && !ui_state.voiceover_dialog.open
        && !ui.ctx().egui_wants_keyboard_input()
        && has_timeline_clips
    {
        let (kb_zoom_in, kb_zoom_out, kb_zoom_fit) = ui.input(|i| {
            (
                ui_state.shortcuts_state.matches_pressed(i, "tl_zoom_in"),
                ui_state.shortcuts_state.matches_pressed(i, "tl_zoom_out"),
                ui_state.shortcuts_state.matches_pressed(i, "tl_zoom_fit"),
            )
        });
        if kb_zoom_fit {
            did_zoom_fit = true;
        } else if kb_zoom_in {
            state.timeline.zoom_in();
        } else if kb_zoom_out {
            state.timeline.zoom_out();
        }
    }

    // Toolbar dropdown popups.
    if ui_state.select_tool_menu_open {
        show_select_tool_popup(ui, sel_rect, tb_rect.max.y, state, ui_state, editor_icons, cleartype_text);
    }
    if ui_state.linkage_menu_open {
        let anchor = right_tb.linkage_main.union(right_tb.linkage_arrow);
        show_linkage_menu_popup(ui, anchor, state, ui_state, cleartype_text);
    }
    if ui_state.preview_axis_menu_open {
        let anchor = right_tb.preview_main.union(right_tb.preview_arrow);
        show_preview_axis_menu_popup(
            ui,
            anchor,
            state.timeline.preview_axis,
            ui_state,
            editor_icons,
            cleartype_text,
            now,
        );
    }
    if let (Some(pop_item), Some(pop_anchor)) = (ui_state.left_tb_popup_item, ui_state.left_tb_popup_anchor) {
        show_left_toolbar_hover_popup(
            ui,
            pop_item,
            pop_anchor,
            tb_rect,
            state,
            ui_state,
            editor_icons,
            cleartype_text,
            now,
        );
    }

    // --- 3B. Track-Header Divider, Empty Dropzone, Playhead Cursor & Bottom Scrollbar (`MainTimeLine.qml`) ---
    let dragging_media = ui_state.dragging_media_id;
    let tl_pointer = ui.input(|i| i.pointer.latest_pos());
    let canvas_area = Rect::from_min_max(Pos2::new(rect.min.x, tb_rect.max.y), rect.max);
    let dragging_over_timeline =
        dragging_media.is_some() && tl_pointer.is_some_and(|p| canvas_area.contains(p));
    let has_track_content = !state.timeline_clips.is_empty() || dragging_over_timeline;
    let show_ruler = !state.timeline_clips.is_empty() || dragging_media.is_some();
    let tl_canvas = compute_timeline_canvas_layout_ex(
        rect,
        tb_rect,
        state.timeline.playhead_fraction,
        ui_state.timeline_header_folded,
        has_track_content,
    );
    let viewport_w = (rect.max.x - 6.0 - tl_canvas.header_divider.max.x).max(60.0);
    let time_left_margin = (tl_canvas.playhead_min_x - tl_canvas.header_divider.max.x).max(0.0);
    if did_zoom_fit && !state.timeline_clips.is_empty() {
        state.zoom_fit_to_viewport(viewport_w, time_left_margin);
        ui_state.timeline_scroll_x = 0.0;
    } else if !did_zoom_fit
        && (state.timeline.zoom_level - zoom_before_tb).abs() > 1e-5
        && !state.timeline_clips.is_empty()
    {
        let old_pps = timeline_px_per_sec(zoom_before_tb);
        let new_pps = timeline_px_per_sec(state.timeline.zoom_level);
        ui_state.timeline_scroll_x = compute_playhead_anchored_scroll_x(
            state.timeline_playhead_secs,
            state.timeline_duration_secs(),
            old_pps,
            new_pps,
            ui_state.timeline_scroll_x,
            viewport_w,
            time_left_margin,
        );
    }
    let mut px_per_sec = timeline_px_per_sec(state.timeline.zoom_level);

    // Wheel zoom (`tl_zoom_scroll`, default `Ctrl+Scroll`) / trackpad pinch, horizontal scroll
    // (`tl_left_right`, default `Alt+Scroll`, plus `Shift+Scroll`/horizontal wheel), and plain
    // vertical track scroll (`tl_up_down`, `Scroll`, `MainTimeLine.qml` L1045-1106).
    let mut manual_hscroll = false;
    if !state.timeline_clips.is_empty() {
        if tl_pointer.is_some_and(|p| canvas_area.contains(p)) {
            let (mods, scroll, zoom_delta) = ui.input(|i| (i.modifiers, i.smooth_scroll_delta, i.zoom_delta()));
            let zoom_mod = ui_state.shortcuts_state.matches_wheel_modifier(mods, "tl_zoom_scroll");
            let hscroll_mod = ui_state.shortcuts_state.matches_wheel_modifier(mods, "tl_left_right")
                || (mods.shift && !mods.ctrl && !mods.command && !mods.alt);
            let is_zoom = (zoom_delta - 1.0).abs() > 1e-4 || (zoom_mod && scroll.y.abs() > 0.1);
            if is_zoom {
                let old_pps = px_per_sec;
                let dz = if (zoom_delta - 1.0).abs() > 1e-4 {
                    zoom_delta.ln() * 0.18
                } else {
                    (scroll.y / 120.0).clamp(-1.5, 1.5) * 0.045
                };
                state.timeline.zoom_level = (state.timeline.zoom_level + dz).clamp(0.0, 1.0);
                px_per_sec = timeline_px_per_sec(state.timeline.zoom_level);
                ui_state.timeline_scroll_x = compute_playhead_anchored_scroll_x(
                    state.timeline_playhead_secs,
                    state.timeline_duration_secs(),
                    old_pps,
                    px_per_sec,
                    ui_state.timeline_scroll_x,
                    viewport_w,
                    time_left_margin,
                );
            } else if scroll.x.abs() > 0.1 || (hscroll_mod && scroll.y.abs() > 0.1) {
                let dx = if scroll.x.abs() > 0.1 { scroll.x } else { scroll.y };
                ui_state.timeline_scroll_x -= dx;
                manual_hscroll = true;
            } else if scroll.y.abs() > 0.1 {
                ui_state.timeline_scroll_y =
                    (ui_state.timeline_scroll_y - scroll.y * 0.65).max(0.0);
            }
        }
    } else {
        ui_state.timeline_scroll_x = 0.0;
        ui_state.timeline_scroll_y = 0.0;
        ui_state.timeline_max_scroll_y = 0.0;
        ui_state.timeline_auto_scroll_start = None;
        ui_state.dragging_timeline_clip = None;
        ui_state.timeline_follow_suppressed = false;
        ui_state.track_more_menu_open = false;
        ui_state.track_fold_menu_open = false;
    }
    let (content_timeline_w, max_scroll_x) = compute_timeline_scroll_bounds(
        state.timeline_duration_secs(),
        px_per_sec,
        viewport_w,
        time_left_margin,
        !state.timeline_clips.is_empty(),
    );
    // CapCut 9.9 playback auto-page (`VECreator.dll` `0x1826a73ec–0x1826a747c` + `vtable+0x170` `0x1826ee840`):
    // when Timeline playback is active and the playhead leaves the visible viewport, immediately turn
    // the page so the playhead reappears at `viewport_w / 10.0` (`10%` from the left edge).
    let timeline_is_playing =
        state.is_playing && state.selected_media_id.is_none() && !state.timeline_clips.is_empty();
    let (followed_scroll_x, follow_suppressed) = compute_playback_playhead_follow_scroll(
        timeline_is_playing,
        manual_hscroll,
        state.timeline_playhead_secs,
        px_per_sec,
        ui_state.timeline_scroll_x,
        viewport_w,
        time_left_margin,
        max_scroll_x,
        ui_state.timeline_follow_suppressed,
    );
    ui_state.timeline_scroll_x = followed_scroll_x;
    ui_state.timeline_follow_suppressed = follow_suppressed;

    // CapCut 10.0 continuous edge auto-scroll (`MainTimeLine.qml` `cursorScrollTimer` / `dragScrollTimer` /
    // `dropScrollTimer` / `cutScrollTimer`, `autoScrollMargin: 20`, `VECreator.dll` `0x182b2c6a8–0x182b2c6bd`:
    // `20ms` tick, `12 -> 60 px/tick` horizontal, `0.8 -> 4 px/tick` vertical, plus overshoot boost).
    // Runs BEFORE computing `origin_x` so ruler, clips, scrollbar, and playhead move with 0-frame lag.
    let vp_left = tl_canvas.header_divider.max.x;
    let vp_right = (rect.max.x - 6.0).max(vp_left + 1.0);
    let (auto_any_down, auto_dt, auto_ptr) = ui.input(|i| {
        (
            i.pointer.primary_down() || i.pointer.secondary_down(),
            i.unstable_dt,
            i.pointer.interact_pos().or_else(|| i.pointer.latest_pos()),
        )
    });
    let playhead_edge_active = ui_state.playhead_scrubbing && auto_any_down;
    let clip_drag_edge_active = ui_state.dragging_timeline_clip.is_some_and(|d| d.active);
    let trim_edge_active = ui_state.trimming_clip.is_some();
    let media_edge_active = dragging_over_timeline;
    let marquee_edge_active = ui_state.timeline_marquee.as_ref().is_some_and(|m| m.active) && auto_any_down;
    let marquee_started_in_adsorb = ui_state
        .timeline_marquee
        .as_ref()
        .is_some_and(|m| m.started_in_bottom_adsorb);
    let mut edge_auto_scrolled = false;
    if !state.timeline_clips.is_empty()
        && (playhead_edge_active
            || clip_drag_edge_active
            || trim_edge_active
            || media_edge_active
            || marquee_edge_active)
    {
        if let Some(p) = auto_ptr {
            let vp_rect = Rect::from_min_max(
                Pos2::new(vp_left, tl_canvas.header_divider.min.y),
                Pos2::new(
                    vp_right,
                    (tl_canvas.scrollbar_rect.min.y - 2.0).max(tl_canvas.header_divider.min.y + 40.0),
                ),
            );
            let allow_v = clip_drag_edge_active
                || media_edge_active
                || (marquee_edge_active && !(marquee_started_in_adsorb && p.y > vp_rect.center().y));
            let (nx, ny, nstart, moved) = step_timeline_edge_auto_scroll(
                p,
                vp_rect,
                ui_state.timeline_scroll_x,
                max_scroll_x,
                ui_state.timeline_scroll_y,
                ui_state.timeline_max_scroll_y,
                allow_v,
                ui_state.timeline_auto_scroll_start,
                now,
                auto_dt,
            );
            ui_state.timeline_scroll_x = nx;
            ui_state.timeline_scroll_y = ny;
            ui_state.timeline_auto_scroll_start = nstart;
            edge_auto_scrolled = moved;
            if moved {
                ui.ctx().request_repaint();
            }
        }
    } else {
        ui_state.timeline_auto_scroll_start = None;
    }
    let origin_x = (tl_canvas.playhead_min_x - ui_state.timeline_scroll_x).round();

    // 1. Interactive left `timeLineHeader` vertical divider (`MainTimeLine.qml` `foldLine` + `foldLineMouseArea`):
    //    idle `#141414`, hover `#686868` (`Alpha30W_White_03`), instant `#141414` `"Hide panel"` / `"Expand panel"`
    //    `LVToolTip`, and click/drag toggle between unfolded (`124px` populated / `28px` empty) and folded (`28px` populated / `6px` empty).
    let fold_hit = tl_canvas.header_divider.expand2(Vec2::new(4.0, 0.0));
    let fold_resp = ui.interact(fold_hit, egui::Id::NULL.with("ed_tl_fold_line"), Sense::click_and_drag());
    let fold_hovered = fold_resp.hovered() || fold_resp.dragged();
    if fold_hovered {
        let cursor = if ui_state.timeline_header_folded {
            &editor_icons.cursor_fold_open
        } else {
            &editor_icons.cursor_fold_close
        };
        ui.ctx().set_cursor_image(Some(cursor.clone()));
    }
    if fold_resp.drag_started() {
        ui_state.fold_line_drag_start_x = ui.input(|i| i.pointer.interact_pos().map(|p| p.x));
    }
    if fold_resp.dragged() {
        if let (Some(start_x), Some(cur_x)) = (
            ui_state.fold_line_drag_start_x,
            ui.input(|i| i.pointer.interact_pos().map(|p| p.x)),
        ) {
            let dx = cur_x - start_x;
            if !ui_state.timeline_header_folded && dx < -6.0 {
                ui_state.timeline_header_folded = true;
                ui_state.track_more_menu_open = false;
                ui_state.fold_line_drag_start_x = None;
            } else if ui_state.timeline_header_folded && dx > 6.0 {
                ui_state.timeline_header_folded = false;
                ui_state.track_fold_menu_open = false;
                ui_state.fold_line_drag_start_x = None;
            }
        }
    }
    if fold_resp.drag_stopped() {
        ui_state.fold_line_drag_start_x = None;
    }
    if fold_resp.clicked() {
        ui_state.timeline_header_folded = !ui_state.timeline_header_folded;
        ui_state.track_more_menu_open = false;
        ui_state.track_fold_menu_open = false;
    }
    let fold_color = if fold_hovered {
        Color32::from_rgb(0x68, 0x68, 0x68)
    } else {
        Color32::from_rgb(0x14, 0x14, 0x14)
    };
    ui.painter()
        .rect_filled(tl_canvas.header_divider, CornerRadius::ZERO, fold_color);

    // 2. Dashed empty dropzone (`MainTimeLine.qml` `timeLinePlaceHolder`: `height: 70`, `radius: 8`,
    //    fill `#2A2A2A` (`Alpha2W_White_002`), border `dashPattern: [1, 3]` `#3A3A3A` (`Alpha10W_White_01`)).
    //    Hidden as soon as media is dragged over the Timeline or clips exist.
    if !has_track_content {
        let drop_fill = Color32::from_rgb(0x2A, 0x2A, 0x2A);
        ui.painter().rect_filled(tl_canvas.drop_rect, CornerRadius::same(8), drop_fill);
        paint_dashed_rounded_rect(
            ui.painter(),
            tl_canvas.drop_rect.shrink(0.5),
            7.5,
            1.0,
            Color32::from_rgb(0x3A, 0x3A, 0x3A),
            1.0,
            3.0,
        );

        // `placeHolderIcon.png` (`32×32`, `leftMargin: 16`, vertically centered) +
        // `"Drag material here and start to create"` (`leftMargin: 8`, `SubtitleRegular12`, `#D4D4D4`).
        ui.painter().image(
            editor_icons.tl_placeholder_film.id(),
            tl_canvas.placeholder_icon,
            uv,
            Color32::WHITE,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(
                (tl_canvas.placeholder_icon.max.x + 8.0).round(),
                tl_canvas.drop_rect.center().y.round(),
            ),
            "Drag material here and start to create",
            12.0,
            CtWeight::Regular,
            Color32::from_rgb(0xD4, 0xD4, 0xD4),
            drop_fill,
        );
    }

    let timeline_fps = active_timeline_fps(state);
    // 2b. Ruler + main track content (`TimelineRuler`, `TimeLineTrackHeader.qml`, `MainTimeLineSegmentVideo.qml`).
    let ruler_rect = Rect::from_min_max(
        Pos2::new(tl_canvas.header_divider.max.x, tb_rect.max.y),
        Pos2::new(rect.max.x - 4.0, tb_rect.max.y + RULER_HEIGHT_EXPANDED),
    );
    if show_ruler {
        paint_timeline_ruler(
            ui,
            &tl_canvas,
            rect,
            tb_rect,
            origin_x,
            px_per_sec,
            timeline_fps,
            &state.timeline_markers,
            cleartype_text,
        );
        let _ = ui.interact(ruler_rect, egui::Id::NULL.with("ed_tl_ruler"), Sense::click_and_drag());
    }
    let (over_any_clip, track_header_tip) = if has_track_content {
        show_main_track_content(
            ui,
            rect,
            &tl_canvas,
            origin_x,
            px_per_sec,
            state,
            ui_state,
            editor_icons,
            cleartype_text,
            dragging_media.filter(|_| dragging_over_timeline),
            tl_pointer,
            fold_hovered,
        )
    } else {
        ui_state.timeline_marquee = None;
        (false, None)
    };

    // 3. Playhead cursor handle & full-stem hover/press/scrub (`MainTimeLine.qml` `TimelineCursor`
    //    L1800-2004 + `VECTimelineCursor::paint` `0x1829ca774–0x1829ca8cb`):
    //    - Idle: hollow white U-cap (`header_normal.svg`) + translucent 2-phys-px white stem (`rgba(255,255,255,120)`).
    //    - Pressed (Primary OR Secondary mouse button on cap, vertical stem outside clips, or ruler):
    //      solid white U-cap (`header_normal_pressed.svg`) + locked `movable_cursor` (`←|→`) that
    //      stays active even when scrubbing across clips until mouse release.
    let ppp = ui.ctx().pixels_per_point();
    let cur_playhead_x = if show_ruler {
        (origin_x + (state.timeline_playhead_secs as f32) * px_per_sec).round()
    } else {
        tl_canvas.playhead_head.center().x.round()
    };
    let cur_head = Rect::from_min_size(
        Pos2::new(cur_playhead_x - 7.0, tl_canvas.playhead_head.min.y),
        Vec2::splat(14.0),
    );
    let cur_stem_hit = Rect::from_min_max(
        Pos2::new(cur_playhead_x - 7.0, cur_head.max.y),
        Pos2::new(cur_playhead_x + 7.0, tl_canvas.playhead_stem.max.y),
    );
    let (any_pressed, any_down, pointer_pos) = ui.input(|i| {
        (
            i.pointer.primary_pressed() || i.pointer.secondary_pressed(),
            i.pointer.primary_down() || i.pointer.secondary_down(),
            i.pointer.interact_pos().or_else(|| i.pointer.latest_pos()),
        )
    });
    let playhead_clip = Rect::from_min_max(
        Pos2::new(vp_left, tl_canvas.playhead_head.min.y),
        Pos2::new(rect.max.x, tl_canvas.playhead_stem.max.y),
    );
    let in_head = pointer_pos.is_some_and(|p| cur_head.expand(4.0).intersect(playhead_clip).contains(p));
    let in_stem = show_ruler
        && !over_any_clip
        && pointer_pos.is_some_and(|p| cur_stem_hit.intersect(playhead_clip).contains(p));
    let in_ruler = show_ruler && pointer_pos.is_some_and(|p| ruler_rect.contains(p));
    let scrub_blocked = ui_state.media_click_over_popup
        || fold_hovered
        || ui_state.trimming_clip.is_some()
        || ui_state.dragging_volume_clip_id.is_some()
        || ui_state.dragging_timeline_clip.is_some()
        || ui_state.timeline_marquee.is_some()
        || dragging_media.is_some();

    let was_scrubbing = ui_state.playhead_scrubbing;
    let step = resolve_playhead_scrub_step(
        was_scrubbing,
        ui_state.playhead_scrub_last_x,
        any_pressed,
        any_down,
        pointer_pos.map(|p| p.x),
        in_head,
        in_stem,
        in_ruler,
        scrub_blocked,
    );
    ui_state.playhead_scrubbing = step.scrubbing;
    ui_state.playhead_scrub_last_x = step.last_x;
    if !was_scrubbing && step.scrubbing && state.is_playing {
        // Grabbing the playhead cap immediately pauses playback so the playhead never runs away.
        state.is_playing = false;
        ui_state.stop_playback();
        ui_state.scrub_cache.set_playback_active(false);
        ui.ctx().request_repaint();
    }
    let effective_seek_x = step.seek_to_x.or_else(|| {
        (edge_auto_scrolled && step.scrubbing)
            .then(|| pointer_pos.map(|p| p.x))
            .flatten()
    });
    if let Some(sx) = effective_seek_x {
        if show_ruler {
            if !state.timeline_clips.is_empty() {
                scrub_timeline_playhead(
                    state,
                    ui_state,
                    origin_x,
                    px_per_sec,
                    sx.clamp(vp_left, vp_right),
                    ui.ctx(),
                );
            }
        } else {
            let span = (tl_canvas.playhead_max_x - tl_canvas.playhead_min_x).max(1.0);
            state.timeline.playhead_fraction = ((sx - tl_canvas.playhead_min_x) / span).clamp(0.0, 1.0);
        }
    } else if was_scrubbing && !step.scrubbing {
        // Releasing the playhead settles onto ONE crisp 1:1 Lanczos-3 frame in `show_player_panel`.
        ui_state.timeline_auto_scroll_start = None;
        ui_state.playhead_adsorbed = false;
        ui_state.timeline_still_key = None;
        ui.ctx().request_repaint();
    }

    // Recompute playhead geometry after any immediate press/scrub/auto-scroll seek for zero-lag rendering.
    let (playhead_x, playhead_head, playhead_stem, playhead_visible) = if show_ruler {
        let x = (origin_x + (state.timeline_playhead_secs as f32) * px_per_sec).round();
        let vis = x > vp_left - 7.0 && x < rect.max.x + 7.0;
        let head = Rect::from_min_size(Pos2::new(x - 7.0, tl_canvas.playhead_head.min.y), Vec2::splat(14.0));
        let stem = compute_playhead_stem_rect(x, head.max.y - 0.5, tl_canvas.playhead_stem.max.y, ppp);
        (x, head, stem, vis)
    } else {
        (
            tl_canvas.playhead_head.center().x.round(),
            tl_canvas.playhead_head,
            tl_canvas.playhead_stem,
            true,
        )
    };
    // CapCut 9.9 `MainTimeLine.qml` L1788–1795 single-frame ruler highlight rectangle:
    // visible whenever `zoomPixelSize > VECConstKeys.kRulerPixelSize1s` (`300 px/s`), spanning
    // `[playhead_x, playhead_x + frame_width]` across `timelineRuler.height` (`24px`) in `White1A`
    // (`#3F3F3F` over `#262626`), painted right beneath the playhead U-cap & stem.
    if show_ruler {
        let frame_clip = Rect::from_min_max(
            Pos2::new(vp_left, tl_canvas.playhead_head.min.y),
            Pos2::new(rect.max.x - 4.0, tl_canvas.playhead_head.min.y + RULER_HEIGHT_EXPANDED),
        );
        if let Some(frame_box) = compute_playhead_frame_highlight_rect(
            playhead_x,
            tl_canvas.playhead_head.min.y,
            px_per_sec,
            timeline_fps,
            frame_clip,
        ) {
            ui.painter()
                .rect_filled(frame_box, CornerRadius::ZERO, RULER_FRAME_MASK_COLOR);
        }
    }
    let pointer_moved_for_playhead = match (pointer_pos, ui_state.playhead_hover_last_pointer) {
        (Some(cur), Some(prev)) => (cur - prev).length_sq() > 0.01,
        _ => false,
    };
    ui_state.playhead_hover_last_pointer = pointer_pos;

    if playhead_visible {
        let head_hit = playhead_head.expand(4.0).intersect(playhead_clip);
        let head_hovered = head_hit.is_positive()
            && ui
                .interact(
                    head_hit,
                    egui::Id::NULL.with("ed_tl_playhead"),
                    Sense::click_and_drag(),
                )
                .hovered();
        let stem_hovered = if show_ruler && !over_any_clip && ui_state.trimming_clip.is_none() {
            let stem_hit = Rect::from_min_max(
                Pos2::new(playhead_stem.center().x - 7.0, playhead_head.max.y),
                Pos2::new(playhead_stem.center().x + 7.0, playhead_stem.max.y),
            )
            .intersect(playhead_clip);
            stem_hit.is_positive()
                && ui
                    .interact(stem_hit, egui::Id::NULL.with("ed_tl_playhead_stem"), Sense::drag())
                    .hovered()
        } else {
            false
        };
        let raw_playhead_hovered = !scrub_blocked && (head_hovered || stem_hovered || in_head || in_stem);
        let playhead_pressed = ui_state.playhead_scrubbing;
        let pointer_in_canvas_x = pointer_pos.is_some_and(|p| p.x >= vp_left && p.x <= rect.max.x);
        let show_playhead_cursor = resolve_playhead_hover_cursor(
            ui_state.playhead_hover_cursor_active,
            raw_playhead_hovered,
            playhead_pressed,
            pointer_in_canvas_x,
            fold_hovered,
            pointer_moved_for_playhead,
        );
        ui_state.playhead_hover_cursor_active = show_playhead_cursor;

        if show_playhead_cursor {
            if show_ruler {
                ui.ctx()
                    .set_cursor_image(Some(editor_icons.cursor_movable_horizontal.clone()));
            } else {
                ui.ctx().set_cursor_icon(CursorIcon::ResizeHorizontal);
            }
        }
        let (head_tint, stem_color) = if show_ruler {
            (Color32::WHITE, PLAYHEAD_STEM_COLOR)
        } else if playhead_pressed {
            (Color32::WHITE, PLAYHEAD_STEM_COLOR)
        } else {
            (Color32::from_rgb(0x55, 0x55, 0x55), Color32::from_rgb(0x3B, 0x3B, 0x3F))
        };
        let head_tex = if show_ruler && ui_state.playhead_adsorbed {
            if playhead_pressed {
                &editor_icons.tl_playhead_adsorb_pressed
            } else {
                &editor_icons.tl_playhead_adsorb
            }
        } else if show_ruler && playhead_pressed {
            &editor_icons.tl_playhead_pressed
        } else {
            &editor_icons.tl_playhead
        };
        // Clip U-cap & stem strictly to `[header_divider.max.x .. rect.max.x]` (`timeLineHeaderCoverArea` +
        // `timelineContainer.clip`), matching CapCut's crisp half-cap edge clipping during edge auto-scroll.
        ui.scope_builder(egui::UiBuilder::new().max_rect(playhead_clip), |ui| {
            ui.set_clip_rect(playhead_clip);
            ui.painter().rect_filled(playhead_stem, CornerRadius::ZERO, stem_color);
            ui.painter().image(head_tex.id(), playhead_head, uv, head_tint);
        });
    } else {
        ui_state.playhead_hover_cursor_active = false;
    }

    // CapCut 10.0 `MainTimeLine.qml:1660-1787` Preview Axis (`MainTimeLineAxis`):
    // Hovering across ruler/tracks while `preview_axis` is ON paints a `1.5px` dashed `[1, 3]`
    // `#FCCF15` (`LVColor.State_Warning_Default`) vertical axis + optional 1-frame `White1A` ruler
    // highlight, live-scrubbing Player frame/timecode (and optional 60ms audio grain in `video and audio`
    // mode) WITHOUT moving the committed white playhead; exiting immediately restores the playhead frame.
    let preview_axis_allowed = state.timeline.preview_axis
        && show_ruler
        && !state.timeline_clips.is_empty()
        && !state.is_playing
        && !scrub_blocked
        && !ui_state.playhead_scrubbing
        && state.selected_media_id.is_none();
    let preview_hover_pt = preview_axis_allowed
        .then(|| {
            pointer_pos.filter(|p| {
                p.x >= vp_left
                    && p.x <= vp_right
                    && p.y >= tl_canvas.playhead_head.min.y
                    && p.y <= tl_canvas.scrollbar_rect.min.y
            })
        })
        .flatten();
    if let Some(hp) = preview_hover_pt {
        let total = state.timeline_duration_secs();
        let raw_t = (f64::from((hp.x - origin_x) / px_per_sec.max(0.01))).clamp(0.0, total);
        let hover_t = if px_per_sec > RULER_PIXEL_SIZE_1S {
            let fps = f64::from(timeline_fps.max(1.0));
            ((raw_t * fps).round() / fps).clamp(0.0, total)
        } else {
            raw_t
        };
        let prev_x = (origin_x + (hover_t as f32) * px_per_sec).round();
        let axis_clip = Rect::from_min_max(
            Pos2::new(vp_left, tl_canvas.playhead_head.min.y),
            Pos2::new(vp_right, tl_canvas.scrollbar_rect.min.y),
        );
        ui.scope_builder(egui::UiBuilder::new().max_rect(axis_clip), |ui| {
            ui.set_clip_rect(axis_clip);
            // 1-frame ruler highlight (`previewFrameMask`, `LVColor.White1A`) when zoomed past 1s.
            let frame_clip = Rect::from_min_max(
                Pos2::new(vp_left, tl_canvas.playhead_head.min.y),
                Pos2::new(vp_right, tl_canvas.playhead_head.min.y + RULER_HEIGHT_EXPANDED),
            );
            if let Some(frame_box) = compute_playhead_frame_highlight_rect(
                prev_x,
                tl_canvas.playhead_head.min.y,
                px_per_sec,
                timeline_fps,
                frame_clip,
            ) {
                ui.painter()
                    .rect_filled(frame_box, CornerRadius::ZERO, RULER_FRAME_MASK_COLOR);
            }
            paint_preview_axis_dashed_line(
                ui.painter(),
                prev_x,
                tl_canvas.playhead_head.min.y,
                tl_canvas.scrollbar_rect.min.y,
            );
        });
        let changed = ui_state
            .preview_axis_hover_secs
            .is_none_or(|prev| (prev - hover_t).abs() > 1e-4);
        ui_state.preview_axis_hover_secs = Some(hover_t);
        if changed {
            ui.ctx().request_repaint();
            // Audio scrub grain when `"Preview video and audio"` is enabled (`previewImageAudio`).
            let audio_ok = ui_state.preview_video_and_audio
                && !ui_state.voiceover_dialog.should_mute_project_audio();
            let moved_enough = ui_state
                .preview_axis_last_audio_secs
                .is_none_or(|prev| (prev - hover_t).abs() >= 0.04);
            if audio_ok && moved_enough && (now - ui_state.preview_axis_last_audio_at) >= 0.055 {
                if let Some((clip, asset)) = state.active_timeline_clip_at(hover_t) {
                    if matches!(asset.kind, MediaAssetKind::Video | MediaAssetKind::Audio)
                        && !clip.disabled
                        && !state.is_track_audio_silenced(clip.track_index)
                    {
                        let gain = clip.volume_linear_gain();
                        if gain > 1e-4 {
                            let src_t = timeline_clip_source_secs(
                                clip.start_secs,
                                clip.trim_in_secs,
                                clip.trim_out_secs,
                                hover_t,
                            );
                            ui_state.audio_scrub_worker.request_grain(
                                asset.path.clone(),
                                src_t,
                                gain,
                            );
                            ui_state.preview_axis_last_audio_secs = Some(hover_t);
                            ui_state.preview_axis_last_audio_at = now;
                        }
                    }
                }
            }
        }
    } else if ui_state.preview_axis_hover_secs.is_some() {
        ui_state.preview_axis_hover_secs = None;
        ui_state.preview_axis_last_audio_secs = None;
        ui_state.audio_scrub_worker.clear();
        ui_state.timeline_still_key = None;
        ui_state.timeline_seek_dirty = true;
        ui.ctx().request_repaint();
    }

    // 4. Bottom horizontal scrollbar (`MainTimeLine.qml` `ScrollBar.horizontal`: starts right after `timeLineHeader`
    //    divider, `6px` tall pill `radius: 3`, `#404040` (`Transparency_White_012`), hover `#5C5C5C`).
    //    Interactive draggable thumb whenever timeline content exceeds the visible width.
    let sb_track = tl_canvas.scrollbar_rect;
    let sb_thumb = if max_scroll_x > 0.5 {
        let ratio = (viewport_w / content_timeline_w.max(1.0)).clamp(0.08, 1.0);
        let thumb_w = (sb_track.width() * ratio).max(36.0).min(sb_track.width()).round();
        let travel = (sb_track.width() - thumb_w).max(1.0);
        let frac = (ui_state.timeline_scroll_x / max_scroll_x).clamp(0.0, 1.0);
        Rect::from_min_size(
            Pos2::new((sb_track.min.x + frac * travel).round(), sb_track.min.y),
            Vec2::new(thumb_w, sb_track.height()),
        )
    } else {
        sb_track
    };
    let sb_resp = ui.interact(
        sb_track.expand2(Vec2::new(0.0, 3.0)),
        egui::Id::NULL.with("ed_tl_hscroll"),
        if max_scroll_x > 0.5 { Sense::click_and_drag() } else { Sense::hover() },
    );
    if max_scroll_x > 0.5 && sb_resp.dragged() {
        let travel = (sb_track.width() - sb_thumb.width()).max(1.0);
        ui_state.timeline_scroll_x = (ui_state.timeline_scroll_x
            + sb_resp.drag_delta().x / travel * max_scroll_x)
            .clamp(0.0, max_scroll_x);
        if timeline_is_playing {
            ui_state.timeline_follow_suppressed = true;
        }
    } else if max_scroll_x > 0.5 && sb_resp.clicked() {
        if let Some(p) = sb_resp.interact_pointer_pos() {
            let travel = (sb_track.width() - sb_thumb.width()).max(1.0);
            let frac = ((p.x - sb_track.min.x - sb_thumb.width() * 0.5) / travel).clamp(0.0, 1.0);
            ui_state.timeline_scroll_x = frac * max_scroll_x;
            if timeline_is_playing {
                ui_state.timeline_follow_suppressed = true;
            }
        }
    }
    let sb_color = if sb_resp.hovered() || sb_resp.dragged() {
        Color32::from_rgb(0x5C, 0x5C, 0x5C)
    } else {
        Color32::from_rgb(0x40, 0x40, 0x40)
    };
    ui.painter().rect_filled(sb_thumb, CornerRadius::same(3), sb_color);

    // Track header context menus (`TimeLineTrackHeader.qml`: expanded `...` & folded `...`).
    if ui_state.track_more_menu_open {
        show_track_more_menu_popup(ui, state, ui_state, editor_icons, cleartype_text);
    }
    if ui_state.track_fold_menu_open {
        show_track_fold_menu_popup(ui, state, ui_state, cleartype_text);
    }

    // Instant `LVToolTip` (`LVToolTipWindow.qml`: `needDelayShow: false`, `#141414`, `r=4`, `4×2` padding,
    // `#C5C5C5` `11px` Regular) floating cleanly over toolbar buttons, track header icons, and `foldLine`.
    let active_tip = if ui_state.left_tb_popup_item.is_some() {
        None
    } else {
        split_hovered_tip.or(tl_hovered_tip)
    };
    if let Some((tip_pos, tip_text)) = active_tip {
        if ui_state.tl_tip_text.as_deref() != Some(tip_text) {
            ui_state.tl_tip_text = Some(tip_text.to_owned());
            ui_state.tl_tip_since = now;
        }
        let elapsed = now - ui_state.tl_tip_since;
        if elapsed >= 0.50 {
            if let Some((title, body)) = tip_text.split_once('\n') {
                paint_rich_feature_tooltip(ui, tip_pos, ui.ctx().content_rect(), title, body, cleartype_text);
            } else {
                paint_instant_lv_tooltip(ui, tip_pos, ui.ctx().content_rect(), tip_text, cleartype_text);
            }
        } else {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64((0.50 - elapsed).max(0.01)));
        }
    } else {
        ui_state.tl_tip_text = None;
        if let Some((tip_pos, tip_text)) = track_header_tip {
            paint_instant_lv_tooltip(ui, tip_pos, ui.ctx().content_rect(), tip_text, cleartype_text);
        } else if fold_hovered {
            let tip_text = if ui_state.timeline_header_folded {
                "Expand panel"
            } else {
                "Hide panel"
            };
            let pointer_y = ui
                .input(|i| i.pointer.hover_pos().or_else(|| i.pointer.interact_pos()))
                .map_or(tl_canvas.header_divider.center().y, |p| p.y);
            paint_instant_lv_tooltip(
                ui,
                Pos2::new(tl_canvas.header_divider.center().x, pointer_y),
                rect,
                tip_text,
                cleartype_text,
            );
        }
    }
}

/// Renders CapCut 9.9's instant `LVToolTipWindow.qml` (`#141414`, `radius: 4`, `4px` horizontal / `2px` vertical
/// padding, `#C5C5C5` `11px` Regular) directly at the hovered control point with zero delay.
fn paint_rich_feature_tooltip(
    ui: &egui::Ui,
    anchor: Pos2,
    bounds: Rect,
    title: &str,
    body: &str,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let card_bg = Color32::from_rgb(0x2B, 0x2B, 0x2E);
    let title_fg = rgb(EditorPalette::TEXT_PRIMARY);
    let body_fg = Color32::from_rgb(0x9C, 0x9C, 0xA4);
    let lines: Vec<&str> = body.lines().collect();
    let max_body_w = lines
        .iter()
        .map(|l| cleartype_text.measure_width(ui, l, 11.0, CtWeight::Regular, body_fg, card_bg))
        .fold(0.0_f32, f32::max);
    let title_w = cleartype_text.measure_width(ui, title, 12.5, CtWeight::SemiBold, title_fg, card_bg);
    let card_w = (max_body_w.max(title_w) + 26.0).ceil();
    let card_h = 32.0 + (lines.len() as f32) * 15.0;
    let tip_x = anchor
        .x
        .clamp(bounds.min.x + 4.0, (bounds.max.x - card_w - 4.0).max(bounds.min.x + 4.0))
        .round();
    let tip_y = (anchor.y + 11.0)
        .clamp(bounds.min.y + 4.0, (bounds.max.y - card_h - 4.0).max(bounds.min.y + 4.0))
        .round();
    let tip_pos = Pos2::new(tip_x, tip_y);

    egui::Area::new(egui::Id::NULL.with("ed_lv_rich_tooltip"))
        .order(egui::Order::Tooltip)
        .fixed_pos(tip_pos)
        .interactable(false)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(card_w, card_h), Sense::hover());
            let corner = CornerRadius::same(3);
            ui.painter().rect_filled(rect, corner, card_bg);
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((rect.min.x + 10.0).round(), (rect.min.y + 15.0).round()),
                title,
                12.5,
                CtWeight::SemiBold,
                title_fg,
                card_bg,
            );
            for (idx, line) in lines.iter().enumerate() {
                let ly = (rect.min.y + 33.0 + (idx as f32) * 15.0).round();
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((rect.min.x + 10.0).round(), ly),
                    line,
                    11.0,
                    CtWeight::Regular,
                    body_fg,
                    card_bg,
                );
            }
        });
}

pub(crate) fn paint_instant_lv_tooltip(
    ui: &egui::Ui,
    anchor: Pos2,
    bounds: Rect,
    text: &str,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let tip_bg = Color32::from_rgb(0x14, 0x14, 0x14);
    let tip_fg = Color32::from_rgb(0xC5, 0xC5, 0xC5);
    let lines: Vec<&str> = text.lines().collect();
    let max_w = lines
        .iter()
        .map(|l| cleartype_text.measure_width(ui, l, 11.0, CtWeight::Regular, tip_fg, tip_bg))
        .fold(0.0_f32, f32::max);
    let tip_w = (max_w + 10.0).ceil().max(48.0);
    let line_h = 15.0;
    let tip_h = if lines.len() <= 1 {
        18.0
    } else {
        (lines.len() as f32) * line_h + 6.0
    };
    let tip_x = (anchor.x - tip_w * 0.5)
        .clamp(bounds.min.x - 1.0, (bounds.max.x - tip_w - 2.0).max(bounds.min.x))
        .round();
    let tip_y = (anchor.y + 11.0)
        .clamp(bounds.min.y + 4.0, (bounds.max.y - tip_h - 4.0).max(bounds.min.y + 4.0))
        .round();
    let tip_pos = Pos2::new(tip_x, tip_y);

    egui::Area::new(egui::Id::NULL.with("ed_lv_instant_tooltip"))
        .order(egui::Order::Tooltip)
        .fixed_pos(tip_pos)
        .interactable(false)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(tip_w, tip_h), Sense::hover());
            let corner = CornerRadius::same(4);
            let shadow = egui::Shadow {
                offset: [0, 2],
                blur: 8,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 85),
            };
            ui.painter().add(shadow.as_shape(rect, corner));
            ui.painter().rect(
                rect,
                corner,
                tip_bg,
                Stroke::new(0.5, Color32::from_rgba_unmultiplied(0x2A, 0x2A, 0x2E, 180)),
                StrokeKind::Inside,
            );
            if lines.len() <= 1 {
                cleartype_text.paint_center_w(
                    ui,
                    Pos2::new(rect.center().x.round(), rect.center().y.round()),
                    lines.first().copied().unwrap_or(""),
                    11.0,
                    CtWeight::Regular,
                    tip_fg,
                    tip_bg,
                );
            } else {
                for (idx, line) in lines.iter().enumerate() {
                    let ly = (rect.min.y + 3.0 + (idx as f32) * line_h + line_h * 0.5).round();
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new((rect.min.x + 6.0).round(), ly),
                        line,
                        11.0,
                        CtWeight::Regular,
                        tip_fg,
                        tip_bg,
                    );
                }
            }
        });
}

/// Exact CapCut 9.9 Timeline canvas geometry (`MainTimeLine.qml`: `timeLineHeader`, `timeLinePlaceHolder`,
/// `TimelineCursor`, and `ScrollBar.horizontal`).
#[derive(Debug, Clone, Copy)]
struct TimelineCanvasLayout {
    header_divider: Rect,
    drop_rect: Rect,
    placeholder_icon: Rect,
    playhead_min_x: f32,
    playhead_max_x: f32,
    playhead_head: Rect,
    playhead_stem: Rect,
    scrollbar_rect: Rect,
}

/// Computes pixel-exact Timeline canvas rects matching `MainTimeLine.qml` and REA measurements:
/// - `timeLineHeader`: `foldWidth = 28px`, `1px` `#141414` border at `panel.min.x + 27` from `tb.max.y + 27` to `panel.max.y`
/// - `timeLinePlaceHolder`: `left = panel.min.x + 78` (`28 + 50`), `right = panel.max.x - 6`, `height = 70`, `32×32` icon at `leftMargin: 16`
/// - `TimelineCursor`: `14×14` handle flush at `y = tb.max.y`, `2px` stem ending `6px` above scrollbar
/// - `ScrollBar.horizontal`: `height = 6`, `2px` above panel bottom, starting `3px` right of `header_divider`.
#[cfg(test)]
fn compute_timeline_canvas_layout(
    panel_rect: Rect,
    tb_rect: Rect,
    playhead_fraction: f32,
    header_folded: bool,
) -> TimelineCanvasLayout {
    compute_timeline_canvas_layout_ex(panel_rect, tb_rect, playhead_fraction, header_folded, false)
}

/// Same as [`compute_timeline_canvas_layout`], but with `header_expanded = true` the `timeLineHeader`
/// widens to CapCut's populated `124px` track header (`TimeLineTrackHeader.qml`: video/lock/hide/mute/more).
fn compute_timeline_canvas_layout_ex(
    panel_rect: Rect,
    tb_rect: Rect,
    playhead_fraction: f32,
    header_folded: bool,
    header_expanded: bool,
) -> TimelineCanvasLayout {
    let header_w: f32 = match (header_expanded, header_folded) {
        (true, false) => 124.0, // Populated expanded (`TimeLineTrackHeader.qml`: 5 icons)
        (true, true) => 28.0,   // Populated folded (`MainTimeLine.qml`: `foldWidth = 28`, centered `...`)
        (false, false) => 28.0, // Empty unfolded (`foldWidth = 28`)
        (false, true) => 6.0,   // Empty folded slim edge
    };
    const RULER_H: f32 = 27.0;  // `timelineRuler.rulerHeightSpan`
    const TIME_LEFT_MARGIN: f32 = 50.0; // `VECContext.timelineOffset` -> `28 + 50 = 78px`
    const END_SHADOW_W: f32 = 6.0; // `timelineEndShadow.width`
    const SCROLLBAR_H: f32 = 6.0;
    const SCROLLBAR_BOTTOM_MARGIN: f32 = 2.0;

    let header_div_x = (panel_rect.min.x + header_w - 1.0).round();
    let header_divider = Rect::from_min_max(
        Pos2::new(header_div_x, (tb_rect.max.y + RULER_H).round()),
        Pos2::new(header_div_x + 1.0, panel_rect.max.y.round()),
    );

    let sb_max_y = (panel_rect.max.y - SCROLLBAR_BOTTOM_MARGIN).round();
    let sb_min_y = sb_max_y - SCROLLBAR_H;
    let scrollbar_rect = Rect::from_min_max(
        Pos2::new((header_div_x + 3.0).round(), sb_min_y),
        Pos2::new((panel_rect.max.x - END_SHADOW_W).max(header_div_x + 28.0).round(), sb_max_y),
    );

    let flicker_top = (tb_rect.max.y + RULER_H).round();
    let flicker_bottom = (sb_min_y - 4.0).max(flicker_top + 40.0).round();
    let drop_left = (header_div_x + 1.0 + TIME_LEFT_MARGIN).round();
    let drop_right = (panel_rect.max.x - END_SHADOW_W).max(drop_left + 120.0).round();
    let drop_h = 70.0_f32.min((flicker_bottom - flicker_top - 12.0).max(40.0)).round();
    let drop_top = ((flicker_top + flicker_bottom - drop_h) * 0.5).round();
    let drop_rect = Rect::from_min_size(
        Pos2::new(drop_left, drop_top),
        Vec2::new(drop_right - drop_left, drop_h),
    );

    let placeholder_icon = Rect::from_min_size(
        Pos2::new((drop_rect.min.x + 16.0).round(), (drop_rect.center().y - 16.0).round()),
        Vec2::splat(32.0),
    );

    let playhead_min_x = drop_left;
    let playhead_max_x = (drop_right - 14.0).max(playhead_min_x + 10.0).round();
    let playhead_x = (playhead_min_x
        + playhead_fraction.clamp(0.0, 1.0) * (playhead_max_x - playhead_min_x))
        .round();
    let playhead_head = Rect::from_min_size(
        Pos2::new((playhead_x - 7.0).round(), tb_rect.max.y.round()),
        Vec2::splat(14.0),
    );
    let stem_bottom = (sb_min_y - 6.0).max(playhead_head.max.y + 8.0).round();
    let playhead_stem = Rect::from_min_max(
        Pos2::new(playhead_x - 1.0, playhead_head.max.y),
        Pos2::new(playhead_x + 1.0, stem_bottom),
    );

    TimelineCanvasLayout {
        header_divider,
        drop_rect,
        placeholder_icon,
        playhead_min_x,
        playhead_max_x,
        playhead_head,
        playhead_stem,
        scrollbar_rect,
    }
}

/// Timeline horizontal scale: exactly `16 px/s` at CapCut's default zoom (`zoom_level = 0.35`,
/// `00:10` major ticks every `160px`), doubling / halving per `0.1` zoom step.
fn timeline_px_per_sec(zoom_level: f32) -> f32 {
    16.0 * 2.0_f32.powf((zoom_level.clamp(0.0, 1.0) - 0.35) * 10.0)
}

/// CapCut 9.9 REA (`VECreator.dll` `MainTimeLineCanvasModelImpl::setPixelSize` `0x182706f6f`,
/// constant `[0x18a6d5048] = 0x3fd3333333333333 = 0.3`): trailing empty canvas slack after the
/// last clip equals `30%` of the scrollable timeline viewport width.
const TIMELINE_TRAILING_SLACK_RATIO: f32 = 0.3;

/// Computes CapCut 9.9's exact `timeLineFlicker.contentWidth` and `maxContentX`
/// (`MainTimeLineCanvasModelImpl::setPixelSize` `0x182706f5b–0x182706f81` + `0x182709090`
/// + `MainTimeLine.qml` L411, L1153).
fn compute_timeline_scroll_bounds(
    duration_secs: f64,
    px_per_sec: f32,
    viewport_w: f32,
    time_left_margin: f32,
    has_clips: bool,
) -> (f32, f32) {
    let vp = viewport_w.max(60.0);
    let left_margin = time_left_margin.max(0.0);
    if !has_clips {
        return (vp, 0.0);
    }
    let min_canvas_w = (vp - left_margin).max(0.0);
    let candidate_w = (duration_secs.max(0.0) as f32) * px_per_sec.max(0.01)
        + vp * TIMELINE_TRAILING_SLACK_RATIO;
    let canvas_w = candidate_w.max(min_canvas_w);
    let flicker_content_w = left_margin + canvas_w;
    let max_scroll_x = (flicker_content_w - vp).max(0.0);
    (flicker_content_w, max_scroll_x)
}

/// Computes the post-zoom `timeline_scroll_x` (`contentX`) that locks the playhead at its exact
/// pre-zoom screen X across every zoom input (`Ctrl+Wheel`, trackpad pinch, toolbar `-`/`+`/slider,
/// and `Ctrl+-`/`Ctrl++`), matching CapCut 9.9 `MainTimeLineCanvasModelImpl::setPixelSize`
/// (`0x182706eb9–0x182706f21`) + `onPixelSizeChanged` (`0x1826a7576–0x1826a761a`).
fn compute_playhead_anchored_scroll_x(
    playhead_secs: f64,
    duration_secs: f64,
    old_pps: f32,
    new_pps: f32,
    old_scroll_x: f32,
    viewport_w: f32,
    time_left_margin: f32,
) -> f32 {
    let old_cursor_x = (playhead_secs.max(0.0) as f32) * old_pps.max(0.01);
    let old_screen_offset = old_cursor_x - old_scroll_x;
    let new_cursor_x = (playhead_secs.max(0.0) as f32) * new_pps.max(0.01);
    let (_, new_max_scroll_x) =
        compute_timeline_scroll_bounds(duration_secs, new_pps, viewport_w, time_left_margin, true);
    (new_cursor_x - old_screen_offset).clamp(0.0, new_max_scroll_x)
}

/// CapCut 9.9 REA (`VECreator.dll` `0x1826ee8bb`, constant `[0x18a6d53d8] = 0x4024000000000000 = 10.0`):
/// when playback auto-pages the zoomed Timeline, the playhead reappears at `viewport_w / 10.0`
/// (`10%` of viewport width from the left edge).
const TIMELINE_PLAYBACK_PAGE_INSET_DIVISOR: f32 = 10.0;

/// Updates `scroll_x` (`contentX`) and `follow_suppressed` (`!0xaa3`) during Timeline playback,
/// matching CapCut 9.9 `VECreator.dll` `0x1826a73ec–0x1826a747c` + `vtable+0x170` (`0x1826ee840`).
#[allow(clippy::too_many_arguments)]
fn compute_playback_playhead_follow_scroll(
    is_playing: bool,
    manual_scroll: bool,
    playhead_secs: f64,
    px_per_sec: f32,
    scroll_x: f32,
    viewport_w: f32,
    time_left_margin: f32,
    max_scroll_x: f32,
    follow_suppressed: bool,
) -> (f32, bool) {
    let max_s = max_scroll_x.max(0.0);
    let clamped_scroll = scroll_x.clamp(0.0, max_s);
    if !is_playing {
        return (clamped_scroll, false);
    }
    if manual_scroll {
        return (clamped_scroll, true);
    }
    let vp = viewport_w.max(60.0);
    let cursor_flicker_x =
        time_left_margin.max(0.0) + (playhead_secs.max(0.0) as f32) * px_per_sec.max(0.01);
    if cursor_flicker_x >= clamped_scroll && cursor_flicker_x <= clamped_scroll + vp {
        (clamped_scroll, false)
    } else if !follow_suppressed {
        let left_inset = vp / TIMELINE_PLAYBACK_PAGE_INSET_DIVISOR;
        let paged_scroll = (cursor_flicker_x - left_inset).clamp(0.0, max_s);
        (paged_scroll, false)
    } else {
        (clamped_scroll, true)
    }
}

/// Populated main-track geometry (`MainTimeLineTrackBase.qml` + `TimeLineTrackHeader.qml`).
#[derive(Debug, Clone, Copy)]
struct MainTrackLayout {
    /// Full-width `74px` main track row (clip vertical extent).
    lane: Rect,
    /// `video | lock | hide | mute | more` `16×16` header icons (`24px` pitch, first centered at `+15px`).
    header_icons: [Rect; 5],
    /// `38×38` `Cover` tile, `rightMargin: 8` left of `00:00`.
    cover: Rect,
}

/// CapCut 10.0 REA timeline track stack constants (`VECConstKeys` + `MainTimeLineVideoTrack.qml`
/// + `MainTimeLineTrackBase.qml` + `MainTimeLineFollowSegments.qml` + `MainTimeLine.qml:1172-1193`):
/// - Empty main-track drop placeholder height: `48px` inside a `50px` lane (`1st` drag in CapCut).
/// - Secondary/overlay video clip height: `50px` inside `52px` lane (`kSegmentVerticalGap = 1px`).
/// - Vertical gap between adjacent track lanes (`kTrackGap`): `2px` (`4px` clip-to-clip visual gap).
/// - Floating drag ghost height (`MainTimeLineFollowSegments.qml`): `50px`.
/// - Upper reserved empty drop band above topmost overlay track: `47px` (pixel-verified `427 -> 474`).
/// - Lower scroll padding below Main Track at bottom scroll: `52px` (pixel-verified `581..632`).
/// - `bottomAdsorbRect` top apron above pinned Main Track: `8px` (`1px #000000` + `7px #2F2F2F`).
const TIMELINE_EMPTY_MAIN_CLIP_H: f32 = 48.0;
const TIMELINE_OVERLAY_CLIP_H: f32 = 50.0;
const TIMELINE_SEGMENT_V_GAP: f32 = 1.0;
const TIMELINE_TRACK_GAP: f32 = 2.0;
const TIMELINE_DRAG_GHOST_H: f32 = 50.0;
const TIMELINE_UPPER_RESERVED_AREA: f32 = 47.0;
const TIMELINE_LOWER_RESERVED_AREA: f32 = 52.0;
const TIMELINE_BOTTOM_ADSORB_APRON: f32 = 8.0;

#[derive(Debug, Clone, Copy)]
struct OverlayTrackLayout {
    track_index: usize,
    /// Full track lane (`52px` tall = `50px` clip + `1px` top/bottom `kSegmentVerticalGap`).
    lane: Rect,
    clip_min_y: f32,
    clip_h: f32,
    /// `video | lock | hide | mute | more (...)` `16×16` header icons (`24px` pitch).
    header_icons: [Rect; 5],
}

#[derive(Debug, Clone)]
struct TimelineTrackStackLayout {
    /// Main video track (`track_index == 0`) lane (`clip_h + 2px`), `Cover`, and header icons.
    main: MainTrackLayout,
    main_clip_min_y: f32,
    main_clip_h: f32,
    /// Overlay video tracks (`track_index = 1..=N`) ordered bottom-to-top above the main track.
    overlays: Vec<OverlayTrackLayout>,
    /// Maximum vertical scroll offset in logical px (`0.0` when all tracks fit without scrolling).
    max_scroll_y: f32,
    /// Clamped vertical scroll offset actually applied to this layout.
    scroll_y: f32,
    /// CapCut `bottomAdsorbRect` (`Fill_Background_Level4` `#2F2F2F` + `1px #000000` top hairline)
    /// pinning the Main Track at the bottom when overlay tracks push its natural bottom past `vp_bot`.
    bottom_adsorb_rect: Option<Rect>,
    /// Maximum visible Y for overlay tracks and overlay left headers (`adsorb_top` when adsorbed,
    /// else `vp_bot`), allowing lower overlay tracks to peek cleanly behind `bottomAdsorbRect`.
    overlay_clip_max_y: f32,
}

impl TimelineTrackStackLayout {
    fn clip_vertical_band(&self, track_index: usize) -> (f32, f32) {
        if track_index == 0 {
            (self.main_clip_min_y, self.main_clip_h)
        } else if let Some(ov) = self.overlays.iter().find(|o| o.track_index == track_index) {
            (ov.clip_min_y, ov.clip_h)
        } else {
            (self.main_clip_min_y, self.main_clip_h)
        }
    }
}

/// Computes the vertical stack of the main video track (`track_index == 0`) plus any overlay video
/// tracks (`track_index >= 1`), matching CapCut 10.0 `MainTimeLine.qml` (`bottomAdsorbRect` L1172-1193)
/// and vertical scrolling.
fn compute_timeline_track_stack(
    panel_rect: Rect,
    canvas: &TimelineCanvasLayout,
    main_clip_h: f32,
    overlay_count: usize,
    scroll_x: f32,
    scroll_y: f32,
) -> TimelineTrackStackLayout {
    let vp_top = canvas.header_divider.min.y.round();
    let vp_bot = (canvas.scrollbar_rect.min.y - 2.0).max(vp_top + 40.0).round();
    let vp_h = (vp_bot - vp_top).max(40.0);
    let clip_h = main_clip_h.min((vp_h - TIMELINE_SEGMENT_V_GAP * 2.0).max(36.0)).round();
    let main_lane_h = clip_h + TIMELINE_SEGMENT_V_GAP * 2.0;

    let overlay_lane_h = TIMELINE_OVERLAY_CLIP_H + TIMELINE_SEGMENT_V_GAP * 2.0; // 52px
    let overlay_stride = overlay_lane_h + TIMELINE_TRACK_GAP; // 54px

    let (main_top, max_scroll_y, applied_scroll_y, bottom_adsorb_rect, overlay_clip_max_y) =
        if overlay_count == 0 {
            let offset = 64.0_f32.min(((vp_h - main_lane_h) * 0.5).max(6.0));
            let top = (vp_top + offset).round();
            (top, 0.0_f32, 0.0_f32, None, vp_bot)
        } else {
            let main_virtual_top =
                TIMELINE_UPPER_RESERVED_AREA + (overlay_count as f32) * overlay_stride;
            let content_h = main_virtual_top + main_lane_h + TIMELINE_LOWER_RESERVED_AREA;
            let max_sy = (content_h - vp_h).max(0.0);
            let sy = scroll_y.clamp(0.0, max_sy);
            let natural_main_top = (vp_top + main_virtual_top - sy).round();
            let natural_main_bot = natural_main_top + main_lane_h;
            if natural_main_bot > vp_bot {
                let pinned_top = (vp_bot - main_lane_h).round().max(vp_top);
                let adsorb_top = (pinned_top - TIMELINE_BOTTOM_ADSORB_APRON).max(vp_top);
                let adsorb_bot = (panel_rect.max.y - 2.0).max(vp_bot).round();
                let adsorb_rect = Rect::from_min_max(
                    Pos2::new(panel_rect.min.x, adsorb_top),
                    Pos2::new(panel_rect.max.x - 6.0, adsorb_bot),
                );
                (pinned_top, max_sy, sy, Some(adsorb_rect), adsorb_top)
            } else {
                (natural_main_top, max_sy, sy, None, vp_bot)
            }
        };

    let main_lane = Rect::from_min_max(
        Pos2::new(panel_rect.min.x, main_top),
        Pos2::new(panel_rect.max.x, main_top + main_lane_h),
    );
    let main_cy = main_lane.center().y.round();
    let mut header_icons = [Rect::NOTHING; 5];
    for (i, r) in header_icons.iter_mut().enumerate() {
        let cx = panel_rect.min.x + 15.0 + 24.0 * (i as f32);
        *r = Rect::from_center_size(Pos2::new(cx, main_cy), Vec2::splat(16.0));
    }
    let cover = Rect::from_min_size(
        Pos2::new((canvas.playhead_min_x - scroll_x - 8.0 - 38.0).round(), main_cy - 19.0),
        Vec2::splat(38.0),
    );
    let main = MainTrackLayout {
        lane: main_lane,
        header_icons,
        cover,
    };

    let mut overlays = Vec::with_capacity(overlay_count);
    for idx in 0..overlay_count {
        let track_index = idx + 1;
        let idx_from_top = overlay_count - track_index;
        let lane_top = (vp_top
            + TIMELINE_UPPER_RESERVED_AREA
            + (idx_from_top as f32) * overlay_stride
            - applied_scroll_y)
            .round();
        let lane_bot = lane_top + overlay_lane_h;
        let lane = Rect::from_min_max(
            Pos2::new(panel_rect.min.x, lane_top),
            Pos2::new(panel_rect.max.x, lane_bot),
        );
        let ov_cy = lane.center().y.round();
        let mut ov_icons = [Rect::NOTHING; 5];
        for (i, r) in ov_icons.iter_mut().enumerate() {
            let cx = panel_rect.min.x + 15.0 + 24.0 * (i as f32);
            *r = Rect::from_center_size(Pos2::new(cx, ov_cy), Vec2::splat(16.0));
        }
        overlays.push(OverlayTrackLayout {
            track_index,
            lane,
            clip_min_y: lane_top + TIMELINE_SEGMENT_V_GAP,
            clip_h: TIMELINE_OVERLAY_CLIP_H,
            header_icons: ov_icons,
        });
    }

    TimelineTrackStackLayout {
        main,
        main_clip_min_y: main_top + TIMELINE_SEGMENT_V_GAP,
        main_clip_h: clip_h,
        overlays,
        max_scroll_y,
        scroll_y: applied_scroll_y,
        bottom_adsorb_rect,
        overlay_clip_max_y,
    }
}

/// CapCut drag-over resolution matching `MainTimeLineHighlightTipsSegment.qml` (gray bordered
/// placeholder on an existing track) vs `MainTimeLineHighlightTipsTrack.qml` (`1.5px` horizontal
/// cyan line inserting a new overlay video track above/between existing tracks).
#[derive(Debug, Clone, Copy, PartialEq)]
enum TimelineDragTarget {
    ExistingTrack {
        track_index: usize,
        start_secs: f64,
        placeholder_rect: Rect,
        snap_line_x: Option<f32>,
    },
    InsertOverlayTrack {
        insert_track_index: usize,
        start_secs: f64,
        insert_line_y: f32,
        snap_line_x: Option<f32>,
    },
}

impl TimelineDragTarget {
    #[must_use]
    fn start_secs(self) -> f64 {
        match self {
            Self::ExistingTrack { start_secs, .. }
            | Self::InsertOverlayTrack { start_secs, .. } => start_secs,
        }
    }

    #[must_use]
    fn snap_line_x(self) -> Option<f32> {
        match self {
            Self::ExistingTrack { snap_line_x, .. }
            | Self::InsertOverlayTrack { snap_line_x, .. } => snap_line_x,
        }
    }
}

/// CapCut Desktop 10.0 `MainTimeLineAdsorbModelImpl` (`VECreator.dll` `0x18b0064f0`, loaded in
/// `adsorbSegment` `0x182b2e8e0` and all adsorb entry points): universal `6.0` logical-pixel
/// magnetic snap threshold (`6.0 / px_per_sec` seconds, `|delta| <= thresh`), toggled by
/// `Auto snapping (N)`.
const TIMELINE_ADSORB_RADIUS_PX: f32 = 6.0;

/// CapCut `MainTimeLineCursorModelImpl::xToAdsorbedTime` (`0x182a09d40`) ->
/// `MainTimeLineAdsorbModelImpl::adsorbSegment` (`0x182b2e8e0`, `duration = 0`, `6.0` logical px):
/// magnetically snaps a Timeline playhead timestamp to `00:00` or any clip's start/end edge across
/// all tracks within `TIMELINE_ADSORB_RADIUS_PX` when `state.timeline.auto_snapping` is enabled.
/// Prefers clip start edges on exact-seam ties so `active_visible_video_clip_at(t)` always lands
/// squarely on the incoming clip's frame #0.
fn snap_playhead_secs(
    raw_secs: f64,
    px_per_sec: f32,
    state: &EditorWorkspaceState,
) -> Option<f64> {
    if !state.timeline.auto_snapping || state.timeline_clips.is_empty() {
        return None;
    }
    let pps = f64::from(px_per_sec.max(0.01));
    let max_px = f64::from(TIMELINE_ADSORB_RADIUS_PX) + 1e-4;
    let mut best: Option<(f64, bool, f64)> = None;
    let mut consider = |cand: f64, is_start: bool| {
        let cand = cand.max(0.0);
        let dist_px = (raw_secs - cand).abs() * pps;
        if dist_px > max_px {
            return;
        }
        let replace = match best {
            None => true,
            Some((b_dist, b_start, _)) => {
                dist_px + 1e-6 < b_dist || ((dist_px - b_dist).abs() <= 1e-6 && is_start && !b_start)
            }
        };
        if replace {
            best = Some((dist_px, is_start, cand));
        }
    };
    consider(0.0, true);
    for c in &state.timeline_clips {
        consider(c.start_secs, true);
        consider(c.end_secs(), false);
    }
    for m in &state.timeline_markers {
        consider(m.0, true);
    }
    best.map(|(_, _, cand)| cand)
}

/// Snaps a dragged clip's start timestamp against `00:00`, the playhead, existing clip edges,
/// and timeline markers when `auto_snapping` is enabled (`MainTimeLineAdsorbModelImpl`, `6.0px`).
fn snap_drag_start_secs(
    pointer_x: f32,
    origin_x: f32,
    px_per_sec: f32,
    clip_dur_secs: f64,
    ignore_clip_id: Option<u64>,
    state: &EditorWorkspaceState,
) -> (f64, Option<f32>) {
    let pps = px_per_sec.max(0.01);
    let raw_t = f64::from((pointer_x - origin_x) / pps).max(0.0);
    if !state.timeline.auto_snapping {
        return (raw_t, None);
    }
    let thresh_secs = (f64::from(TIMELINE_ADSORB_RADIUS_PX) + 1e-4) / f64::from(pps);
    let mut candidates =
        Vec::with_capacity(2 + state.timeline_clips.len() * 2 + state.timeline_markers.len());
    candidates.push(0.0_f64);
    candidates.push(state.timeline_playhead_secs.max(0.0));
    for c in &state.timeline_clips {
        if ignore_clip_id == Some(c.id) {
            continue;
        }
        candidates.push(c.start_secs);
        candidates.push(c.end_secs());
    }
    for m in &state.timeline_markers {
        candidates.push(m.0.max(0.0));
    }

    let mut best_dist = thresh_secs;
    let mut snapped_start = raw_t;
    let mut snap_x: Option<f32> = None;

    for cand in candidates {
        let d_left = (raw_t - cand).abs();
        if d_left <= best_dist {
            best_dist = d_left;
            snapped_start = cand.max(0.0);
            snap_x = Some((origin_x + (cand as f32) * pps).round());
        }
        let cand_from_right = cand - clip_dur_secs;
        if cand_from_right >= 0.0 {
            let d_right = (raw_t - cand_from_right).abs();
            if d_right <= best_dist {
                best_dist = d_right;
                snapped_start = cand_from_right;
                snap_x = Some((origin_x + (cand as f32) * pps).round());
            }
        }
    }
    (snapped_start, snap_x)
}

/// Resolves whether a dragged media clip targets the main track (full-height bordered gray
/// placeholder), an existing non-overlapping overlay track, or inserts a new overlay track above
/// (horizontal `1.5px` cyan insertion line matching `MainTimeLineHighlightTipsTrack.qml`).
fn compute_timeline_drag_target(
    pointer: Pos2,
    origin_x: f32,
    px_per_sec: f32,
    clip_dur_secs: f64,
    stack: &TimelineTrackStackLayout,
    state: &EditorWorkspaceState,
) -> TimelineDragTarget {
    let w = ((clip_dur_secs as f32) * px_per_sec).round().max(8.0);
    if state.timeline_clips.is_empty() {
        return TimelineDragTarget::ExistingTrack {
            track_index: 0,
            start_secs: 0.0,
            placeholder_rect: Rect::from_min_size(
                Pos2::new(origin_x.round(), stack.main_clip_min_y),
                Vec2::new(w, stack.main_clip_h),
            ),
            snap_line_x: None,
        };
    }

    // Main track (`track_index == 0`): pointer on or below the main track top edge -> append slot
    // matching exact full main-track clip height (`74px` at Default) + `2px` crisp gap after clip
    // (skipped when Main Track is locked so drops create an unlocked overlay track above).
    if pointer.y >= stack.main.lane.min.y && !state.is_track_locked(0) {
        let main_end = state.main_track_duration_secs();
        let gap = if main_end > 0.0 { 2.0 } else { 0.0 };
        let slot_x = (origin_x + (main_end as f32) * px_per_sec + gap).round();
        let slot_w = (w - gap).max(8.0);
        return TimelineDragTarget::ExistingTrack {
            track_index: 0,
            start_secs: main_end,
            placeholder_rect: Rect::from_min_size(
                Pos2::new(slot_x, stack.main_clip_min_y),
                Vec2::new(slot_w, stack.main_clip_h),
            ),
            snap_line_x: None,
        };
    }

    // Above the main track: snap horizontally and check existing overlay tracks or insert a new one.
    let (snapped_start, snap_line_x) =
        snap_drag_start_secs(pointer.x, origin_x, px_per_sec, clip_dur_secs, None, state);

    if pointer.y >= stack.overlay_clip_max_y {
        return TimelineDragTarget::InsertOverlayTrack {
            insert_track_index: 1,
            start_secs: snapped_start,
            insert_line_y: stack.overlay_clip_max_y.round(),
            snap_line_x,
        };
    }

    if let Some(top_ov) = stack.overlays.last() {
        if pointer.y < top_ov.lane.min.y {
            return TimelineDragTarget::InsertOverlayTrack {
                insert_track_index: top_ov.track_index + 1,
                start_secs: snapped_start,
                insert_line_y: (top_ov.lane.min.y - TIMELINE_TRACK_GAP).round(),
                snap_line_x,
            };
        }
        for ov in stack.overlays.iter().rev() {
            let ov_vis_max_y = ov.lane.max.y.min(stack.overlay_clip_max_y);
            if ov.lane.min.y >= stack.overlay_clip_max_y {
                continue;
            }
            if pointer.y >= ov.lane.min.y && pointer.y <= ov_vis_max_y {
                let edge_zone = ((ov_vis_max_y - ov.lane.min.y) / 6.0).clamp(4.0, 10.0);
                if pointer.y < ov.lane.min.y + edge_zone {
                    return TimelineDragTarget::InsertOverlayTrack {
                        insert_track_index: ov.track_index + 1,
                        start_secs: snapped_start,
                        insert_line_y: (ov.lane.min.y - TIMELINE_TRACK_GAP).round(),
                        snap_line_x,
                    };
                }
                if ov_vis_max_y == ov.lane.max.y && pointer.y > ov.lane.max.y - edge_zone {
                    return TimelineDragTarget::InsertOverlayTrack {
                        insert_track_index: ov.track_index,
                        start_secs: snapped_start,
                        insert_line_y: (ov.lane.max.y + 1.0).round(),
                        snap_line_x,
                    };
                }
                if !state.is_track_locked(ov.track_index)
                    && !state.has_overlap_on_track(ov.track_index, snapped_start, clip_dur_secs, None)
                {
                    let sx = (origin_x + (snapped_start as f32) * px_per_sec).round();
                    return TimelineDragTarget::ExistingTrack {
                        track_index: ov.track_index,
                        start_secs: snapped_start,
                        placeholder_rect: Rect::from_min_size(
                            Pos2::new(sx, ov.clip_min_y),
                            Vec2::new(w, ov.clip_h),
                        ),
                        snap_line_x,
                    };
                }
                return TimelineDragTarget::InsertOverlayTrack {
                    insert_track_index: ov.track_index + 1,
                    start_secs: snapped_start,
                    insert_line_y: (ov.lane.min.y - TIMELINE_TRACK_GAP).round(),
                    snap_line_x,
                };
            }
        }
        // Not inside any overlay lane -> pointer sits in the gap directly below a visible overlay track.
        for ov in &stack.overlays {
            let ov_vis_max_y = ov.lane.max.y.min(stack.overlay_clip_max_y);
            if ov.lane.min.y >= stack.overlay_clip_max_y {
                continue;
            }
            if pointer.y > ov_vis_max_y {
                return TimelineDragTarget::InsertOverlayTrack {
                    insert_track_index: ov.track_index,
                    start_secs: snapped_start,
                    insert_line_y: (ov_vis_max_y + 1.0).min(stack.overlay_clip_max_y).round(),
                    snap_line_x,
                };
            }
        }
    }

    // No overlay tracks yet (or right above main track): insert overlay track 1 with cyan line
    // directly along the top of the main track (`MainTimeLineHighlightTipsTrack.qml`).
    TimelineDragTarget::InsertOverlayTrack {
        insert_track_index: 1,
        start_secs: snapped_start,
        insert_line_y: (stack.main.lane.min.y - TIMELINE_TRACK_GAP).round(),
        snap_line_x,
    }
}

/// Resolves CapCut 10.0's intra-timeline clip drag (`MainTimeLineSegment.qml` +
/// `MainTimeLineCanvasModelImpl::dragSegmentPositionInCanvasChanged`):
/// - Returns `(float_rect, target)` where `float_rect` follows `(pointer - grab_offset)` freely in 2D
///   (with `X` magnetically locked to `adsorbX` when snapped and keeping `orig_clip_h`), while
///   `target` selects either `ExistingTrack` (gray bordered placeholder underneath) or
///   `InsertOverlayTrack` (`1.5px` horizontal cyan line) based on `float_rect.center().y`.
#[allow(clippy::too_many_arguments)]
fn compute_clip_drag_target_and_float(
    pointer: Pos2,
    grab_offset_x: f32,
    grab_offset_y: f32,
    orig_clip_h: f32,
    clip_id: u64,
    clip_dur_secs: f64,
    origin_x: f32,
    px_per_sec: f32,
    stack: &TimelineTrackStackLayout,
    state: &EditorWorkspaceState,
) -> (Rect, TimelineDragTarget) {
    let clip_w = ((clip_dur_secs as f32) * px_per_sec).round().max(8.0);
    // Match `MainTimeLineSegment.qml` L451 (`shadowBkg` `anchors.rightMargin: root.width > 2 ? 1 : 0`)
    // so the floating clip keeps the exact pixel width of its stationary `shadowBkg` without jumping 1px.
    let float_w = if clip_w > 2.0 {
        (clip_w - TIMELINE_CLIP_SEAM_RIGHT_MARGIN).max(1.0)
    } else {
        clip_w
    };
    let raw_left_x = pointer.x - grab_offset_x;
    let (snapped_start, snap_line_x) = snap_drag_start_secs(
        raw_left_x,
        origin_x,
        px_per_sec,
        clip_dur_secs,
        Some(clip_id),
        state,
    );
    let float_x = if snap_line_x.is_some() {
        (origin_x + (snapped_start as f32) * px_per_sec).round()
    } else {
        raw_left_x.max(origin_x).round()
    };
    let float_y = (pointer.y - grab_offset_y).round();
    let float_rect = Rect::from_min_size(Pos2::new(float_x, float_y), Vec2::new(float_w, orig_clip_h));
    let probe_y = float_rect.center().y;

    let cur_track = state
        .timeline_clips
        .iter()
        .find(|c| c.id == clip_id)
        .map_or(0, |c| c.track_index);
    let mut other_main_clips: Vec<&TimelineClip> = state
        .timeline_clips
        .iter()
        .filter(|c| c.track_index == 0 && c.id != clip_id)
        .collect();
    other_main_clips.sort_by(|a, b| a.start_secs.total_cmp(&b.start_secs));
    let can_leave_main = cur_track > 0 || !other_main_clips.is_empty();

    let main_track_target = || -> TimelineDragTarget {
        if state.timeline.main_track_magnet {
            let ins_idx = other_main_clips
                .iter()
                .position(|c| snapped_start <= c.start_secs + c.duration_secs() * 0.5)
                .unwrap_or(other_main_clips.len());
            if ins_idx == other_main_clips.len() {
                let slot_start = other_main_clips.last().map_or(0.0, |c| c.end_secs());
                let gap = if slot_start > 0.0 { 2.0 } else { 0.0 };
                let slot_x = (origin_x + (slot_start as f32) * px_per_sec + gap).round();
                let slot_w = (clip_w - gap).max(8.0);
                TimelineDragTarget::ExistingTrack {
                    track_index: 0,
                    start_secs: slot_start,
                    placeholder_rect: Rect::from_min_size(
                        Pos2::new(slot_x, stack.main_clip_min_y),
                        Vec2::new(slot_w, stack.main_clip_h),
                    ),
                    snap_line_x,
                }
            } else {
                let slot_start = other_main_clips[ins_idx].start_secs;
                let slot_x = (origin_x + (slot_start as f32) * px_per_sec).round();
                TimelineDragTarget::ExistingTrack {
                    track_index: 0,
                    start_secs: slot_start,
                    placeholder_rect: Rect::from_min_size(
                        Pos2::new(slot_x, stack.main_clip_min_y),
                        Vec2::new(clip_w, stack.main_clip_h),
                    ),
                    snap_line_x,
                }
            }
        } else if !state.has_overlap_on_track(0, snapped_start, clip_dur_secs, Some(clip_id)) {
            let slot_x = (origin_x + (snapped_start as f32) * px_per_sec).round();
            TimelineDragTarget::ExistingTrack {
                track_index: 0,
                start_secs: snapped_start,
                placeholder_rect: Rect::from_min_size(
                    Pos2::new(slot_x, stack.main_clip_min_y),
                    Vec2::new(clip_w, stack.main_clip_h),
                ),
                snap_line_x,
            }
        } else {
            TimelineDragTarget::InsertOverlayTrack {
                insert_track_index: 1,
                start_secs: snapped_start,
                insert_line_y: (stack.main.lane.min.y - TIMELINE_TRACK_GAP).round(),
                snap_line_x,
            }
        }
    };

    if !state.is_track_locked(0) && (probe_y >= stack.main.lane.min.y || !can_leave_main) {
        return (float_rect, main_track_target());
    }

    if stack.bottom_adsorb_rect.is_some() && probe_y >= stack.overlay_clip_max_y {
        if !state.is_track_locked(0) && probe_y >= stack.main.lane.min.y - 4.0 {
            return (float_rect, main_track_target());
        }
        return (
            float_rect,
            TimelineDragTarget::InsertOverlayTrack {
                insert_track_index: 1,
                start_secs: snapped_start,
                insert_line_y: stack.overlay_clip_max_y.round(),
                snap_line_x,
            },
        );
    }

    if let Some(top_ov) = stack.overlays.last() {
        if probe_y < top_ov.lane.min.y {
            return (
                float_rect,
                TimelineDragTarget::InsertOverlayTrack {
                    insert_track_index: top_ov.track_index + 1,
                    start_secs: snapped_start,
                    insert_line_y: (top_ov.lane.min.y - TIMELINE_TRACK_GAP).round(),
                    snap_line_x,
                },
            );
        }
        for ov in stack.overlays.iter().rev() {
            let ov_vis_max_y = ov.lane.max.y.min(stack.overlay_clip_max_y);
            if ov.lane.min.y >= stack.overlay_clip_max_y {
                continue;
            }
            if probe_y >= ov.lane.min.y && probe_y <= ov_vis_max_y {
                let edge_zone = ((ov_vis_max_y - ov.lane.min.y) / 6.0).clamp(3.0, 6.0);
                if probe_y < ov.lane.min.y + edge_zone {
                    return (
                        float_rect,
                        TimelineDragTarget::InsertOverlayTrack {
                            insert_track_index: ov.track_index + 1,
                            start_secs: snapped_start,
                            insert_line_y: (ov.lane.min.y - TIMELINE_TRACK_GAP).round(),
                            snap_line_x,
                        },
                    );
                }
                if ov_vis_max_y == ov.lane.max.y && probe_y > ov.lane.max.y - edge_zone {
                    return (
                        float_rect,
                        TimelineDragTarget::InsertOverlayTrack {
                            insert_track_index: ov.track_index,
                            start_secs: snapped_start,
                            insert_line_y: (ov.lane.max.y + 1.0).round(),
                            snap_line_x,
                        },
                    );
                }
                if !state.is_track_locked(ov.track_index)
                    && !state.has_overlap_on_track(
                        ov.track_index,
                        snapped_start,
                        clip_dur_secs,
                        Some(clip_id),
                    )
                {
                    let sx = (origin_x + (snapped_start as f32) * px_per_sec).round();
                    return (
                        float_rect,
                        TimelineDragTarget::ExistingTrack {
                            track_index: ov.track_index,
                            start_secs: snapped_start,
                            placeholder_rect: Rect::from_min_size(
                                Pos2::new(sx, ov.clip_min_y),
                                Vec2::new(clip_w, ov.clip_h),
                            ),
                            snap_line_x,
                        },
                    );
                }
                return (
                    float_rect,
                    TimelineDragTarget::InsertOverlayTrack {
                        insert_track_index: ov.track_index + 1,
                        start_secs: snapped_start,
                        insert_line_y: (ov.lane.min.y - TIMELINE_TRACK_GAP).round(),
                        snap_line_x,
                    },
                );
            }
        }
        // Not inside any overlay lane -> `probe_y` sits in the inter-track gap directly below `ov`.
        for ov in &stack.overlays {
            let ov_vis_max_y = ov.lane.max.y.min(stack.overlay_clip_max_y);
            if ov.lane.min.y >= stack.overlay_clip_max_y {
                continue;
            }
            if probe_y > ov_vis_max_y {
                return (
                    float_rect,
                    TimelineDragTarget::InsertOverlayTrack {
                        insert_track_index: ov.track_index,
                        start_secs: snapped_start,
                        insert_line_y: (ov_vis_max_y + 1.0).min(stack.overlay_clip_max_y).round(),
                        snap_line_x,
                    },
                );
            }
        }
    }

    (
        float_rect,
        TimelineDragTarget::InsertOverlayTrack {
            insert_track_index: 1,
            start_secs: snapped_start,
            insert_line_y: (stack.main.lane.min.y - TIMELINE_TRACK_GAP).round(),
            snap_line_x,
        },
    )
}

#[cfg(test)]
fn compute_main_track_layout(
    panel_rect: Rect,
    canvas: &TimelineCanvasLayout,
    clip_h: f32,
    scroll_x: f32,
) -> MainTrackLayout {
    let min_top = (canvas.header_divider.min.y + 6.0).round();
    let max_bot = (canvas.scrollbar_rect.min.y - 6.0).max(min_top + 36.0).round();
    let avail_h = (max_bot - min_top).max(36.0);
    let h = clip_h.min(avail_h).round();
    let cy = canvas.drop_rect.center().y.round();
    let top = (cy - h * 0.5).clamp(min_top, (max_bot - h).max(min_top)).round();
    let lane = Rect::from_min_max(
        Pos2::new(panel_rect.min.x, top),
        Pos2::new(panel_rect.max.x, top + h),
    );
    let lane_cy = lane.center().y.round();
    let mut header_icons = [Rect::NOTHING; 5];
    for (i, r) in header_icons.iter_mut().enumerate() {
        let cx = panel_rect.min.x + 15.0 + 24.0 * (i as f32);
        *r = Rect::from_center_size(Pos2::new(cx, lane_cy), Vec2::splat(16.0));
    }
    let cover = Rect::from_min_size(
        Pos2::new((canvas.playhead_min_x - scroll_x - 8.0 - 38.0).round(), lane_cy - 19.0),
        Vec2::splat(38.0),
    );
    MainTrackLayout {
        lane,
        header_icons,
        cover,
    }
}

/// CapCut 9.9 `VECTimelineRuler` (`VECreator.dll` `0x182949B8E`–`0x18294A480`, `MainTimeLine.qml` L1413–1432)
/// visual tokens and layout geometry:
/// - `topMargin`: `3.0` logical px (`timelinePrerenderIndicator.indicatorTotalHeightSpan`)
/// - `longLineHeight`: `10.0` logical (`drawLine(x, 0, x, 10)` w/ 1px pen = `11.0px` painted)
/// - `shortLineHeight`: `longLineHeight * 0.5` (`0x188326138 = 0.5`; `drawLine(x, 0, x, 5)` = `6.0px` painted)
/// - `textOffsetX`: `4.0` (`0x18a6d4f94 = 4`), `textYSub`: `1.0` (`0x1883172f0 = 1.0`), `OverlineRegular10` (`10.0px`)
/// - Colors on `#262626`: `longLineColor = #6D6D6D` (`Line_Level4`), `lineColor = #404040` (`Transparency_White_012`),
///   `textColor = #6C6C6C` (`Grey1`).
const RULER_TOP_MARGIN: f32 = 3.0;
const RULER_HEIGHT_EXPANDED: f32 = 24.0;
const RULER_LONG_TICK_H: f32 = 11.0;
const RULER_SHORT_TICK_H: f32 = 6.0;
const RULER_TEXT_OFFSET_X: f32 = 4.0;
const RULER_TEXT_CENTER_Y_OFF: f32 = 5.5;
const RULER_TEXT_SIZE: f32 = 10.0;
const RULER_LONG_TICK_COLOR: Color32 = Color32::from_rgb(0x6D, 0x6D, 0x6D);
const RULER_SHORT_TICK_COLOR: Color32 = Color32::from_rgb(0x40, 0x40, 0x40);
const RULER_TEXT_COLOR: Color32 = Color32::from_rgb(0x6C, 0x6C, 0x6C);
/// CapCut 9.9 `VECConstKeys::kRulerPixelSize1s` (`VECreator.dll` `0x1811c8000` = `3e-4 px/µs` = `300.0 px/s`):
/// threshold above which the ruler switches into frame intervals (`15f`, `10f`, `5f`, `3f`, `2f`)
/// and displays the translucent single-frame highlight box (`MainTimeLine.qml` L1788–1795).
const RULER_PIXEL_SIZE_1S: f32 = 300.0;
/// CapCut `LVColor.White1A` over `#262626` -> `#3F3F3F` (`media_1797070355940_5f34c175.png`).
const RULER_FRAME_MASK_COLOR: Color32 = Color32::from_rgba_premultiplied(29, 29, 29, 29);

/// Returns the active Timeline frame rate (clamped cleanly, defaulting to `30.0` fps).
fn active_timeline_fps(state: &EditorWorkspaceState) -> f32 {
    state
        .active_timeline_clip_at(state.timeline_playhead_secs)
        .map(|(_, a)| a.fps)
        .or_else(|| {
            state
                .timeline_clips
                .first()
                .and_then(|c| state.media_by_id(c.media_id))
                .map(|a| a.fps)
        })
        .filter(|fps| fps.is_finite() && *fps >= 1.0)
        .unwrap_or(30.0)
}

/// One CapCut `MainRulerAccuracy` tier (`VECreator.dll` `AVTimelineRulerAccuracyConfigImpl`
/// + `VECConstKeys::kRulerPixelSize*` `0x1811c7c90`–`0x1811c80e0`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct RulerAccuracy {
    major_secs: f32,
    subdivisions: u32,
}

/// Selects CapCut 9.9's exact `MainRulerAccuracy` major interval and minor subdivision count from
/// `VECConstKeys::kRulerPixelSize*` (`px/µs × 1e6`):
/// - `<= 30`: `10s` (`10` sub), `<= 60`: `5s` (`10` sub), `<= 100`: `3s` (`6` sub),
/// - `<= 150`: `2s` (`10` sub), `<= 300` (`kRulerPixelSize1s`): `1s` (`10` sub),
/// - `<= 600`: `15f` (`5` sub), `<= 800`: `10f` (`10` sub), `<= 1000`: `5f` (`5` sub),
/// - `<= 1300`: `3f` (`3` sub), `> 1300`: `2f` (`2` sub).
fn select_ruler_accuracy(px_per_sec: f32, fps: f32) -> RulerAccuracy {
    let pps = px_per_sec.max(0.001);
    let f = fps.clamp(1.0, 240.0);
    if pps <= 0.008 {
        RulerAccuracy { major_secs: 36000.0, subdivisions: 10 }
    } else if pps <= 0.016 {
        RulerAccuracy { major_secs: 18000.0, subdivisions: 10 }
    } else if pps <= 0.026 {
        RulerAccuracy { major_secs: 10800.0, subdivisions: 6 }
    } else if pps <= 0.04 {
        RulerAccuracy { major_secs: 7200.0, subdivisions: 10 }
    } else if pps <= 0.08 {
        RulerAccuracy { major_secs: 3600.0, subdivisions: 10 }
    } else if pps <= 0.16 {
        RulerAccuracy { major_secs: 1800.0, subdivisions: 10 }
    } else if pps <= 0.5 {
        RulerAccuracy { major_secs: 600.0, subdivisions: 10 }
    } else if pps <= 1.0 {
        RulerAccuracy { major_secs: 300.0, subdivisions: 10 }
    } else if pps <= 1.6 {
        RulerAccuracy { major_secs: 180.0, subdivisions: 6 }
    } else if pps <= 2.5 {
        RulerAccuracy { major_secs: 120.0, subdivisions: 10 }
    } else if pps <= 5.0 {
        RulerAccuracy { major_secs: 60.0, subdivisions: 10 }
    } else if pps <= 10.0 {
        RulerAccuracy { major_secs: 30.0, subdivisions: 10 }
    } else if pps <= 30.0 {
        RulerAccuracy { major_secs: 10.0, subdivisions: 10 }
    } else if pps <= 60.0 {
        RulerAccuracy { major_secs: 5.0, subdivisions: 10 }
    } else if pps <= 100.0 {
        RulerAccuracy { major_secs: 3.0, subdivisions: 6 }
    } else if pps <= 150.0 {
        RulerAccuracy { major_secs: 2.0, subdivisions: 10 }
    } else if pps <= RULER_PIXEL_SIZE_1S {
        RulerAccuracy { major_secs: 1.0, subdivisions: 10 }
    } else if pps <= 600.0 {
        RulerAccuracy { major_secs: 15.0 / f, subdivisions: 5 }
    } else if pps <= 800.0 {
        RulerAccuracy { major_secs: 10.0 / f, subdivisions: 10 }
    } else if pps <= 1000.0 {
        RulerAccuracy { major_secs: 5.0 / f, subdivisions: 5 }
    } else if pps <= 1300.0 {
        RulerAccuracy { major_secs: 3.0 / f, subdivisions: 3 }
    } else {
        RulerAccuracy { major_secs: 2.0 / f, subdivisions: 2 }
    }
}

/// Computes CapCut 9.9's single-frame highlight rectangle (`MainTimeLine.qml` L1788–1795) beside
/// the playhead when `px_per_sec > RULER_PIXEL_SIZE_1S` (`300.0 px/s`).
fn compute_playhead_frame_highlight_rect(
    playhead_x: f32,
    ruler_top: f32,
    px_per_sec: f32,
    fps: f32,
    ruler_clip: Rect,
) -> Option<Rect> {
    if px_per_sec <= RULER_PIXEL_SIZE_1S {
        return None;
    }
    let frame_w = (px_per_sec / fps.clamp(1.0, 240.0)).round().max(2.0);
    let raw = Rect::from_min_size(
        Pos2::new(playhead_x.round(), ruler_top.round()),
        Vec2::new(frame_w, RULER_HEIGHT_EXPANDED),
    );
    let clipped = raw.intersect(ruler_clip);
    clipped.is_positive().then_some(clipped)
}

/// Formats a CapCut ruler label (`00:00`, `00:10`, `01:30`, `1:00:00`, or unpadded sub-second
/// `5f`, `10f`, `15f`, `20f` matching `VECreator.dll` `0x18265a820`–`0x18265a99f`).
fn format_ruler_label(secs: f64, major_secs: f32, fps: f32) -> String {
    let s = secs.max(0.0);
    let f = f64::from(fps.clamp(1.0, 240.0)).round() as u64;
    if major_secs < 0.99 && f > 0 {
        let total_frames = (s * (f as f64)).round() as u64;
        let rem_frames = total_frames % f;
        if rem_frames != 0 {
            return format!("{rem_frames}f");
        }
        let whole_secs = total_frames / f;
        let (h, m, sec) = (whole_secs / 3600, (whole_secs % 3600) / 60, whole_secs % 60);
        return if h > 0 {
            format!("{h}:{m:02}:{sec:02}")
        } else {
            format!("{m:02}:{sec:02}")
        };
    }
    let total = s.round() as u64;
    let (h, m, sec) = (total / 3600, (total % 3600) / 60, total % 60);
    if h > 0 {
        format!("{h}:{m:02}:{sec:02}")
    } else {
        format!("{m:02}:{sec:02}")
    }
}

/// Paints CapCut 9.9's `VECTimelineRuler` (`0x18294A180`–`0x18294A480` 2-pass algorithm):
/// - Pass 1: all vertical ticks across visible span (`1px × 11px` `#6D6D6D` major every `subdivisions`,
///   `1px × 6px` `#404040` minor in between, top-aligned at `tb_rect.max.y + 3.0`).
/// - Pass 2: `OverlineRegular10` (`10px Regular`, `#6C6C6C`) timecode labels at `(major_x + 4.0, tick_top + 5.5)`.
#[allow(clippy::too_many_arguments)]
fn paint_timeline_ruler(
    ui: &mut egui::Ui,
    canvas: &TimelineCanvasLayout,
    panel_rect: Rect,
    tb_rect: Rect,
    origin_x: f32,
    px_per_sec: f32,
    fps: f32,
    markers: &[(f64, u8)],
    cleartype_text: &mut ClearTypeTextCache,
) {
    let top = tb_rect.max.y.round();
    let tick_top = top + RULER_TOP_MARGIN;
    let x_max = panel_rect.max.x - 4.0;
    let clip = Rect::from_min_max(
        Pos2::new(canvas.header_divider.max.x, top),
        Pos2::new(x_max, top + RULER_HEIGHT_EXPANDED),
    );
    let acc = select_ruler_accuracy(px_per_sec, fps);
    let major_px = acc.major_secs * px_per_sec;
    let minor_px = major_px / (acc.subdivisions as f32);
    if minor_px <= 0.5 {
        return;
    }
    let panel_bg = rgb(EditorPalette::PANEL_BG);
    let first_minor = ((clip.min.x - origin_x) / minor_px).floor().max(0.0) as u32;
    let first_major = ((clip.min.x - origin_x) / major_px)
        .floor()
        .max(0.0) as u32;
    let start_major = first_major.saturating_sub(1);

    ui.scope_builder(egui::UiBuilder::new().max_rect(clip), |ui| {
        ui.set_clip_rect(clip);

        // Pass 1 (`0x18294A2B2`): draw all major + minor ticks top-aligned at `tick_top`.
        let mut minor_idx = first_minor;
        let mut count = 0_u32;
        while count < 1000 {
            let x = (origin_x + (minor_idx as f32) * minor_px).round();
            if x > x_max {
                break;
            }
            if x >= clip.min.x {
                let is_major = (minor_idx % acc.subdivisions) == 0;
                let (h, col) = if is_major {
                    (RULER_LONG_TICK_H, RULER_LONG_TICK_COLOR)
                } else {
                    (RULER_SHORT_TICK_H, RULER_SHORT_TICK_COLOR)
                };
                ui.painter().rect_filled(
                    Rect::from_min_size(Pos2::new(x, tick_top), Vec2::new(1.0, h)),
                    CornerRadius::ZERO,
                    col,
                );
            }
            minor_idx += 1;
            count += 1;
        }

        // Pass 2 (`0x18294A3A0`): draw `OverlineRegular10` timecode labels on top of ticks.
        let mut major_idx = start_major;
        let mut label_count = 0_u32;
        while label_count < 1000 {
            let text_x = (origin_x + (major_idx as f32) * major_px).round() + RULER_TEXT_OFFSET_X;
            if text_x > x_max {
                break;
            }
            let secs = f64::from(major_idx) * f64::from(acc.major_secs);
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(text_x, tick_top + RULER_TEXT_CENTER_Y_OFF),
                &format_ruler_label(secs, acc.major_secs, fps),
                RULER_TEXT_SIZE,
                CtWeight::Regular,
                RULER_TEXT_COLOR,
                panel_bg,
            );
            major_idx += 1;
            label_count += 1;
        }

        // Pass 3: Paint Timeline ruler markers placed via `M` / `Alt+M`.
        const MARKER_PALETTE: [Color32; 6] = [
            Color32::from_rgb(0x00, 0xC1, 0xCD),
            Color32::from_rgb(0xF5, 0xA6, 0x23),
            Color32::from_rgb(0xFF, 0x5A, 0x5F),
            Color32::from_rgb(0x34, 0xC7, 0x59),
            Color32::from_rgb(0xAF, 0x52, 0xDE),
            Color32::from_rgb(0x5A, 0xC8, 0xFA),
        ];
        for &(mt, color_idx) in markers {
            let mx = (origin_x + (mt as f32) * px_per_sec).round();
            if mx < clip.min.x - 6.0 || mx > x_max + 6.0 {
                continue;
            }
            let col = MARKER_PALETTE[(color_idx as usize) % MARKER_PALETTE.len()];
            let my = top + RULER_HEIGHT_EXPANDED - 9.0;
            ui.painter().add(Shape::convex_polygon(
                vec![
                    Pos2::new(mx - 4.0, my),
                    Pos2::new(mx + 4.0, my),
                    Pos2::new(mx + 4.0, my + 5.0),
                    Pos2::new(mx, my + 9.0),
                    Pos2::new(mx - 4.0, my + 5.0),
                ],
                col,
                Stroke::NONE,
            ));
        }
    });
}

/// CapCut 10.0 `MainTimeLine.qml` (`autoScrollMargin: 20`, L28/43-53/67-138) + `VECreator.dll`
/// `MainTimeLineConfig` (`0x182b2c6a8–0x182b2c6bd`: `scrolTimeInterval = 20ms`,
/// `scrolHorizontalStep = 60px`, `scrolVerticalStep = 4px`) edge auto-scroll constants.
const TIMELINE_AUTO_SCROLL_MARGIN: f32 = 20.0;
const TIMELINE_AUTO_SCROLL_INTERVAL_SECS: f32 = 0.020;
const TIMELINE_AUTO_SCROLL_H_STEP: f32 = 60.0;
const TIMELINE_AUTO_SCROLL_V_STEP: f32 = 4.0;
const TIMELINE_AUTO_SCROLL_INIT_FACTOR: f32 = 0.2;
const TIMELINE_AUTO_SCROLL_ACCEL_DELAY_SECS: f64 = 0.5;
const TIMELINE_AUTO_SCROLL_ACCEL_RATE: f32 = 0.1;
/// Overshoot boost matching live CapCut 10.0 (`media_1797117694516_9c5a6497.mp4` `frame_018..034`)
/// when the pointer is dragged past the left/right edges of the timeline viewport.
const TIMELINE_AUTO_SCROLL_OVERSHOOT_FACTOR: f32 = 0.55;

/// Computes one frame's CapCut edge auto-scroll step `(new_scroll_x, new_scroll_y, new_start_time, moved)`
/// for playhead scrubbing (`cursorScrollTimer`), clip dragging (`dragScrollTimer`), media drag-over
/// (`dropScrollTimer`), and edge trimming (`cutScrollTimer`).
#[allow(clippy::too_many_arguments)]
fn step_timeline_edge_auto_scroll(
    pointer: Pos2,
    vp_rect: Rect,
    scroll_x: f32,
    max_scroll_x: f32,
    scroll_y: f32,
    max_scroll_y: f32,
    allow_vertical: bool,
    auto_scroll_start: Option<f64>,
    now: f64,
    dt_secs: f32,
) -> (f32, f32, Option<f64>, bool) {
    let dir_x: i32 = if max_scroll_x > 0.5
        && pointer.x > vp_rect.max.x - TIMELINE_AUTO_SCROLL_MARGIN
        && scroll_x < max_scroll_x
    {
        1
    } else if max_scroll_x > 0.5
        && pointer.x < vp_rect.min.x + TIMELINE_AUTO_SCROLL_MARGIN
        && scroll_x > 0.0
    {
        -1
    } else {
        0
    };

    let dir_y: i32 = if allow_vertical
        && max_scroll_y > 0.5
        && pointer.y > vp_rect.max.y - TIMELINE_AUTO_SCROLL_MARGIN
        && scroll_y < max_scroll_y
    {
        1
    } else if allow_vertical
        && max_scroll_y > 0.5
        && pointer.y < vp_rect.min.y + TIMELINE_AUTO_SCROLL_MARGIN
        && scroll_y > 0.0
    {
        -1
    } else {
        0
    };

    if dir_x == 0 && dir_y == 0 {
        return (scroll_x, scroll_y, None, false);
    }

    let start = auto_scroll_start.unwrap_or(now);
    let elapsed = (now - start).max(0.0);
    let ticks = dt_secs.clamp(1.0 / 240.0, 0.05) / TIMELINE_AUTO_SCROLL_INTERVAL_SECS;

    let mut next_x = scroll_x;
    if dir_x != 0 {
        let init_h = TIMELINE_AUTO_SCROLL_H_STEP * TIMELINE_AUTO_SCROLL_INIT_FACTOR;
        let mut step_h = if elapsed > TIMELINE_AUTO_SCROLL_ACCEL_DELAY_SECS {
            (init_h
                + (elapsed / TIMELINE_AUTO_SCROLL_ACCEL_DELAY_SECS) as f32
                    * TIMELINE_AUTO_SCROLL_ACCEL_RATE
                    * TIMELINE_AUTO_SCROLL_H_STEP)
                .min(TIMELINE_AUTO_SCROLL_H_STEP)
        } else {
            init_h
        };
        let overshoot = if dir_x > 0 {
            (pointer.x - vp_rect.max.x).max(0.0)
        } else {
            (vp_rect.min.x - pointer.x).max(0.0)
        };
        step_h += overshoot * TIMELINE_AUTO_SCROLL_OVERSHOOT_FACTOR;
        next_x = (scroll_x + (dir_x as f32) * step_h * ticks).clamp(0.0, max_scroll_x);
    }

    let mut next_y = scroll_y;
    if dir_y != 0 {
        let init_v = TIMELINE_AUTO_SCROLL_V_STEP * TIMELINE_AUTO_SCROLL_INIT_FACTOR;
        let step_v = if elapsed > TIMELINE_AUTO_SCROLL_ACCEL_DELAY_SECS {
            (init_v
                + (elapsed / TIMELINE_AUTO_SCROLL_ACCEL_DELAY_SECS) as f32
                    * TIMELINE_AUTO_SCROLL_ACCEL_RATE
                    * TIMELINE_AUTO_SCROLL_V_STEP)
                .min(TIMELINE_AUTO_SCROLL_V_STEP)
        } else {
            init_v
        };
        next_y = (scroll_y + (dir_y as f32) * step_v * ticks).clamp(0.0, max_scroll_y);
    }

    let moved = (next_x - scroll_x).abs() > 1e-4 || (next_y - scroll_y).abs() > 1e-4;
    let next_start = if moved { Some(start) } else { None };
    (next_x, next_y, next_start, moved)
}

/// CapCut 9.9 `VECTimelineCursor::paint` (`0x1829ca774–0x1829ca8cb`):
/// draws an antialiased `round(dpr)/dpr` white vertical line centered on integer `x = 7`
/// (`drawLine(7, 14, 7, height)`), straddling 2 adjacent physical pixels at ~47% alpha (`alpha = 120`,
/// compositing on `#262626` to RGB `133..147`).
const PLAYHEAD_STEM_COLOR: Color32 = Color32::from_rgba_premultiplied(120, 120, 120, 120);

fn compute_playhead_stem_rect(x: f32, top_y: f32, bottom_y: f32, ppp: f32) -> Rect {
    let half_w = 1.0 / ppp.clamp(1.0, 4.0);
    Rect::from_min_max(Pos2::new(x - half_w, top_y), Pos2::new(x + half_w, bottom_y))
}

#[derive(Debug, Clone, Copy, PartialEq)]
struct PlayheadScrubStep {
    scrubbing: bool,
    last_x: Option<f32>,
    seek_to_x: Option<f32>,
}

/// Pure state machine matching CapCut 9.9 `MainTimeLine.qml` (`cursor.pressed`, `headerMouseArea`,
/// `cursorMouseArea`, `timelineRulerMouseArea`) for both primary and secondary mouse buttons.
#[allow(clippy::too_many_arguments)]
fn resolve_playhead_scrub_step(
    was_scrubbing: bool,
    prev_last_x: Option<f32>,
    any_pressed: bool,
    any_down: bool,
    pointer_x: Option<f32>,
    in_head: bool,
    in_stem: bool,
    in_ruler: bool,
    blocked: bool,
) -> PlayheadScrubStep {
    if was_scrubbing {
        if !any_down {
            return PlayheadScrubStep {
                scrubbing: false,
                last_x: None,
                seek_to_x: None,
            };
        }
        if let Some(px) = pointer_x {
            let moved = prev_last_x.is_none_or(|lx| (px - lx).abs() >= 0.5);
            return PlayheadScrubStep {
                scrubbing: true,
                last_x: if moved { Some(px) } else { prev_last_x },
                seek_to_x: if moved { Some(px) } else { None },
            };
        }
        return PlayheadScrubStep {
            scrubbing: true,
            last_x: prev_last_x,
            seek_to_x: None,
        };
    }

    if any_pressed && !blocked {
        if let Some(px) = pointer_x {
            if in_head || in_stem || in_ruler {
                return PlayheadScrubStep {
                    scrubbing: true,
                    last_x: Some(px),
                    seek_to_x: if in_ruler && !in_head { Some(px) } else { None },
                };
            }
        }
    }

    PlayheadScrubStep {
        scrubbing: false,
        last_x: None,
        seek_to_x: None,
    }
}

/// Pure hover-cursor state machine matching CapCut 10.0 `MainTimeLine.qml` (`headerMouseArea`
/// L1907-1913 & `cursorMouseArea` L1948-1972): Qt Quick only calls `setHoverCursor` from
/// `onPositionChanged` when the mouse pointer moves (or while dragging the playhead). A moving
/// playhead gliding under a stationary arrow cursor during playback therefore keeps the default
/// arrow, whereas moving the mouse onto the playhead immediately switches to `<|>`.
#[must_use]
fn resolve_playhead_hover_cursor(
    was_active: bool,
    raw_hovered: bool,
    playhead_pressed: bool,
    pointer_in_canvas_x: bool,
    fold_hovered: bool,
    pointer_moved: bool,
) -> bool {
    if fold_hovered {
        return false;
    }
    if playhead_pressed {
        return pointer_in_canvas_x;
    }
    if !raw_hovered {
        return false;
    }
    was_active || pointer_moved
}

/// Moves the Timeline playhead to pointer `x`, switching the Player to `Player-Timeline 01`.
/// Applies CapCut `MainTimeLineCursorModelImpl::xToAdsorbedTime` (`6.0px` magnetic snap to clip
/// start/end edges & `00:00` when `Auto snapping` is ON), falling back to discrete frame ticks
/// when zoomed into CapCut frame view (`px_per_sec > RULER_PIXEL_SIZE_1S`).
fn scrub_timeline_playhead(
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    origin_x: f32,
    px_per_sec: f32,
    x: f32,
    ctx: &egui::Context,
) {
    let total = state.timeline_duration_secs();
    let raw_t = (f64::from((x - origin_x) / px_per_sec.max(0.01))).clamp(0.0, total);
    let snapped_opt = snap_playhead_secs(raw_t, px_per_sec, state);
    ui_state.playhead_adsorbed = snapped_opt.is_some();
    let t = if let Some(snapped) = snapped_opt {
        snapped.clamp(0.0, total)
    } else if px_per_sec > RULER_PIXEL_SIZE_1S {
        let fps = f64::from(active_timeline_fps(state));
        ((raw_t * fps).round() / fps).clamp(0.0, total)
    } else {
        raw_t
    };
    state.timeline_playhead_secs = t;
    if state.has_media_selection() {
        let was_previewing = state.selected_media_id.is_some();
        state.clear_media_selection();
        if was_previewing {
            ui_state.reset_player_cache();
        }
    }
    state.is_playing = false;
    ui_state.stop_playback();
    ui_state.scrub_cache.set_playback_active(false);
    ui_state.timeline_seek_dirty = true;
    ctx.request_repaint();
}

/// Live Editor keyboard shortcut dispatcher reading `ui_state.shortcuts_state` dynamically
/// (matching CapCut 10.0 `EditorShortCut.qml` / `CommandMgr.onShortCut`).
fn dispatch_editor_shortcuts(
    ui: &egui::Ui,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
) {
    let now = ui.input(|i| i.time);
    let sc = ui_state.shortcuts_state.clone();
    let pressed = |id: &str| ui.input(|i| sc.matches_pressed(i, id));

    // --- Play / Pause & J/K/L Shuttle ---
    if pressed("pl_play_pause") {
        ui_state.shuttle_speed = 0.0;
        if state.selected_media().is_some() {
            toggle_media_preview_playback(state, ui_state, ui.ctx());
        } else if !state.timeline_clips.is_empty() {
            toggle_timeline_playback(state, ui_state, ui.ctx());
        }
        return;
    }
    if pressed("tl_shuttle_stop") {
        ui_state.shuttle_speed = 0.0;
        if state.is_playing {
            state.is_playing = false;
            ui_state.stop_playback();
        }
        return;
    }
    if pressed("tl_shuttle_right") && !state.timeline_clips.is_empty() {
        state.clear_media_selection();
        let next_speed: f32 = if state.is_playing && ui_state.shuttle_speed == 0.0 {
            2.0
        } else if ui_state.shuttle_speed <= 0.0 {
            1.0
        } else if ui_state.shuttle_speed < 2.0 {
            2.0
        } else {
            4.0
        };
        if (next_speed - 1.0).abs() < 0.01 {
            ui_state.shuttle_speed = 0.0;
            if !state.is_playing {
                toggle_timeline_playback(state, ui_state, ui.ctx());
            }
        } else {
            if state.is_playing {
                state.is_playing = false;
                ui_state.stop_playback();
            }
            ui_state.shuttle_speed = next_speed;
            ui_state.show_toast(format!("Shuttle {next_speed:.0}x"), now);
            ui.ctx().request_repaint();
        }
        return;
    }
    if pressed("tl_shuttle_left") && !state.timeline_clips.is_empty() {
        state.clear_media_selection();
        if state.is_playing {
            state.is_playing = false;
            ui_state.stop_playback();
        }
        let next_speed = if ui_state.shuttle_speed >= 0.0 {
            -1.0
        } else if ui_state.shuttle_speed > -2.0 {
            -2.0
        } else {
            -4.0
        };
        ui_state.shuttle_speed = next_speed;
        ui_state.show_toast(format!("Shuttle {next_speed:.0}x"), now);
        ui.ctx().request_repaint();
        return;
    }

    // --- Timeline Select Modes (`A`, `B`, `[`, `]`) ---
    if pressed("tl_select_mode") {
        set_timeline_select_tool(state, TimelineSelectTool::Select);
    } else if pressed("tl_split_mode") {
        set_timeline_select_tool(state, TimelineSelectTool::Split);
    } else if pressed("tl_select_leftward") {
        set_timeline_select_tool(state, TimelineSelectTool::SelectLeftward);
    } else if pressed("tl_select_rightward") {
        set_timeline_select_tool(state, TimelineSelectTool::SelectRightward);
    }

    // --- Timeline Toolbar Switches (`P`, `N`, `~`, `S`) ---
    if pressed("tl_main_magnet") {
        handle_toggle_main_track_magnet(state, ui_state, now);
    }
    if pressed("tl_auto_snapping") {
        state.timeline.auto_snapping = !state.timeline.auto_snapping;
    }
    if pressed("tl_linkage") {
        state.timeline.linkage = !state.timeline.linkage;
    }
    if pressed("tl_preview_axis") {
        handle_toggle_preview_axis(state, ui_state, now);
    }

    // --- Fullscreen & Basic App Actions (`Ctrl+I`, `Tab`, `Ctrl+Shift+F`, `Ctrl+F`, `Esc`) ---
    if pressed("ba_import_media") {
        let tx = ui_state.media_import_sender();
        let existing_keys = state.imported_media_path_keys();
        media_import::open_media_file_dialog_async(tx, ui.ctx().clone(), existing_keys);
        return;
    }
    if pressed("ba_switch_panel") {
        let cur_idx = MediaMainTab::ALL
            .iter()
            .position(|&t| t == state.active_media_tab)
            .unwrap_or(0);
        state.active_media_tab = MediaMainTab::ALL[(cur_idx + 1) % MediaMainTab::ALL.len()];
        return;
    }
    if pressed("pl_fullscreen") {
        if ui_state.player_fullscreen_active {
            exit_player_fullscreen(ui, ui_state);
        } else if state.selected_media().is_some() || !state.timeline_clips.is_empty() {
            enter_player_fullscreen(ui, ui_state);
        }
        return;
    }
    if pressed("ba_full_screen") {
        if ui_state.player_fullscreen_active {
            exit_player_fullscreen(ui, ui_state);
        } else {
            ui_state.fullscreen_active = !ui_state.fullscreen_active;
            ui.send_viewport_cmd(ViewportCommand::Fullscreen(ui_state.fullscreen_active));
        }
        return;
    }
    if pressed("pl_zoom_in") {
        ui_state.player_zoom.step(PlayerZoomPct::BUTTON_STEP);
        ui_state.show_toast(format!("Zoom {:.0}%", ui_state.player_zoom.get()), now);
        return;
    }
    if pressed("pl_zoom_out") {
        ui_state.player_zoom.step(-PlayerZoomPct::BUTTON_STEP);
        if ui_state.player_zoom.factor() <= 1.0 {
            ui_state.player_pan_norm = Vec2::ZERO;
        }
        ui_state.show_toast(format!("Zoom {:.0}%", ui_state.player_zoom.get()), now);
        return;
    }
    if pressed("pl_zoom_fit") {
        ui_state.player_zoom.reset();
        ui_state.player_pan_norm = Vec2::ZERO;
        ui_state.show_toast("Zoom 100%", now);
        return;
    }
    if pressed("ba_exit_full_screen") {
        if ui_state.player_fullscreen_active {
            exit_player_fullscreen(ui, ui_state);
            return;
        }
        if ui_state.fullscreen_active {
            ui_state.fullscreen_active = false;
            ui.send_viewport_cmd(ViewportCommand::Fullscreen(false));
            return;
        }
    }

    // --- Timeline Frame / Cut / Marker Navigation & Selection ---
    let fps = f64::from(active_timeline_fps(state)).max(1.0);
    let total = state.timeline_duration_secs();
    let mut jump_to: Option<f64> = None;
    if !state.timeline_clips.is_empty() {
        if pressed("tl_prev_frame") {
            jump_to = Some((state.timeline_playhead_secs - 1.0 / fps).max(0.0));
        } else if pressed("tl_next_frame") {
            jump_to = Some((state.timeline_playhead_secs + 1.0 / fps).min(total));
        } else if pressed("tl_step_fwd_many") {
            jump_to = Some((state.timeline_playhead_secs - 5.0 / fps).max(0.0));
        } else if pressed("tl_step_back_many") {
            jump_to = Some((state.timeline_playhead_secs + 5.0 / fps).min(total));
        } else if pressed("tl_first_frame") {
            jump_to = Some(0.0);
            ui_state.timeline_scroll_x = 0.0;
        } else if pressed("tl_last_frame") {
            jump_to = Some(total);
        } else if pressed("tl_last_cut") {
            if let Some(t) = state.prev_cut_point_before(state.timeline_playhead_secs) {
                jump_to = Some(t);
            }
        } else if pressed("tl_next_cut") {
            if let Some(t) = state.next_cut_point_after(state.timeline_playhead_secs) {
                jump_to = Some(t);
            }
        } else if pressed("tl_next_marker") {
            if let Some(t) = state.next_marker_after(state.timeline_playhead_secs) {
                jump_to = Some(t);
            }
        } else if pressed("tl_prev_marker") {
            if let Some(t) = state.prev_marker_before(state.timeline_playhead_secs) {
                jump_to = Some(t);
            }
        }
    }
    if let Some(t) = jump_to {
        state.clear_media_selection();
        ui_state.shuttle_speed = 0.0;
        if state.is_playing {
            state.is_playing = false;
            ui_state.stop_playback();
        }
        state.timeline_playhead_secs = t.clamp(0.0, total);
        ui_state.timeline_seek_dirty = true;
        ui.ctx().request_repaint();
    }

    if pressed("tl_add_marker_color") {
        state.add_timeline_marker(true);
        ui_state.show_toast("Marker added with new color", now);
    } else if pressed("tl_add_marker") {
        state.add_timeline_marker(false);
        ui_state.show_toast("Marker added at playhead", now);
    }

    if pressed("tl_select_by_clip") {
        state.select_clips_at_playhead();
    } else if pressed("tl_deselect") {
        state.clear_timeline_selection();
        state.clear_media_selection();
    }

    if pressed("tl_speed_panel") || pressed("tl_curve_speed") {
        if state.selected_timeline_clip().is_some() {
            state.video_inspector_tab = VideoInspectorTab::Speed;
        }
    }

    // --- Clipboard (`Ctrl+C`, `Ctrl+X`, `Ctrl+V`) ---
    if pressed("ba_copy") {
        let sel = state.selected_timeline_clip_ids_effective();
        if !sel.is_empty() {
            ui_state.clipboard_clips = state
                .timeline_clips
                .iter()
                .filter(|c| sel.contains(&c.id))
                .cloned()
                .collect();
            ui_state.show_toast(
                if ui_state.clipboard_clips.len() == 1 {
                    "Clip copied"
                } else {
                    "Clips copied"
                },
                now,
            );
        }
    }

    // --- Undoable Timeline Edits (`C`, `Ctrl+Shift+B`, `Q`, `W`, `V`, `Ctrl+.`/`Ctrl+,`, `D`/`Del`, `Ctrl+Z`, `Ctrl+Shift+Z`, `Ctrl+X`, `Ctrl+V`) ---
    let mut edited = false;
    let mut audio_gain_changed = false;

    if pressed("ba_cut") {
        let sel = state.selected_timeline_clip_ids_effective();
        let unlocked: Vec<TimelineClip> = state
            .timeline_clips
            .iter()
            .filter(|c| sel.contains(&c.id) && !state.is_track_locked(c.track_index))
            .cloned()
            .collect();
        if !unlocked.is_empty() {
            ui_state.clipboard_clips = unlocked;
            edited |= state.delete_selected_timeline_clip();
        }
    } else if pressed("ba_paste") && !ui_state.clipboard_clips.is_empty() {
        let pasted = state.paste_timeline_clips_at_playhead(&ui_state.clipboard_clips);
        edited |= !pasted.is_empty();
    }

    if pressed("tl_split_all") {
        edited |= state.split_all_timeline_at_playhead();
    } else if pressed("tl_split") {
        edited |= state.split_timeline_at_playhead();
    }

    if pressed("tl_delete_left") {
        edited |= state.delete_left_of_playhead();
    } else if pressed("tl_delete_right") {
        edited |= state.delete_right_of_playhead();
    }

    if pressed("tl_activate_clip") && state.toggle_activate_selected_clips() {
        edited = true;
        audio_gain_changed = true;
    }

    if pressed("tl_vol_up") && state.adjust_selected_clips_volume_db(0.1) {
        audio_gain_changed = true;
        if let Some(c) = state.selected_timeline_clip() {
            ui_state.show_toast(format!("Volume {:+.1} dB", c.volume_db), now);
        }
    } else if pressed("tl_vol_down") && state.adjust_selected_clips_volume_db(-0.1) {
        audio_gain_changed = true;
        if let Some(c) = state.selected_timeline_clip() {
            ui_state.show_toast(format!("Volume {:+.1} dB", c.volume_db), now);
        }
    }

    let active_bindings = &sc.active_map().bindings;
    let has_del_binding = active_bindings
        .iter()
        .any(|(_, ks)| ks.len() == 1 && ks[0] == "Del");
    let has_bs_binding = active_bindings
        .iter()
        .any(|(_, ks)| ks.len() == 1 && ks[0] == "Backspace");
    let std_del_fallback = !sc.binding_for("ba_delete").is_empty()
        && ui.input(|i| {
            !i.modifiers.any()
                && ((!has_del_binding && i.key_pressed(egui::Key::Delete))
                    || (!has_bs_binding && i.key_pressed(egui::Key::Backspace)))
        });
    if (pressed("ba_delete") || std_del_fallback)
        && !state.selected_timeline_clip_ids_effective().is_empty()
    {
        edited |= state.delete_selected_timeline_clip();
    }

    if pressed("ba_reset") {
        edited |= state.redo_timeline();
    } else if pressed("ba_undo") {
        edited |= state.undo_timeline();
    }

    if audio_gain_changed {
        sync_track_live_audio(state, ui_state);
    }
    if edited {
        ui_state.shuttle_speed = 0.0;
        ui_state.reset_player_cache();
    }
}

/// Applies a clip's `Transform` (`Scale`, `Position X/Y`) to the fitted Player frame rect.
fn apply_video_transform_rect(base: Rect, src_w: f32, tf: &VideoTransform) -> Rect {
    let sx = tf.scale_x / 100.0;
    let sy = if tf.uniform_scale { sx } else { tf.scale_y / 100.0 };
    let unit = base.width() / src_w.max(1.0);
    let center = base.center() + Vec2::new(tf.pos_x * unit, -tf.pos_y * unit);
    Rect::from_center_size(center, Vec2::new(base.width() * sx, base.height() * sy))
}

/// Accumulated per-frame clip interactions shared across the overlay and main-track Z-passes.
#[derive(Default)]
struct TimelineClipPassOut {
    clicked_clip: Option<u64>,
    over_any_clip: bool,
    trim_delta: Option<(u64, bool, f64, bool, bool)>,
    volume_update: Option<(u64, f32, bool, bool)>,
    volume_tooltip: Option<(Pos2, String)>,
    started_body_drag: Option<TimelineClipDragState>,
    selected_borders: Vec<(Rect, Rect)>,
}

/// CapCut 10.0 `MainTimeLine.qml` L606 (`multiSelectMoveThreshold: 4` on Win/macOS) &
/// `ScalableSelectBox` measured pixel-exact from live CapCut recording (`Transparency_White_008`
/// fill `#3A3A3A` over `#282828` + `1px` `Transparency_White_012` `#424242` border, sharp corners).
const TIMELINE_MARQUEE_THRESHOLD_PX: f32 = 4.0;
const TIMELINE_MARQUEE_FILL_COLOR: Color32 = Color32::from_rgba_premultiplied(21, 21, 21, 21);
const TIMELINE_MARQUEE_BORDER_COLOR: Color32 = Color32::from_rgba_premultiplied(31, 31, 31, 31);

/// Resolves the live CapCut marquee box rectangle (`MainTimeLine.qml` L755-765 `selectMouseChanged`):
/// requires `|dx| >= 4px && |dy| >= 4px` to activate, then tracks `[anchor .. current]` seamlessly.
#[must_use]
fn resolve_timeline_marquee_rect(anchor: Pos2, current: Pos2, was_active: bool) -> Option<Rect> {
    let w = (current.x - anchor.x).abs();
    let h = (current.y - anchor.y).abs();
    if !was_active && (w < TIMELINE_MARQUEE_THRESHOLD_PX || h < TIMELINE_MARQUEE_THRESHOLD_PX) {
        return None;
    }
    Some(Rect::from_two_pos(anchor, current))
}

/// Collects all clip IDs whose visible clipped rect intersects `marquee_rect` (preserving
/// `base_selection` when `additive` / `Ctrl` is held, matching `MainTimeLine.qml` L686 & L766).
#[must_use]
fn collect_marquee_hit_clip_ids(
    marquee_rect: Rect,
    visible_clips: &[(u64, Rect)],
    additive: bool,
    base_selection: &[u64],
) -> Vec<u64> {
    let mut hits: Vec<u64> = if additive {
        base_selection.to_vec()
    } else {
        Vec::new()
    };
    for &(clip_id, vis_rect) in visible_clips {
        if vis_rect.is_positive() && vis_rect.intersects(marquee_rect) && !hits.contains(&clip_id) {
            hits.push(clip_id);
        }
    }
    hits
}

/// CapCut 10.0 `MainTimeLineSegment.qml` L451 (`shadowBkg.anchors.rightMargin: root.width > 2 ? 1 : 0`)
/// + `MainTimeLineSegmentVideo.qml` L1453–1454 (`frameContent.anchors.{left,right}Margin: 1`):
/// produces the crisp `1px` dark track-lane seam + rounded corner notch + `1px` `#004D52` filmstrip
/// side borders between contiguous clips at every zoom level.
const TIMELINE_CLIP_SEAM_RIGHT_MARGIN: f32 = 1.0;
const TIMELINE_CLIP_FRAME_SIDE_MARGIN: f32 = 1.0;

/// Computes CapCut's exact `shadowBkg` visual rectangle for a Timeline clip from its logical
/// `[start_secs, end_secs]` span, using endpoint rounding (`x0`, `x1`) so adjacent clips share
/// zero rounding drift and always leave CapCut's exact `1px` seam (`rightMargin: 1`).
fn compute_timeline_clip_rect(
    origin_x: f32,
    start_secs: f64,
    end_secs: f64,
    px_per_sec: f32,
    clip_min_y: f32,
    clip_band_h: f32,
) -> Rect {
    let x0 = (origin_x + (start_secs as f32) * px_per_sec).round();
    let x1 = (origin_x + (end_secs as f32) * px_per_sec).round().max(x0 + 4.0);
    let raw_w = x1 - x0;
    let vis_w = if raw_w > 2.0 {
        (raw_w - TIMELINE_CLIP_SEAM_RIGHT_MARGIN).max(1.0)
    } else {
        raw_w
    };
    Rect::from_min_size(Pos2::new(x0, clip_min_y), Vec2::new(vis_w, clip_band_h))
}

/// CapCut 10.0 `MainTimeLineSegment.qml` (L99, L1345–1589) + `MainTimeLineSegmentVideo.qml`
/// (L1110/L1116/L2676) + `VECreator.dll` `L-L.svg` (`0x958af90`), `R-L.svg` (`0x9591367`),
/// `L-S.svg` (`0x958cd1b`), `R-S.svg` (`0x955c037`), `L-XS.svg` (`0x958a253`) exact selection frame.
const TIMELINE_RANGE_SLIDER_W: f32 = 3.0;
const TIMELINE_RANGE_SLIDER_BAR_H: f32 = 1.0;
const TIMELINE_RANGE_SLIDER_RADIUS: u8 = 3;
const TIMELINE_RANGE_SLIDER_DOT_COLOR: Color32 = Color32::from_rgb(0xB2, 0xB2, 0xB2);

#[derive(Debug, Clone, Copy, PartialEq)]
struct TimelineSelectionBorderRects {
    left_handle: Rect,
    right_handle: Rect,
    top_bar: Rect,
    bottom_bar: Rect,
    dot_step: f32,
}

/// Computes CapCut's exact `rangeSliderLeft` / `rangeSliderRight` (`3px` outer rounded white caps
/// sitting at `[x - 3, x]` and `[x + w, x + w + 3]`) and `rangeSliderTop` / `rangeSliderBottom`
/// (`1px` flush horizontal white bars connecting them).
fn compute_timeline_selection_border_rects(clip_rect: Rect) -> TimelineSelectionBorderRects {
    let left_handle = Rect::from_min_size(
        Pos2::new(clip_rect.min.x - TIMELINE_RANGE_SLIDER_W, clip_rect.min.y),
        Vec2::new(TIMELINE_RANGE_SLIDER_W, clip_rect.height()),
    );
    let right_handle = Rect::from_min_size(
        Pos2::new(clip_rect.max.x, clip_rect.min.y),
        Vec2::new(TIMELINE_RANGE_SLIDER_W, clip_rect.height()),
    );
    let top_bar = Rect::from_min_size(
        clip_rect.min,
        Vec2::new(clip_rect.width(), TIMELINE_RANGE_SLIDER_BAR_H),
    );
    let bottom_bar = Rect::from_min_size(
        Pos2::new(clip_rect.min.x, clip_rect.max.y - TIMELINE_RANGE_SLIDER_BAR_H),
        Vec2::new(clip_rect.width(), TIMELINE_RANGE_SLIDER_BAR_H),
    );
    let dot_step = if clip_rect.height() < 26.0 { 1.5 } else { 2.0 };
    TimelineSelectionBorderRects {
        left_handle,
        right_handle,
        top_bar,
        bottom_bar,
        dot_step,
    }
}

/// Paints CapCut's exact selected-clip range-slider border (`L-L.svg` / `R-L.svg` + `1px` top/bottom
/// white lines + 5 vertical `#B2B2B2` center grip dots per handle).
fn paint_timeline_selection_border(ui: &egui::Ui, clip_rect: Rect) {
    let b = compute_timeline_selection_border_rects(clip_rect);
    let p = ui.painter();

    p.rect_filled(b.top_bar, CornerRadius::ZERO, Color32::WHITE);
    p.rect_filled(b.bottom_bar, CornerRadius::ZERO, Color32::WHITE);

    p.rect_filled(
        b.left_handle,
        CornerRadius {
            nw: TIMELINE_RANGE_SLIDER_RADIUS,
            sw: TIMELINE_RANGE_SLIDER_RADIUS,
            ne: 0,
            se: 0,
        },
        Color32::WHITE,
    );
    p.rect_filled(
        b.right_handle,
        CornerRadius {
            nw: 0,
            sw: 0,
            ne: TIMELINE_RANGE_SLIDER_RADIUS,
            se: TIMELINE_RANGE_SLIDER_RADIUS,
        },
        Color32::WHITE,
    );

    // 5 centered 1×1 `#B2B2B2` grip dots inside each 3px white cap (`L-L.svg` / `R-L.svg` / `L-S.svg`).
    if clip_rect.height() >= 14.0 {
        let cy = clip_rect.center().y;
        for handle in [b.left_handle, b.right_handle] {
            let cx = handle.min.x + 1.5;
            for k in -2..=2 {
                let dy = cy + (k as f32) * b.dot_step;
                let dot = Rect::from_center_size(Pos2::new(cx, dy), Vec2::splat(1.0));
                p.rect_filled(dot, CornerRadius::ZERO, TIMELINE_RANGE_SLIDER_DOT_COLOR);
            }
        }
    }
}

/// CapCut 10.0 REA Track Header & Track State overlay constants (`MainTimeLineTrack.qml` L50-78,
/// `TimeLineTrackHeader.qml` L155-338, `FusionUI.dll` `LVColor::Black1`/`Black0`/`White0A`):
/// - Hide track overlay (`z: 1000`): `LVColor.Black1` (`#1B1B1C`) at `opacity: 0.8` (`alpha = 204`),
///   `anchors.leftMargin: -4` (begins `4px` right of `Cover`, keeping `Cover` bright).
/// - Lock track overlay (`z: 2000`): tiled `horizontalStripes.png` (`6.0` logical px diagonal `\`
///   period), `height: parent.height - 4` centered in lane, `radius: 4`, `rightMargin: 12`.
/// - Header icon hover mask (`QUIButton`): `16×16` circle (`radius: 8`), `hoveredMaskColor: LVColor.White0A`
///   (`#14FAFAFA`), `activedMaskColor: LVColor.Black0` (`#070709`), tooltip `14px` below icon (`3 + 11`).
const TRACK_HIDE_LEFT_MARGIN: f32 = 4.0;
const TRACK_LOCK_STRIPE_PERIOD_LOGICAL: f32 = 6.0;
const TRACK_LOCK_STRIPE_RIGHT_MARGIN: f32 = 12.0;
const TRACK_HEADER_HOVER_CIRCLE_RADIUS: f32 = 8.0;
const TRACK_HEADER_TIP_ANCHOR_Y_OFFSET: f32 = 3.0;

#[inline]
fn track_hide_overlay_color() -> Color32 {
    Color32::from_rgba_unmultiplied(0x1B, 0x1B, 0x1C, 204)
}

#[inline]
fn track_header_hover_mask_color() -> Color32 {
    Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x14)
}

#[inline]
fn track_header_active_mask_color() -> Color32 {
    Color32::from_rgb(0x07, 0x07, 0x09)
}

/// Resolves exact CapCut 10.0 `TimeLineTrackHeader.qml` tooltip copy for Track Header buttons
/// (`1 = Lock`, `2 = Hide`, `3 = Mute`, `4 = Track settings`), suppressing Mute tooltips while
/// the track is Hidden (`TimeLineTrackHeader.qml` L188-198) and suppressing all tooltips when
/// the `Track settings` menu is open.
fn resolve_track_header_button_tooltip(
    code: u8,
    locked: bool,
    hidden: bool,
    muted: bool,
    menu_open: bool,
) -> Option<&'static str> {
    if menu_open {
        return None;
    }
    match code {
        1 => Some(if locked { "Unlock track" } else { "Lock track" }),
        2 => Some(if hidden { "Show track" } else { "Hide track" }),
        3 => (!hidden).then_some(if muted { "Unmute track" } else { "Mute track" }),
        4 => Some("Track settings"),
        _ => None,
    }
}

/// Computes the track-wide Hide dim overlay rect (`MainTimeLineTrack.qml` L50-60:
/// `anchors.leftMargin: -4`, `anchors.right: parent.right`, `anchors.top/bottom: parent`),
/// clipped to `clip_bounds` and stopping `4px` right of `Cover`.
fn compute_track_hide_overlay_rect(lane: Rect, origin_x: f32, clip_bounds: Rect) -> Option<Rect> {
    let left = (origin_x - TRACK_HIDE_LEFT_MARGIN).round().max(clip_bounds.min.x);
    let rect = Rect::from_min_max(
        Pos2::new(left, lane.min.y),
        Pos2::new(clip_bounds.max.x, lane.max.y),
    )
    .intersect(clip_bounds);
    rect.is_positive().then_some(rect)
}

/// Computes the rounded diagonal-stripe Lock overlay rect (`MainTimeLineTrack.qml` L62-78:
/// `height: parent.height - 4`, `anchors.centerIn: parent`, `radius: 4`, `rightMargin: 12`),
/// anchored at `origin_x` (`00:00`) so scrolling keeps the stripe phase locked to timeline time.
fn compute_track_lock_stripe_rect(lane: Rect, origin_x: f32, clip_bounds: Rect) -> Option<Rect> {
    let left = origin_x.round();
    let right = (clip_bounds.max.x - TRACK_LOCK_STRIPE_RIGHT_MARGIN).round();
    if right <= left {
        return None;
    }
    let h = (lane.height() - 4.0).max(12.0).round();
    let y0 = (lane.center().y - h * 0.5).round();
    let full = Rect::from_min_max(Pos2::new(left, y0), Pos2::new(right, y0 + h));
    full.intersect(clip_bounds).is_positive().then_some(full)
}

/// Paints CapCut 10.0 `MainTimeLineTrack.qml` Hide (`z: 1000` `#1B1B1C @ 0.8`) and Lock (`z: 2000`
/// tiled `horizontalStripes.png`, `r=4`) overlays over a track lane, clipped strictly to `clip_bounds`.
fn paint_track_hide_and_lock_overlays(
    ui: &mut egui::Ui,
    lane: Rect,
    origin_x: f32,
    clip_bounds: Rect,
    hidden: bool,
    locked: bool,
    editor_icons: &EditorIconTextures,
) {
    if (!hidden && !locked) || !clip_bounds.is_positive() {
        return;
    }
    ui.scope_builder(egui::UiBuilder::new().max_rect(clip_bounds), |ui| {
        ui.set_clip_rect(clip_bounds);
        if hidden {
            if let Some(hide_rect) = compute_track_hide_overlay_rect(lane, origin_x, clip_bounds) {
                ui.painter()
                    .rect_filled(hide_rect, CornerRadius::ZERO, track_hide_overlay_color());
            }
        }
        if locked {
            if let Some(full_rect) = compute_track_lock_stripe_rect(lane, origin_x, clip_bounds) {
                // Clamp far-offscreen left edge during deep horizontal zoom while preserving exact
                // `origin_x` UV phase (`6.0` logical px period) and rounding when visible.
                let min_draw_x = (clip_bounds.min.x - 12.0).round();
                let draw_rect = Rect::from_min_max(
                    Pos2::new(full_rect.min.x.max(min_draw_x), full_rect.min.y),
                    full_rect.max,
                );
                if draw_rect.is_positive() {
                    let u0 = (draw_rect.min.x - full_rect.min.x) / TRACK_LOCK_STRIPE_PERIOD_LOGICAL;
                    let u1 = (draw_rect.max.x - full_rect.min.x) / TRACK_LOCK_STRIPE_PERIOD_LOGICAL;
                    let v1 = draw_rect.height() / TRACK_LOCK_STRIPE_PERIOD_LOGICAL;
                    let stripe_uv = Rect::from_min_max(Pos2::new(u0, 0.0), Pos2::new(u1, v1));
                    egui::Image::from_texture((editor_icons.th_lock_stripes.id(), draw_rect.size()))
                        .uv(stripe_uv)
                        .corner_radius(CornerRadius::same(4))
                        .paint_at(ui, draw_rect);
                }
            }
        }
    });
}

/// Paints the `16×16` circular hover/pressed mask behind a Track Header icon (`QUIButton`, `radius: 8`).
fn paint_track_header_button_mask(
    painter: &egui::Painter,
    icon_rect: Rect,
    hovered: bool,
    pressed: bool,
) {
    if pressed {
        painter.circle_filled(
            icon_rect.center(),
            TRACK_HEADER_HOVER_CIRCLE_RADIUS,
            track_header_active_mask_color(),
        );
    } else if hovered {
        painter.circle_filled(
            icon_rect.center(),
            TRACK_HEADER_HOVER_CIRCLE_RADIUS,
            track_header_hover_mask_color(),
        );
    }
}

/// Pushes updated per-track mute/hide gains into the active `TimelinePlaybackEngine` on the exact click frame.
fn sync_track_live_audio(state: &EditorWorkspaceState, ui_state: &mut EditorUiState) {
    let mute_all = ui_state.voiceover_dialog.should_mute_project_audio();
    if let Some(tpb) = ui_state.timeline_playback.as_ref() {
        for (cid, gain) in build_timeline_live_gains(state) {
            tpb.set_clip_gain(cid, if mute_all { 0.0 } else { gain });
        }
    }
}

/// Applies Lock (`1`), Hide (`2`), or Mute (`3`) toggles consistently for Main Track, Overlay Tracks,
/// and the folded Track Header menu (`TimeLineTrackHeader.qml` L155-208).
fn handle_track_header_toggle(
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    track_index: usize,
    code: u8,
    ctx: &egui::Context,
) {
    match code {
        1 => {
            state.toggle_track_locked(track_index);
            ctx.request_repaint();
        }
        2 => {
            state.toggle_track_hidden(track_index);
            if !state.is_playing {
                ui_state.reset_player_cache();
            }
            sync_track_live_audio(state, ui_state);
            ui_state.timeline_seek_dirty = true;
            ctx.request_repaint();
        }
        3 => {
            if !state.is_track_hidden(track_index) {
                state.toggle_track_muted(track_index);
                sync_track_live_audio(state, ui_state);
                ctx.request_repaint();
            }
        }
        _ => {}
    }
}

/// Renders one Z-pass of Timeline clips (either overlay clips `main_pass == false` clipped above
/// `bottomAdsorbRect`, or main-track clips `main_pass == true` clipped to `canvas_clip`).
#[allow(clippy::too_many_arguments)]
fn show_timeline_clips_pass(
    ui: &mut egui::Ui,
    clips: &[TimelineClip],
    main_pass: bool,
    clip_bounds: Rect,
    stack: &TimelineTrackStackLayout,
    origin_x: f32,
    px_per_sec: f32,
    waveform_size: AudioWaveformSize,
    state: &EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    drag_media: Option<u64>,
    pointer: Option<Pos2>,
    out: &mut TimelineClipPassOut,
) {
    if !clip_bounds.is_positive() {
        return;
    }
    let primary_down = ui.input(|i| i.pointer.primary_down());
    let marquee_in_progress = ui_state.timeline_marquee.is_some();

    for clip in clips {
        if (clip.track_index == 0) != main_pass {
            continue;
        }
        // Hide the actively dragged clip in its source lane while it floats freely in 2D on top
        // (`MainTimeLineSegment.qml`: dragged clip elevates above tracks and placeholders).
        if ui_state
            .dragging_timeline_clip
            .is_some_and(|d| d.active && d.clip_id == clip.id)
        {
            continue;
        }
        let Some(asset) = state.media_by_id(clip.media_id).cloned() else {
            continue;
        };
        let (clip_min_y, clip_band_h) = stack.clip_vertical_band(clip.track_index);
        let track_locked = state.is_track_locked(clip.track_index);
        let track_muted = state.is_track_muted(clip.track_index);
        let clip_rect = compute_timeline_clip_rect(
            origin_x,
            clip.start_secs,
            clip.end_secs(),
            px_per_sec,
            clip_min_y,
            clip_band_h,
        );
        let vis = clip_rect.intersect(clip_bounds);
        if !vis.is_positive() {
            continue;
        }
        let is_currently_selected = !track_locked && state.is_timeline_clip_selected(clip.id);
        let pointer_in_clip = !track_locked && pointer.is_some_and(|p| vis.contains(p));
        if pointer_in_clip {
            out.over_any_clip = true;
        }

        let resp = (!track_locked).then(|| {
            ui.interact(
                vis,
                egui::Id::NULL.with(("ed_tl_clip", clip.id)),
                Sense::click_and_drag(),
            )
        });
        if resp.as_ref().is_some_and(egui::Response::clicked) && !marquee_in_progress {
            out.clicked_clip = Some(clip.id);
        }

        // Left / right clip edge trim handles (`MainTimeLineSegment.qml` L99-101, L1352, L1563):
        // when selected, hot zone covers the `3px` outer `L-L`/`R-L` white cap + `4px` inner edge;
        // when unselected, `6px` inner edge (`rangeSliderNoBorderLoader`).
        let mut edge_hovered = false;
        if !track_locked
            && !marquee_in_progress
            && clip_rect.width() >= 14.0
            && !ui_state.dragging_timeline_clip.is_some_and(|d| d.active)
        {
            for is_left in [true, false] {
                let edge_rect = if is_currently_selected {
                    if is_left {
                        Rect::from_min_size(
                            Pos2::new(clip_rect.min.x - TIMELINE_RANGE_SLIDER_W, clip_rect.min.y),
                            Vec2::new(TIMELINE_RANGE_SLIDER_W + 4.0, clip_rect.height()),
                        )
                    } else {
                        Rect::from_min_size(
                            Pos2::new(clip_rect.max.x - 4.0, clip_rect.min.y),
                            Vec2::new(4.0 + TIMELINE_RANGE_SLIDER_W, clip_rect.height()),
                        )
                    }
                } else if is_left {
                    Rect::from_min_size(clip_rect.min, Vec2::new(6.0, clip_rect.height()))
                } else {
                    Rect::from_min_size(
                        Pos2::new(clip_rect.max.x - 6.0, clip_rect.min.y),
                        Vec2::new(6.0, clip_rect.height()),
                    )
                };
                let edge_vis = edge_rect.intersect(clip_bounds);
                if !edge_vis.is_positive() {
                    continue;
                }
                let eresp = ui.interact(
                    edge_vis,
                    egui::Id::NULL.with(("ed_tl_clip_trim", clip.id, is_left)),
                    Sense::drag(),
                );
                if eresp.hovered() || eresp.dragged() {
                    edge_hovered = true;
                    out.over_any_clip = true;
                    let cur = if is_left {
                        &editor_icons.cursor_cut_left
                    } else {
                        &editor_icons.cursor_cut_right
                    };
                    ui.ctx().set_cursor_image(Some(cur.clone()));
                }
                if eresp.drag_started() || eresp.dragged() || eresp.drag_stopped() {
                    let dx_secs = f64::from(eresp.drag_delta().x / px_per_sec.max(0.01));
                    out.trim_delta = Some((
                        clip.id,
                        is_left,
                        dx_secs,
                        eresp.drag_started(),
                        eresp.drag_stopped(),
                    ));
                }
            }
        }

        // Interactive horizontal audio volume line (`MainTimeLineSegmentVideo.qml` `SegmentKeyFrameAudioLine`
        // L1587-1693 + `VECreator.dll` `0x182a0b460`/`0x182a0b530` log dB curve + `0x182a0889a` `SizeVerCursor`).
        let mut live_clip = clip.clone();
        let has_audio_strip = asset.kind != MediaAssetKind::Photo;
        let wave_h = waveform_size.waveform_height_px(clip_rect.height(), TIMELINE_CLIP_HEAD_H);
        let wave_rect = Rect::from_min_max(
            Pos2::new(
                clip_rect.min.x,
                (clip_rect.max.y - wave_h).max(clip_rect.min.y + TIMELINE_CLIP_HEAD_H),
            ),
            clip_rect.max,
        );
        let mut vol_hovered_or_dragged = false;
        if has_audio_strip
            && !track_locked
            && !marquee_in_progress
            && ui_state.trimming_clip.is_none()
            && !ui_state.dragging_timeline_clip.is_some_and(|d| d.active)
            && wave_rect.height() >= 4.0
            && clip_rect.width() >= 16.0
        {
            let cur_vol_y = wave_rect.min.y + volume_db_to_y(live_clip.volume_db, wave_rect.height());
            let vol_hit = Rect::from_min_max(
                Pos2::new(clip_rect.min.x + 6.0, cur_vol_y - 4.0),
                Pos2::new(clip_rect.max.x - 6.0, cur_vol_y + 4.0),
            )
            .intersect(clip_bounds);
            let is_dragging_this = ui_state.dragging_volume_clip_id == Some(clip.id);
            let interact_rect = if is_dragging_this && !vol_hit.is_positive() {
                vis
            } else {
                vol_hit
            };
            if interact_rect.is_positive() {
                let vresp = ui.interact(
                    interact_rect,
                    egui::Id::NULL.with(("ed_tl_clip_vol", clip.id)),
                    Sense::click_and_drag(),
                );
                let vol_pressed = vresp.is_pointer_button_down_on() || vresp.dragged();
                if !edge_hovered && (vresp.hovered() || vol_pressed) {
                    vol_hovered_or_dragged = true;
                    out.over_any_clip = true;
                    ui.ctx().set_cursor_icon(CursorIcon::ResizeVertical);
                }
                if vol_pressed {
                    let started = !is_dragging_this;
                    if let Some(p) = vresp.interact_pointer_pos().or(pointer) {
                        let new_db = if vresp.dragged() {
                            let local_y = (p.y - wave_rect.min.y).clamp(0.0, wave_rect.height());
                            let raw_db = y_to_volume_db(local_y, wave_rect.height());
                            let rounded = (raw_db * 10.0).round() / 10.0;
                            if rounded.abs() < 0.05 { 0.0 } else { rounded }
                        } else {
                            live_clip.volume_db
                        };
                        live_clip.volume_db = new_db;
                        out.volume_update = Some((clip.id, new_db, started, false));
                        let tip_local_y = (p.y - wave_rect.min.y)
                            .clamp(-wave_rect.height() * 0.5, wave_rect.height());
                        let tip_anchor = Pos2::new(
                            p.x.clamp(vis.min.x, vis.max.x),
                            wave_rect.min.y + tip_local_y,
                        );
                        out.volume_tooltip = Some((tip_anchor, format_volume_db_tip(new_db)));
                    }
                } else if is_dragging_this || vresp.drag_stopped() {
                    out.volume_update = Some((clip.id, live_clip.volume_db, false, true));
                }
            }
        }

        // Start intra-timeline clip body drag candidate when pressing anywhere on the clip body
        // outside trim edges and the audio volume line (`MainTimeLineSegment.qml:854-891`).
        if let Some(resp) = resp.as_ref() {
            if !track_locked
                && !marquee_in_progress
                && !edge_hovered
                && !vol_hovered_or_dragged
                && ui_state.trimming_clip.is_none()
                && ui_state.dragging_volume_clip_id.is_none()
                && ui_state.dragging_timeline_clip.is_none()
                && drag_media.is_none()
                && !ui_state.playhead_scrubbing
                && out.started_body_drag.is_none()
                && resp.is_pointer_button_down_on()
                && primary_down
            {
                if let Some(p) = resp.interact_pointer_pos().or(pointer) {
                    out.started_body_drag = Some(TimelineClipDragState {
                        clip_id: clip.id,
                        grab_offset_x: p.x - clip_rect.min.x,
                        grab_offset_y: p.y - clip_rect.min.y,
                        orig_clip_h: clip_rect.height(),
                        press_pos: p,
                        active: false,
                        float_rect: clip_rect,
                        target: None,
                    });
                }
            }
        }

        let selected = is_currently_selected
            || out
                .volume_update
                .is_some_and(|(id, _, _, stopped)| id == clip.id && !stopped);
        let clip_hovered = !marquee_in_progress
            && (pointer_in_clip
                || edge_hovered
                || vol_hovered_or_dragged
                || ui_state.trimming_clip.is_some_and(|(id, _)| id == clip.id)
                || ui_state
                    .dragging_timeline_clip
                    .is_some_and(|d| d.active && d.clip_id == clip.id));
        ui.scope_builder(egui::UiBuilder::new().max_rect(vis), |ui| {
            ui.set_clip_rect(vis);
            paint_timeline_clip(
                ui,
                clip_rect,
                &live_clip,
                &asset,
                px_per_sec,
                waveform_size,
                track_muted,
                vol_hovered_or_dragged,
                selected,
                ui_state,
                cleartype_text,
            );
            // Hover fade-in / fade-out circular anchors (`MainTimeLineSegmentVideo.qml` L402-436:
            // `8×8` white ring + `4×4` dark core at bottom-left/right above waveform edge).
            if clip_hovered && !track_locked && clip_rect.width() >= 24.0 {
                let anchor_y = (clip_rect.max.y - wave_h.max(12.0))
                    .clamp(clip_rect.min.y + 20.0, clip_rect.max.y - 6.0)
                    .round();
                for ax in [clip_rect.min.x + 5.0, clip_rect.max.x - 5.0] {
                    let center = Pos2::new(ax.round(), anchor_y);
                    ui.painter().circle_filled(center, 4.0, Color32::WHITE);
                    ui.painter()
                        .circle_filled(center, 2.0, Color32::from_rgb(0x14, 0x14, 0x14));
                }
            }
        });
        if selected {
            out.selected_borders.push((clip_rect, clip_bounds));
        }
    }
}

/// Renders the populated timeline track stack in exact CapCut Z-order:
/// 1. Vertically scrollable overlay video tracks (`track_index >= 1`) + 5-icon headers + overlay clips,
///    clipped strictly above `bottomAdsorbRect` when adsorbed.
/// 2. CapCut `bottomAdsorbRect` (`Fill_Background_Level4` `#2F2F2F` + `1px #000000` top hairline).
/// 3. Main video track (`track_index == 0`) lane, 5-icon header, `Cover` tile, and main clips.
/// 4. Active clip/media drag cues (placeholders, cyan insert/snap lines, `50px` ghost) + vertical scrollbar.
/// Returns `(over_any_clip, hovered_header_tooltip)`.
#[allow(clippy::too_many_arguments)]
fn show_main_track_content(
    ui: &mut egui::Ui,
    panel_rect: Rect,
    canvas: &TimelineCanvasLayout,
    origin_x: f32,
    px_per_sec: f32,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    drag_media: Option<u64>,
    pointer: Option<Pos2>,
    fold_hovered: bool,
) -> (bool, Option<(Pos2, &'static str)>) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);
    let has_clips = !state.timeline_clips.is_empty();
    let clip_h = if has_clips {
        state.main_track.height_mode.clip_height_px()
    } else {
        TIMELINE_EMPTY_MAIN_CLIP_H
    };
    let mut stack = compute_timeline_track_stack(
        panel_rect,
        canvas,
        clip_h,
        state.overlay_track_count(),
        ui_state.timeline_scroll_x,
        ui_state.timeline_scroll_y,
    );
    ui_state.timeline_scroll_y = stack.scroll_y;
    ui_state.timeline_max_scroll_y = stack.max_scroll_y;

    // Process active intra-timeline clip body drag (`MainTimeLineSegment.qml:888-911`):
    // - Keeps `state.timeline_clips` rock-solid while dragging (no mid-drag track collapse/bounce).
    // - Floats the dragged clip freely in 2D `(X, Y)` over gray bordered placeholders (`74px` main /
    //   `50px` overlay) or full-width `1.5px` `#004D52` cyan track-insertion lines.
    // - Commits cleanly ONCE on mouse release (collapsing empty tracks & updating `bottomAdsorbRect`).
    let (primary_pressed, primary_down, esc_pressed, ctrl_held) = ui.input(|i| {
        (
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.key_pressed(egui::Key::Escape),
            i.modifiers.ctrl || i.modifiers.command,
        )
    });
    if ui_state.trimming_clip.is_some()
        || ui_state.dragging_volume_clip_id.is_some()
        || ui_state.playhead_scrubbing
        || drag_media.is_some()
    {
        ui_state.dragging_timeline_clip = None;
    } else if let Some(mut drag) = ui_state.dragging_timeline_clip {
        let mut recompute_stack = false;
        if esc_pressed {
            ui_state.dragging_timeline_clip = None;
        } else if !primary_down {
            if drag.active {
                if let Some(target) = drag.target {
                    let prev_snapshot = state.timeline_clips.clone();
                    let prev_ov = state.overlay_track_count();
                    let moved = match target {
                        TimelineDragTarget::ExistingTrack {
                            track_index,
                            start_secs,
                            ..
                        } => state.move_timeline_clip(drag.clip_id, track_index, start_secs, false),
                        TimelineDragTarget::InsertOverlayTrack {
                            insert_track_index,
                            start_secs,
                            ..
                        } => state.move_timeline_clip(
                            drag.clip_id,
                            insert_track_index,
                            start_secs,
                            true,
                        ),
                    };
                    if moved {
                        state.finish_clip_move_cleanup();
                        if state.timeline_clips != prev_snapshot {
                            state.timeline_undo_stack.push(prev_snapshot);
                            state.timeline_redo_stack.clear();
                        }
                        if state.overlay_track_count() > prev_ov {
                            ui_state.timeline_scroll_y = 0.0;
                        }
                        ui_state.reset_player_cache();
                        recompute_stack = true;
                    }
                }
            }
            ui_state.dragging_timeline_clip = None;
        } else if let Some(p) = pointer {
            if !drag.active
                && ((p.x - drag.press_pos.x).abs() > 6.0 || (p.y - drag.press_pos.y).abs() > 6.0)
            {
                drag.active = true;
                state.select_single_timeline_clip(drag.clip_id);
            }
            if drag.active {
                ui.ctx().request_repaint();
                if let Some(clip_dur) = state
                    .timeline_clips
                    .iter()
                    .find(|c| c.id == drag.clip_id)
                    .map(TimelineClip::duration_secs)
                {
                    let (float_rect, target) = compute_clip_drag_target_and_float(
                        p,
                        drag.grab_offset_x,
                        drag.grab_offset_y,
                        drag.orig_clip_h,
                        drag.clip_id,
                        clip_dur,
                        origin_x,
                        px_per_sec,
                        &stack,
                        state,
                    );
                    drag.float_rect = float_rect;
                    drag.target = Some(target);
                }
            }
            ui_state.dragging_timeline_clip = Some(drag);
        } else {
            ui_state.dragging_timeline_clip = Some(drag);
        }
        if recompute_stack {
            stack = compute_timeline_track_stack(
                panel_rect,
                canvas,
                clip_h,
                state.overlay_track_count(),
                ui_state.timeline_scroll_x,
                ui_state.timeline_scroll_y,
            );
            ui_state.timeline_scroll_y = stack.scroll_y;
    ui_state.timeline_max_scroll_y = stack.max_scroll_y;
        }
    }

    let layout = stack.main;
    let canvas_clip = Rect::from_min_max(
        Pos2::new(canvas.header_divider.max.x, canvas.header_divider.min.y),
        Pos2::new(panel_rect.max.x - 6.0, canvas.scrollbar_rect.min.y - 2.0),
    );
    let overlay_canvas_clip = Rect::from_min_max(
        canvas_clip.min,
        Pos2::new(canvas_clip.max.x, stack.overlay_clip_max_y.min(canvas_clip.max.y)),
    );
    let overlay_header_clip = Rect::from_min_max(
        Pos2::new(panel_rect.min.x, canvas.header_divider.min.y),
        Pos2::new(canvas.header_divider.min.x, stack.overlay_clip_max_y),
    );
    let main_header_clip = Rect::from_min_max(
        Pos2::new(panel_rect.min.x, canvas.header_divider.min.y),
        Pos2::new(canvas.header_divider.min.x, canvas.scrollbar_rect.min.y),
    );
    let mut header_tip: Option<(Pos2, &'static str)> = None;
    ui_state.pending_timeline_drop = None;

    // Process active CapCut `MainTimeLine.qml` L604-768 marquee box drag BEFORE rendering lanes/clips
    // so live selection borders (`SelectBoxDrawItem`) and Player bounding box update with 0-frame lag.
    if ui_state.trimming_clip.is_some()
        || ui_state.dragging_volume_clip_id.is_some()
        || ui_state.dragging_timeline_clip.is_some()
        || ui_state.playhead_scrubbing
        || drag_media.is_some()
    {
        ui_state.timeline_marquee = None;
    } else if let Some(mut marquee) = ui_state.timeline_marquee.take() {
        if esc_pressed {
            state.set_timeline_clip_selection(marquee.base_selection);
        } else if !primary_down {
            if !marquee.active {
                // Pure click on empty canvas (`< 4px` drag): deselect & jump playhead (`MainTimeLine.qml` L720-742).
                if !marquee.additive {
                    state.clear_timeline_selection();
                    state.project_inspector_tab = ProjectInspectorTab::Project;
                }
                let click_x = pointer
                    .map_or(origin_x + marquee.start_time_x, |p| p.x)
                    .clamp(canvas_clip.min.x, canvas_clip.max.x);
                scrub_timeline_playhead(state, ui_state, origin_x, px_per_sec, click_x, ui.ctx());
            }
            // When `marquee.active`, live selection commits cleanly without moving the playhead.
        } else {
            let anchor_y = if marquee.started_in_bottom_adsorb {
                marquee.start_screen_y
            } else {
                marquee.start_screen_y - (ui_state.timeline_scroll_y - marquee.start_scroll_y)
            };
            let anchor = Pos2::new(origin_x + marquee.start_time_x, anchor_y);
            let cur = pointer.map_or(anchor, |p| {
                Pos2::new(
                    p.x.clamp(canvas_clip.min.x, canvas_clip.max.x),
                    p.y.clamp(canvas_clip.min.y, canvas_clip.max.y),
                )
            });
            if let Some(rect) = resolve_timeline_marquee_rect(anchor, cur, marquee.active) {
                marquee.active = true;
                marquee.current_rect = rect;
                let mut visible_clips: Vec<(u64, Rect)> = Vec::with_capacity(state.timeline_clips.len());
                for c in &state.timeline_clips {
                    if state.is_track_locked(c.track_index) {
                        continue;
                    }
                    let (clip_min_y, clip_band_h) = stack.clip_vertical_band(c.track_index);
                    let clip_rect = compute_timeline_clip_rect(
                        origin_x,
                        c.start_secs,
                        c.end_secs(),
                        px_per_sec,
                        clip_min_y,
                        clip_band_h,
                    );
                    let bounds = if c.track_index == 0 {
                        canvas_clip
                    } else {
                        overlay_canvas_clip
                    };
                    let vis = clip_rect.intersect(bounds);
                    if vis.is_positive() {
                        visible_clips.push((c.id, vis));
                    }
                }
                let hits = collect_marquee_hit_clip_ids(
                    rect,
                    &visible_clips,
                    marquee.additive,
                    &marquee.base_selection,
                );
                state.set_timeline_clip_selection(hits);
                ui.ctx().request_repaint();
            }
            ui_state.timeline_marquee = Some(marquee);
        }
    }

    let dragging_clip_active = ui_state.dragging_timeline_clip.is_some_and(|d| d.active);
    let marquee_active = ui_state.timeline_marquee.as_ref().is_some_and(|m| m.active);
    let clips = state.timeline_clips.clone();
    let waveform_size = state.main_track.waveform_size;
    let mut clip_pass_out = TimelineClipPassOut {
        over_any_clip: ui_state.trimming_clip.is_some()
            || ui_state.dragging_volume_clip_id.is_some()
            || ui_state.dragging_timeline_clip.is_some(),
        ..TimelineClipPassOut::default()
    };

    // --- Z-Pass 1: Overlay video tracks (`track_index >= 1`) clipped strictly above `bottomAdsorbRect` ---
    if has_clips || drag_media.is_some() {
        for ov in &stack.overlays {
            let highlighted = !dragging_clip_active
                && !marquee_active
                && state.is_track_selected(ov.track_index);
            let lane_bg = if highlighted {
                Color32::from_rgb(0x2E, 0x2E, 0x2E)
            } else {
                Color32::from_rgb(0x28, 0x28, 0x28)
            };
            let ov_canvas_lane = Rect::from_min_max(
                Pos2::new(overlay_canvas_clip.min.x, ov.lane.min.y),
                Pos2::new(overlay_canvas_clip.max.x, ov.lane.max.y),
            )
            .intersect(overlay_canvas_clip);
            if ov_canvas_lane.is_positive() {
                ui.painter()
                    .rect_filled(ov_canvas_lane, CornerRadius::ZERO, lane_bg);
                if highlighted {
                    let line_col = Color32::from_rgb(0x33, 0x33, 0x33);
                    if ov.lane.min.y >= overlay_canvas_clip.min.y {
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(ov_canvas_lane.min.x, ov.lane.min.y),
                                Vec2::new(ov_canvas_lane.width(), 1.0),
                            ),
                            CornerRadius::ZERO,
                            line_col,
                        );
                    }
                    if ov.lane.max.y - 1.0 <= overlay_canvas_clip.max.y {
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(ov_canvas_lane.min.x, ov.lane.max.y - 1.0),
                                Vec2::new(ov_canvas_lane.width(), 1.0),
                            ),
                            CornerRadius::ZERO,
                            line_col,
                        );
                    }
                }
            }
            let ov_header_band = Rect::from_min_max(
                Pos2::new(panel_rect.min.x, ov.lane.min.y),
                Pos2::new(canvas.header_divider.min.x, ov.lane.max.y),
            )
            .intersect(overlay_header_clip);
            if ov_header_band.is_positive() {
                ui.painter().rect_filled(
                    ov_header_band,
                    CornerRadius::ZERO,
                    Color32::from_rgb(0x29, 0x29, 0x29),
                );
                if !ui_state.timeline_header_folded {
                    let hlane_resp = ui.interact(
                        ov_header_band,
                        egui::Id::NULL.with(("ed_ov_th_lane_ctx", ov.track_index)),
                        Sense::click(),
                    );
                    if hlane_resp.secondary_clicked() {
                        let anchor = hlane_resp.interact_pointer_pos().unwrap_or_else(|| {
                            Pos2::new(ov.header_icons[4].min.x, ov.header_icons[4].max.y + 4.0)
                        });
                        ui_state.track_more_anchor = anchor;
                        ui_state.track_more_menu_open = true;
                        ui_state.track_more_submenu = None;
                        ui_state.track_fold_menu_open = false;
                    }
                    let ov_locked = state.is_track_locked(ov.track_index);
                    let ov_hidden = state.is_track_hidden(ov.track_index);
                    let ov_muted = state.is_track_muted(ov.track_index);
                    let ov_icons: [(&egui::TextureHandle, u8); 5] = [
                        (&editor_icons.th_video, 0),
                        (if ov_locked { &editor_icons.th_lock_on } else { &editor_icons.th_lock_off }, 1),
                        (if ov_hidden { &editor_icons.th_hide_on } else { &editor_icons.th_hide_off }, 2),
                        (if ov_muted { &editor_icons.th_mute_on } else { &editor_icons.th_mute_off }, 3),
                        (&editor_icons.th_more, 4),
                    ];
                    ui.scope_builder(egui::UiBuilder::new().max_rect(overlay_header_clip), |ui| {
                        ui.set_clip_rect(overlay_header_clip);
                        for (tex, code) in ov_icons {
                            let r = ov.header_icons[code as usize];
                            if !r.intersect(overlay_header_clip).is_positive() {
                                continue;
                            }
                            if code > 0 {
                                let hit = r.expand(1.0).intersect(overlay_header_clip);
                                if hit.height() >= 8.0 {
                                    let resp = ui.interact(
                                        hit,
                                        egui::Id::NULL.with(("ed_ov_th_icon", ov.track_index, code)),
                                        Sense::click(),
                                    );
                                    let pressed = resp.is_pointer_button_down_on();
                                    let muted_blocked = code == 3 && ov_hidden;
                                    if resp.hovered() || pressed {
                                        if !muted_blocked {
                                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                                        }
                                        paint_track_header_button_mask(
                                            ui.painter(),
                                            r,
                                            resp.hovered(),
                                            pressed,
                                        );
                                        if resp.hovered() {
                                            if let Some(tip) = resolve_track_header_button_tooltip(
                                                code,
                                                ov_locked,
                                                ov_hidden,
                                                ov_muted,
                                                ui_state.track_more_menu_open,
                                            ) {
                                                header_tip = Some((
                                                    Pos2::new(
                                                        r.center().x,
                                                        r.max.y + TRACK_HEADER_TIP_ANCHOR_Y_OFFSET,
                                                    ),
                                                    tip,
                                                ));
                                            }
                                        }
                                    }
                                    if resp.clicked() {
                                        match code {
                                            1 | 2 | 3 => handle_track_header_toggle(
                                                state,
                                                ui_state,
                                                ov.track_index,
                                                code,
                                                ui.ctx(),
                                            ),
                                            _ => {
                                                ui_state.track_more_menu_open = !ui_state.track_more_menu_open;
                                                ui_state.track_more_submenu = None;
                                                ui_state.track_more_anchor = Pos2::new(
                                                    r.min.x.round(),
                                                    (r.max.y + 6.0).round(),
                                                );
                                                ui_state.track_fold_menu_open = false;
                                            }
                                        }
                                    }
                                }
                            }
                            ui.painter().image(tex.id(), r, uv, Color32::WHITE);
                        }
                    });
                } else {
                    ui.scope_builder(egui::UiBuilder::new().max_rect(overlay_header_clip), |ui| {
                        ui.set_clip_rect(overlay_header_clip);
                        let r = Rect::from_center_size(
                            Pos2::new((panel_rect.min.x + 14.0).round(), ov.lane.center().y.round()),
                            Vec2::splat(16.0),
                        );
                        if r.intersect(overlay_header_clip).is_positive() {
                            ui.painter().image(editor_icons.th_video.id(), r, uv, Color32::WHITE);
                        }
                    });
                }
            }
        }

        // Overlay clips (`track_index >= 1`), clipped strictly above `bottomAdsorbRect`.
        show_timeline_clips_pass(
            ui,
            &clips,
            false,
            overlay_canvas_clip,
            &stack,
            origin_x,
            px_per_sec,
            waveform_size,
            state,
            ui_state,
            editor_icons,
            cleartype_text,
            drag_media,
            pointer,
            &mut clip_pass_out,
        );

        // Overlay track Hide (`z: 1000` `#1B1B1C @ 0.8`) and Lock (`z: 2000` tiled diagonal stripes)
        // overlays (`MainTimeLineTrack.qml` L50-78), clipped strictly above `bottomAdsorbRect`.
        for ov in &stack.overlays {
            paint_track_hide_and_lock_overlays(
                ui,
                ov.lane,
                origin_x,
                overlay_canvas_clip,
                state.is_track_hidden(ov.track_index),
                state.is_track_locked(ov.track_index),
                editor_icons,
            );
        }

        // Overlay-track gray bordered drop placeholder (`MainTimeLineHighlightTipsSegment.qml`),
        // clipped above `bottomAdsorbRect` so Track 1 placeholders peek cleanly behind the bottom dock.
        if let Some(TimelineDragTarget::ExistingTrack {
            track_index,
            placeholder_rect,
            ..
        }) = ui_state
            .dragging_timeline_clip
            .filter(|d| d.active)
            .and_then(|d| d.target)
        {
            if track_index >= 1 && overlay_canvas_clip.is_positive() {
                ui.scope_builder(egui::UiBuilder::new().max_rect(overlay_canvas_clip), |ui| {
                    ui.set_clip_rect(overlay_canvas_clip);
                    ui.painter().rect(
                        placeholder_rect,
                        CornerRadius::same(4),
                        Color32::from_rgb(0x3A, 0x3A, 0x3A),
                        Stroke::new(1.0, Color32::from_rgb(0x40, 0x40, 0x40)),
                        StrokeKind::Inside,
                    );
                });
            }
        }
    }

    // --- Z-Pass 2: CapCut `bottomAdsorbRect` (`MainTimeLine.qml:1172-1193`: `#2F2F2F` + `1px #000000` top border) ---
    let adsorbed = stack.bottom_adsorb_rect.is_some();
    if let Some(adsorb_rect) = stack.bottom_adsorb_rect {
        ui.painter().rect_filled(
            adsorb_rect,
            CornerRadius::ZERO,
            Color32::from_rgb(0x2F, 0x2F, 0x2F),
        );
        ui.painter().rect_filled(
            Rect::from_min_size(adsorb_rect.min, Vec2::new(adsorb_rect.width(), 1.0)),
            CornerRadius::ZERO,
            Color32::BLACK,
        );
        let div_seg = Rect::from_min_max(
            Pos2::new(canvas.header_divider.min.x, adsorb_rect.min.y + 1.0),
            Pos2::new(canvas.header_divider.max.x, adsorb_rect.max.y),
        );
        if div_seg.is_positive() {
            ui.painter().rect_filled(
                div_seg,
                CornerRadius::ZERO,
                Color32::from_rgb(0x14, 0x14, 0x14),
            );
        }
    }

    // --- Z-Pass 3: Main track (`track_index == 0`) lane, 5-icon header, `Cover`, and main clips ---
    if has_clips || drag_media.is_some() {
        let main_highlighted = !dragging_clip_active && !marquee_active && state.is_track_selected(0);
        let main_lane_bg = match (adsorbed, main_highlighted) {
            (true, true) => Color32::from_rgb(0x37, 0x37, 0x37),
            (true, false) => Color32::from_rgb(0x32, 0x32, 0x32),
            (false, true) => Color32::from_rgb(0x2E, 0x2E, 0x2E),
            (false, false) => Color32::from_rgb(0x28, 0x28, 0x28),
        };
        let main_canvas_lane = Rect::from_min_max(
            Pos2::new(canvas_clip.min.x, layout.lane.min.y),
            Pos2::new(canvas_clip.max.x, layout.lane.max.y),
        )
        .intersect(canvas_clip);
        if main_canvas_lane.is_positive() {
            ui.painter()
                .rect_filled(main_canvas_lane, CornerRadius::ZERO, main_lane_bg);
            if main_highlighted {
                let border_col = if adsorbed {
                    Color32::from_rgb(0x3D, 0x3D, 0x3D)
                } else {
                    Color32::from_rgb(0x33, 0x33, 0x33)
                };
                if layout.lane.min.y >= canvas_clip.min.y {
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            Pos2::new(main_canvas_lane.min.x, layout.lane.min.y),
                            Vec2::new(main_canvas_lane.width(), 1.0),
                        ),
                        CornerRadius::ZERO,
                        border_col,
                    );
                }
                if layout.lane.max.y - 1.0 <= canvas_clip.max.y {
                    ui.painter().rect_filled(
                        Rect::from_min_size(
                            Pos2::new(main_canvas_lane.min.x, layout.lane.max.y - 1.0),
                            Vec2::new(main_canvas_lane.width(), 1.0),
                        ),
                        CornerRadius::ZERO,
                        border_col,
                    );
                }
            }
        }
        let header_band = Rect::from_min_max(
            Pos2::new(panel_rect.min.x, layout.lane.min.y),
            Pos2::new(canvas.header_divider.min.x, layout.lane.max.y),
        )
        .intersect(main_header_clip);
        if header_band.is_positive() {
            let hdr_bg = if adsorbed {
                Color32::from_rgb(0x2F, 0x2F, 0x2F)
            } else {
                Color32::from_rgb(0x29, 0x29, 0x29)
            };
            ui.painter()
                .rect_filled(header_band, CornerRadius::ZERO, hdr_bg);
        }
    }

    // Main track header icons (`TimeLineTrackHeader.qml` L123-245):
    // - Expanded (`124px`): `video | lock | hide | mute | more (...)` + right-click track settings menu.
    // - Folded (`28px` populated): single centered `...` (`th_more`) opening Lock/Hide/Mute menu.
    if !ui_state.timeline_header_folded {
        if has_clips {
            let header_lane = Rect::from_min_max(
                Pos2::new(panel_rect.min.x, layout.lane.min.y),
                Pos2::new(canvas.header_divider.min.x, layout.lane.max.y),
            )
            .intersect(main_header_clip);
            if header_lane.is_positive() {
                let hlane_resp = ui.interact(
                    header_lane,
                    egui::Id::NULL.with("ed_th_lane_ctx"),
                    Sense::click(),
                );
                if hlane_resp.secondary_clicked() {
                    let anchor = hlane_resp.interact_pointer_pos().unwrap_or_else(|| {
                        Pos2::new(layout.header_icons[4].min.x, layout.header_icons[4].max.y + 4.0)
                    });
                    ui_state.track_more_anchor = anchor;
                    ui_state.track_more_menu_open = true;
                    ui_state.track_more_submenu = None;
                    ui_state.track_fold_menu_open = false;
                }
            }
        }
        let icons: [(Option<&egui::TextureHandle>, u8); 5] = if has_clips {
            [
                (Some(&editor_icons.th_video), 0),
                (
                    Some(if state.main_track.locked { &editor_icons.th_lock_on } else { &editor_icons.th_lock_off }),
                    1,
                ),
                (
                    Some(if state.main_track.hidden { &editor_icons.th_hide_on } else { &editor_icons.th_hide_off }),
                    2,
                ),
                (
                    Some(if state.main_track.muted { &editor_icons.th_mute_on } else { &editor_icons.th_mute_off }),
                    3,
                ),
                (Some(&editor_icons.th_more), 4),
            ]
        } else {
            [
                (None, 0),
                (Some(&editor_icons.th_lock_off), 1),
                (Some(&editor_icons.th_hide_off), 2),
                (None, 3),
                (None, 4),
            ]
        };
        ui.scope_builder(egui::UiBuilder::new().max_rect(main_header_clip), |ui| {
            ui.set_clip_rect(main_header_clip);
            for (tex, code) in icons {
                let Some(tex) = tex else { continue };
                let r = layout.header_icons[code as usize];
                if has_clips && code > 0 {
                    let hit = r.expand(1.0).intersect(main_header_clip);
                    if hit.is_positive() {
                        let resp = ui.interact(hit, egui::Id::NULL.with(("ed_th_icon", code)), Sense::click());
                        let pressed = resp.is_pointer_button_down_on();
                        let muted_blocked = code == 3 && state.main_track.hidden;
                        if resp.hovered() || pressed {
                            if !muted_blocked {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            paint_track_header_button_mask(
                                ui.painter(),
                                r,
                                resp.hovered(),
                                pressed,
                            );
                            if resp.hovered() {
                                if let Some(tip) = resolve_track_header_button_tooltip(
                                    code,
                                    state.main_track.locked,
                                    state.main_track.hidden,
                                    state.main_track.muted,
                                    ui_state.track_more_menu_open,
                                ) {
                                    header_tip = Some((
                                        Pos2::new(
                                            r.center().x,
                                            r.max.y + TRACK_HEADER_TIP_ANCHOR_Y_OFFSET,
                                        ),
                                        tip,
                                    ));
                                }
                            }
                        }
                        if resp.clicked() {
                            match code {
                                1 | 2 | 3 => handle_track_header_toggle(
                                    state,
                                    ui_state,
                                    0,
                                    code,
                                    ui.ctx(),
                                ),
                                _ => {
                                    ui_state.track_more_menu_open = !ui_state.track_more_menu_open;
                                    ui_state.track_more_submenu = None;
                                    ui_state.track_more_anchor = Pos2::new(r.min.x.round(), (r.max.y + 6.0).round());
                                    ui_state.track_fold_menu_open = false;
                                }
                            }
                        }
                    }
                }
                ui.painter().image(tex.id(), r, uv, Color32::WHITE);
            }
        });
    } else if has_clips {
        // Folded populated header (`28px`, `TimeLineTrackHeader.qml` L123-148): centered `...` icon.
        let r = Rect::from_center_size(
            Pos2::new((panel_rect.min.x + 14.0).round(), layout.lane.center().y.round()),
            Vec2::splat(16.0),
        );
        let hit = r.expand(1.0);
        let resp = ui.interact(hit, egui::Id::NULL.with("ed_th_fold_more"), Sense::click());
        let pressed = resp.is_pointer_button_down_on();
        if resp.hovered() || ui_state.track_fold_menu_open || pressed {
            if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                if !ui_state.track_fold_menu_open {
                    header_tip = Some((
                        Pos2::new(r.center().x, r.max.y + TRACK_HEADER_TIP_ANCHOR_Y_OFFSET),
                        "Track settings",
                    ));
                }
            }
            paint_track_header_button_mask(
                ui.painter(),
                r,
                resp.hovered() || ui_state.track_fold_menu_open,
                pressed,
            );
        }
        ui.painter().image(editor_icons.th_more.id(), r, uv, Color32::WHITE);
        if resp.clicked() {
            ui_state.track_fold_menu_open = !ui_state.track_fold_menu_open;
            ui_state.track_fold_anchor = Pos2::new((panel_rect.min.x + 10.0).round(), (hit.max.y + 4.0).round());
            ui_state.track_more_menu_open = false;
        }
    }

    // `Cover` tile (`MainTimeLineMainTrackInnerHeader.qml` L355-455): `38×38`, `#3B3B3B` (`Fill_Background_Level5`),
    // `radius: 4`, dashed `Alpha10W_White_01` (`dashPattern: [1, 3]`), `btncoverEdit.svg` (`14×14`, `topMargin: 5`),
    // and `"Cover"` (`OverlineRegular10`, `bottomMargin: 5`).
    let mut cover_clicked = false;
    let cover_hit = layout.cover.intersect(canvas_clip);
    if cover_hit.is_positive() {
        let cresp = ui.interact(cover_hit, egui::Id::NULL.with("ed_tl_cover"), Sense::click());
        let cover_bg = if cresp.hovered() && has_clips {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            Color32::from_rgb(0x45, 0x45, 0x45)
        } else {
            Color32::from_rgb(0x3B, 0x3B, 0x3B)
        };
        let cover_inner = compute_cover_inner_layout(layout.cover);
        ui.scope_builder(egui::UiBuilder::new().max_rect(canvas_clip), |ui| {
            ui.set_clip_rect(canvas_clip);
            ui.painter().rect_filled(layout.cover, CornerRadius::same(4), cover_bg);
            paint_dashed_rounded_rect(
                ui.painter(),
                layout.cover.shrink(0.5),
                3.5,
                1.0,
                Color32::from_rgba_unmultiplied(255, 255, 255, 26),
                1.0,
                3.0,
            );
            ui.painter().image(
                editor_icons.th_cover_edit.id(),
                cover_inner.icon_rect,
                uv,
                Color32::WHITE,
            );
            cleartype_text.paint_center_w(
                ui,
                cover_inner.label_center,
                "Cover",
                10.0,
                CtWeight::Regular,
                Color32::from_rgb(0xD4, 0xD4, 0xD4),
                cover_bg,
            );
        });
        if cresp.clicked() && has_clips {
            cover_clicked = true;
            ui_state.show_toast("Cover editor ready", now);
        }
    }

    // Main track clips (`track_index == 0`), rendered on top of `bottomAdsorbRect`.
    if has_clips {
        show_timeline_clips_pass(
            ui,
            &clips,
            true,
            canvas_clip,
            &stack,
            origin_x,
            px_per_sec,
            waveform_size,
            state,
            ui_state,
            editor_icons,
            cleartype_text,
            drag_media,
            pointer,
            &mut clip_pass_out,
        );

        // Main track Hide (`z: 1000` `#1B1B1C @ 0.8`, leaves `Cover` bright) and Lock (`z: 2000`
        // tiled `horizontalStripes.png`, `r=4`, starts at `00:00`) overlays (`MainTimeLineTrack.qml`).
        paint_track_hide_and_lock_overlays(
            ui,
            layout.lane,
            origin_x,
            canvas_clip,
            state.is_track_hidden(0),
            state.is_track_locked(0),
            editor_icons,
        );
    }

    let TimelineClipPassOut {
        clicked_clip,
        over_any_clip,
        trim_delta,
        volume_update,
        volume_tooltip,
        started_body_drag,
        selected_borders,
    } = clip_pass_out;

    if let Some(body_drag) = started_body_drag {
        if ui_state.dragging_timeline_clip.is_none()
            && ui_state.timeline_marquee.is_none()
            && trim_delta.is_none()
            && volume_update.is_none()
        {
            ui_state.dragging_timeline_clip = Some(body_drag);
        }
    }

    if let Some((cid, new_db, started, stopped)) = volume_update {
        if started {
            state.timeline_undo_stack.push(state.timeline_clips.clone());
            state.timeline_redo_stack.clear();
            state.select_single_timeline_clip(cid);
            ui_state.dragging_volume_clip_id = Some(cid);
        }
        let clip_track = state
            .timeline_clips
            .iter()
            .find(|c| c.id == cid)
            .map_or(0, |c| c.track_index);
        let track_audio_silenced = state.is_track_audio_silenced(clip_track);
        if let Some(c) = state.timeline_clips.iter_mut().find(|c| c.id == cid) {
            c.volume_db = new_db.clamp(
                capcut_core::editor::VOLUME_DB_MIN,
                capcut_core::editor::VOLUME_DB_MAX,
            );
            let live_gain = if track_audio_silenced { 0.0 } else { c.volume_linear_gain() };
            if let Some(tpb) = ui_state.timeline_playback.as_ref() {
                tpb.set_clip_gain(cid, live_gain);
            } else if ui_state.playback_clip_id == Some(cid) {
                if let Some(pb) = ui_state.playback.as_ref() {
                    pb.set_audio_gain(live_gain);
                }
            }
        }
        if stopped {
            ui_state.dragging_volume_clip_id = None;
        }
    } else if ui_state.dragging_volume_clip_id.is_some()
        && !ui.input(|i| i.pointer.primary_down())
    {
        ui_state.dragging_volume_clip_id = None;
    }

    // Floating jet-black dB tooltip pill (`MainTimeLineSegmentVideo.qml` L1678-1692: `Black0`, `r=4`,
    // `ButtonRegular11`, `Text_Primary`, `x: tipX + 10`, `y: tipY - height - 10`).
    if let Some((anchor, tip_text)) = volume_tooltip {
        let pill_bg = Color32::BLACK;
        let pill_fg = Color32::WHITE;
        let tw = cleartype_text.measure_width(ui, &tip_text, 11.0, CtWeight::Regular, pill_fg, pill_bg);
        let pill_w = (tw + 14.0).round();
        let pill_h = 22.0;
        let px = (anchor.x + 10.0)
            .clamp(canvas_clip.min.x + 4.0, (canvas_clip.max.x - pill_w - 4.0).max(canvas_clip.min.x + 4.0))
            .round();
        let py = (anchor.y - pill_h - 10.0)
            .clamp(panel_rect.min.y + 4.0, (panel_rect.max.y - pill_h - 4.0).max(panel_rect.min.y + 4.0))
            .round();
        egui::Area::new(egui::Id::NULL.with("ed_tl_vol_tip"))
            .order(egui::Order::Tooltip)
            .fixed_pos(Pos2::new(px, py))
            .interactable(false)
            .show(ui.ctx(), |ui| {
                let (tr, _) = ui.allocate_exact_size(Vec2::new(pill_w, pill_h), Sense::hover());
                ui.painter().rect_filled(tr, CornerRadius::same(4), pill_bg);
                cleartype_text.paint_center_w(
                    ui,
                    tr.center().round(),
                    &tip_text,
                    11.0,
                    CtWeight::Regular,
                    pill_fg,
                    pill_bg,
                );
            });
    }

    if let Some((cid, is_left, dx_secs, started, stopped)) = trim_delta {
        if started {
            state.timeline_undo_stack.push(state.timeline_clips.clone());
            state.timeline_redo_stack.clear();
            state.select_single_timeline_clip(cid);
            ui_state.trimming_clip = Some((cid, is_left));
            ui_state.trim_snap_line_x = None;
        }
        let mut effective_dx = dx_secs;
        let mut snap_x: Option<f32> = None;
        if let Some(clip) = state.timeline_clips.iter().find(|c| c.id == cid) {
            let direct_edge_drag = !is_left || clip.track_index > 0 || !state.timeline.main_track_magnet;
            if direct_edge_drag {
                if let Some(p) = pointer {
                    let cur_edge = if is_left { clip.start_secs } else { clip.end_secs() };
                    let raw_edge = f64::from((p.x - origin_x) / px_per_sec.max(0.01)).max(0.0);
                    let (snapped_edge, sx) =
                        snap_trim_edge_secs(cid, raw_edge, origin_x, px_per_sec, state);
                    effective_dx = snapped_edge - cur_edge;
                    snap_x = sx;
                }
            }
        }
        ui_state.trim_snap_line_x = if stopped { None } else { snap_x };
        if effective_dx.abs() > 1e-4 && state.trim_timeline_clip(cid, is_left, effective_dx) {
            ui_state.reset_player_cache();
        }
        if stopped {
            ui_state.trimming_clip = None;
            ui_state.trim_snap_line_x = None;
        }
    } else if ui_state.trimming_clip.is_none() {
        ui_state.trim_snap_line_x = None;
    }
    if let Some(sx) = ui_state.trim_snap_line_x {
        if sx >= canvas_clip.min.x && sx <= canvas_clip.max.x {
            ui.painter().rect_filled(
                Rect::from_min_size(
                    Pos2::new(sx, canvas_clip.min.y),
                    Vec2::new(1.5, canvas_clip.height()),
                ),
                CornerRadius::ZERO,
                Color32::from_rgb(0x00, 0xC1, 0xCD),
            );
        }
    }

    if !ui_state.playhead_scrubbing {
        if let Some(id) = clicked_clip {
            if ctrl_held {
                state.toggle_timeline_clip_selected(id);
            } else {
                state.select_single_timeline_clip(id);
            }
        } else if primary_pressed
            && ui_state.timeline_marquee.is_none()
            && !cover_clicked
            && !over_any_clip
            && !fold_hovered
            && !ui_state.media_click_over_popup
            && drag_media.is_none()
            && ui_state.trimming_clip.is_none()
            && ui_state.dragging_volume_clip_id.is_none()
            && ui_state.dragging_timeline_clip.is_none()
        {
            if let Some(p) = pointer.filter(|p| canvas_clip.contains(*p)) {
                let ph_x = (origin_x + (state.timeline_playhead_secs as f32) * px_per_sec).round();
                let over_playhead_stem = (p.x - ph_x).abs() <= 7.0;
                let over_cover = cover_hit.is_positive() && cover_hit.contains(p);
                if !over_playhead_stem && !over_cover {
                    let base_selection = state.selected_timeline_clip_ids_effective();
                    let started_in_bottom_adsorb = stack
                        .bottom_adsorb_rect
                        .is_some_and(|r| p.y >= r.min.y);
                    if !ctrl_held {
                        state.clear_timeline_selection();
                        state.project_inspector_tab = ProjectInspectorTab::Project;
                    }
                    ui_state.timeline_marquee = Some(TimelineMarqueeState {
                        start_time_x: p.x - origin_x,
                        start_screen_y: p.y,
                        start_scroll_y: ui_state.timeline_scroll_y,
                        started_in_bottom_adsorb,
                        additive: ctrl_held,
                        base_selection,
                        active: false,
                        current_rect: Rect::from_min_size(p, Vec2::ZERO),
                    });
                }
            }
        }
    }

    // Paint CapCut `selectedBox` (`ScalableSelectBox`: `8%` white fill + `1px` `12%` white border,
    // sharp corners) ON TOP of clips/tracks and BENEATH `SelectBoxDrawItem` `1px` clip outlines.
    if let Some(m) = ui_state.timeline_marquee.as_ref().filter(|m| m.active) {
        let box_vis = m.current_rect.intersect(canvas_clip);
        if box_vis.is_positive() {
            ui.scope_builder(egui::UiBuilder::new().max_rect(canvas_clip), |ui| {
                ui.set_clip_rect(canvas_clip);
                ui.painter().rect(
                    m.current_rect,
                    CornerRadius::ZERO,
                    TIMELINE_MARQUEE_FILL_COLOR,
                    Stroke::new(1.0, TIMELINE_MARQUEE_BORDER_COLOR),
                    StrokeKind::Inside,
                );
            });
        }
    }

    // Paint selected-clip borders ON TOP of clips and `selectedBox` (`MainTimeLine.qml` L1309
    // `SelectBoxDrawItem` `1px #FFFFFF` during marquee drag; `rangeSliderZ = 20` `3px` outer caps +
    // `1px` top/bottom white bars once committed), each clipped strictly to its pass `clip_bounds`.
    for (sel_rect, sel_clip_bounds) in selected_borders {
        ui.scope_builder(egui::UiBuilder::new().max_rect(sel_clip_bounds), |ui| {
            ui.set_clip_rect(sel_clip_bounds);
            if marquee_active {
                ui.painter().rect_stroke(
                    sel_rect,
                    CornerRadius::ZERO,
                    Stroke::new(1.0, Color32::WHITE),
                    StrokeKind::Inside,
                );
            } else {
                paint_timeline_selection_border(ui, sel_rect);
            }
        });
    }

    // Active intra-timeline clip drag feedback (`MainTimeLineHighlightTipsSegment.qml`,
    // `MainTimeLineHighlightTipsTrack.qml`, `MainTimeLineHighlightTipsLine.qml`, and elevated
    // 2D free-floating clip painted ON TOP of all tracks, placeholders, and `bottomAdsorbRect`).
    if let Some(drag) = ui_state.dragging_timeline_clip.filter(|d| d.active) {
        ui.scope_builder(egui::UiBuilder::new().max_rect(canvas_clip), |ui| {
            ui.set_clip_rect(canvas_clip);
            if let Some(target) = drag.target {
                match target {
                    TimelineDragTarget::ExistingTrack {
                        track_index: 0,
                        placeholder_rect,
                        ..
                    } => {
                        ui.painter().rect(
                            placeholder_rect,
                            CornerRadius::same(4),
                            Color32::from_rgb(0x3A, 0x3A, 0x3A),
                            Stroke::new(1.0, Color32::from_rgb(0x40, 0x40, 0x40)),
                            StrokeKind::Inside,
                        );
                    }
                    TimelineDragTarget::ExistingTrack { .. } => {}
                    TimelineDragTarget::InsertOverlayTrack { insert_line_y, .. } => {
                        let soft = Color32::from_rgba_unmultiplied(0x00, 0x4D, 0x52, 90);
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(canvas_clip.min.x, insert_line_y - 1.0),
                                Vec2::new(canvas_clip.width(), 3.0),
                            ),
                            CornerRadius::ZERO,
                            soft,
                        );
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(canvas_clip.min.x, insert_line_y),
                                Vec2::new(canvas_clip.width(), 1.5),
                            ),
                            CornerRadius::ZERO,
                            Color32::from_rgb(0x00, 0x4D, 0x52),
                        );
                    }
                }
                if let Some(sx) = target.snap_line_x() {
                    if sx >= canvas_clip.min.x && sx <= canvas_clip.max.x {
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(sx, canvas_clip.min.y),
                                Vec2::new(1.5, canvas_clip.height()),
                            ),
                            CornerRadius::ZERO,
                            Color32::from_rgb(0x00, 0x4D, 0x52),
                        );
                    }
                }
            }

            // Paint the actual dragged clip floating freely at `drag.float_rect` (`z: 5` on top),
            // strictly clipping `videoContent` (`head` title pills, filmstrip, waveform, fade anchors)
            // to `float_vis` (`MainTimeLineSegmentVideo.qml` L1366 `clip: true`), then painting the
            // outer `3px` `L-L`/`R-L` selection frame on `canvas_clip` (`MainTimeLineSegment.qml` L1350/L1562 `z: 20`).
            if let Some(clip) = state.timeline_clips.iter().find(|c| c.id == drag.clip_id).cloned() {
                if let Some(asset) = state.media_by_id(clip.media_id).cloned() {
                    let track_muted = state.is_track_muted(clip.track_index);
                    let float_rect = drag.float_rect;
                    let float_vis = float_rect.intersect(canvas_clip);
                    if float_vis.is_positive() {
                        ui.scope_builder(egui::UiBuilder::new().max_rect(float_vis), |ui| {
                            ui.set_clip_rect(float_vis);
                            paint_timeline_clip(
                                ui,
                                float_rect,
                                &clip,
                                &asset,
                                px_per_sec,
                                waveform_size,
                                track_muted,
                                false,
                                true,
                                ui_state,
                                cleartype_text,
                            );
                            if float_rect.width() >= 24.0 {
                                let wave_h = waveform_size
                                    .waveform_height_px(float_rect.height(), TIMELINE_CLIP_HEAD_H);
                                let anchor_y = (float_rect.max.y - wave_h.max(12.0))
                                    .clamp(float_rect.min.y + 20.0, float_rect.max.y - 6.0)
                                    .round();
                                for ax in [float_rect.min.x + 5.0, float_rect.max.x - 5.0] {
                                    let center = Pos2::new(ax.round(), anchor_y);
                                    ui.painter().circle_filled(center, 4.0, Color32::WHITE);
                                    ui.painter()
                                        .circle_filled(center, 2.0, Color32::from_rgb(0x14, 0x14, 0x14));
                                }
                            }
                        });
                        paint_timeline_selection_border(ui, float_rect);
                    }
                }
            }
        });
    }

    // Drag-over feedback (`MainTimeLineHighlightTipsSegment.qml`, `MainTimeLineHighlightTipsTrack.qml`,
    // `MainTimeLineHighlightTipsLine.qml`, and `MainTimeLineFollowSegments.qml`):
    // - On main/overlay track: one rounded gray drop slot (`#3A3A3A` + `1px #404040`) PER dragged clip,
    //   placed side-by-side sequentially (matching CapCut 10.0 multi-media drag).
    // - Above main track (or between/over overlay tracks): full-width `1.5px` `#004D52` horizontal
    //   cyan track-insertion line (with NO main-track gray placeholder!) + side-by-side `50px` dark-teal
    //   ghost clip bars separated by a `1px` seam gap, each with its own clipped filename pill.
    if let (Some(media_id), Some(p)) = (drag_media, pointer) {
        let drag_ids: Vec<u64> = if ui_state.dragging_media_ids.is_empty() {
            vec![media_id]
        } else {
            ui_state.dragging_media_ids.clone()
        };
        let drag_items: Vec<(f64, String)> = drag_ids
            .iter()
            .filter_map(|&id| {
                let asset = state.media_by_id(id)?;
                let (in_r, out_r) = ui_state
                    .media_trim_ranges
                    .get(&id)
                    .copied()
                    .unwrap_or((0.0, 1.0));
                let dur = (f64::from(out_r - in_r) * asset.duration_secs).max(0.1);
                Some((dur, asset.file_name.clone()))
            })
            .collect();
        if !drag_items.is_empty() {
            let durs: Vec<f64> = drag_items.iter().map(|(d, _)| *d).collect();
            let total_dur: f64 = durs.iter().sum();
            let target = compute_timeline_drag_target(p, origin_x, px_per_sec, total_dur, &stack, state);
            ui_state.pending_timeline_drop = Some(target);

            let ghost_x = match target {
                TimelineDragTarget::ExistingTrack { track_index: 0, .. } => (p.x - 2.0).round(),
                _ if target.snap_line_x().is_some() => {
                    (origin_x + (target.start_secs() as f32) * px_per_sec).round()
                }
                _ => (p.x - 2.0).round(),
            };
            let ghost_y = (p.y - 36.0).round();
            let ghost_rects = compute_multi_drag_segment_rects(
                ghost_x,
                ghost_y,
                TIMELINE_DRAG_GHOST_H,
                &durs,
                px_per_sec,
                1.0,
            );

            ui.scope_builder(egui::UiBuilder::new().max_rect(canvas_clip), |ui| {
                ui.set_clip_rect(canvas_clip);
                match target {
                    TimelineDragTarget::ExistingTrack { placeholder_rect, .. } => {
                        let slot_rects = if durs.len() == 1 {
                            vec![placeholder_rect]
                        } else {
                            compute_multi_drag_segment_rects(
                                placeholder_rect.min.x,
                                placeholder_rect.min.y,
                                placeholder_rect.height(),
                                &durs,
                                px_per_sec,
                                0.0,
                            )
                        };
                        for slot in slot_rects {
                            ui.painter().rect(
                                slot,
                                CornerRadius::same(4),
                                Color32::from_rgb(0x3A, 0x3A, 0x3A),
                                Stroke::new(1.0, Color32::from_rgb(0x40, 0x40, 0x40)),
                                StrokeKind::Inside,
                            );
                        }
                    }
                    TimelineDragTarget::InsertOverlayTrack { insert_line_y, .. } => {
                        let soft = Color32::from_rgba_unmultiplied(0x00, 0x4D, 0x52, 90);
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(canvas_clip.min.x, insert_line_y - 1.0),
                                Vec2::new(canvas_clip.width(), 3.0),
                            ),
                            CornerRadius::ZERO,
                            soft,
                        );
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(canvas_clip.min.x, insert_line_y),
                                Vec2::new(canvas_clip.width(), 1.5),
                            ),
                            CornerRadius::ZERO,
                            Color32::from_rgb(0x00, 0x4D, 0x52),
                        );
                    }
                }
                if let Some(sx) = target.snap_line_x() {
                    if sx >= canvas_clip.min.x && sx <= canvas_clip.max.x {
                        ui.painter().rect_filled(
                            Rect::from_min_size(
                                Pos2::new(sx, canvas_clip.min.y),
                                Vec2::new(1.5, canvas_clip.height()),
                            ),
                            CornerRadius::ZERO,
                            Color32::from_rgb(0x00, 0x4D, 0x52),
                        );
                    }
                }

                // `MainTimeLineFollowSegments.qml` L100-130 & L218-255 (`50px` tall `#014A51`, `r=4`,
                // top-left `14px` pill `leftMargin: 4`, `top + 2`, `OverlineRegular10` `#F0F0F0`).
                let ghost_bg = Color32::from_rgba_unmultiplied(0x01, 0x4A, 0x51, 242);
                let pill_bg = Color32::from_rgb(0x1A, 0x5F, 0x64);
                let pill_fg = Color32::from_rgb(0xF0, 0xF0, 0xF0);
                for (ghost, (_, file_name)) in ghost_rects.into_iter().zip(drag_items.iter()) {
                    ui.painter().rect_filled(ghost, CornerRadius::same(4), ghost_bg);
                    let max_pill_w = (ghost.width() - 8.0).max(0.0);
                    if max_pill_w >= 8.0 {
                        let tw = cleartype_text.measure_width(
                            ui,
                            file_name,
                            10.0,
                            CtWeight::Regular,
                            pill_fg,
                            pill_bg,
                        );
                        let pill = Rect::from_min_size(
                            Pos2::new(ghost.min.x + 4.0, ghost.min.y + 2.0),
                            Vec2::new((tw + 6.0).round().min(max_pill_w).max(8.0), 14.0),
                        );
                        ui.painter().rect_filled(pill, CornerRadius::same(2), pill_bg);
                        let pill_clip = pill.intersect(canvas_clip);
                        if pill_clip.is_positive() {
                            ui.scope_builder(egui::UiBuilder::new().max_rect(pill_clip), |ui| {
                                ui.set_clip_rect(pill_clip);
                                cleartype_text.paint_left_center_w(
                                    ui,
                                    Pos2::new(pill.min.x + 3.0, pill.center().y.round()),
                                    file_name,
                                    10.0,
                                    CtWeight::Regular,
                                    pill_fg,
                                    pill_bg,
                                );
                            });
                        }
                    }
                }
            });
        }
    }

    // Right-edge draggable vertical scrollbar when overlay tracks exceed viewport height (`MainTimeLine.qml`).
    if stack.max_scroll_y > 0.5 {
        let vsb_track = Rect::from_min_max(
            Pos2::new(panel_rect.max.x - 5.0, canvas.header_divider.min.y + 2.0),
            Pos2::new(panel_rect.max.x - 1.0, (canvas.scrollbar_rect.min.y - 4.0).max(canvas.header_divider.min.y + 26.0)),
        );
        let vp_h = (canvas_clip.height()).max(40.0);
        let ratio = (vp_h / (vp_h + stack.max_scroll_y)).clamp(0.15, 0.92);
        let thumb_h = (vsb_track.height() * ratio)
            .max(24.0)
            .min(vsb_track.height())
            .round();
        let travel = (vsb_track.height() - thumb_h).max(1.0);
        let frac = (ui_state.timeline_scroll_y / stack.max_scroll_y).clamp(0.0, 1.0);
        let thumb_rect = Rect::from_min_size(
            Pos2::new(vsb_track.min.x, (vsb_track.min.y + frac * travel).round()),
            Vec2::new(vsb_track.width(), thumb_h),
        );
        let vsb_resp = ui.interact(
            vsb_track.expand2(Vec2::new(3.0, 0.0)),
            egui::Id::NULL.with("ed_tl_vscroll"),
            Sense::click_and_drag(),
        );
        if vsb_resp.dragged() {
            ui_state.timeline_scroll_y = (ui_state.timeline_scroll_y
                + vsb_resp.drag_delta().y / travel * stack.max_scroll_y)
                .clamp(0.0, stack.max_scroll_y);
        } else if vsb_resp.clicked() {
            if let Some(p) = vsb_resp.interact_pointer_pos() {
                let f = ((p.y - vsb_track.min.y - thumb_h * 0.5) / travel).clamp(0.0, 1.0);
                ui_state.timeline_scroll_y = f * stack.max_scroll_y;
            }
        }
        let vsb_col = if vsb_resp.hovered() || vsb_resp.dragged() {
            Color32::from_rgb(0x7D, 0x7D, 0x7D)
        } else {
            Color32::from_rgb(0x46, 0x46, 0x46)
        };
        ui.painter().rect_filled(thumb_rect, CornerRadius::same(2), vsb_col);
    }

    (over_any_clip, header_tip)
}

/// Exact CapCut 9.9 `SegmentKeyFrameAudioLine::volumeToYPosition` (`VECreator.dll` `0x182a0b460`):
/// maps `volume_db` in `[-60.0, +20.0]` logarithmically onto `[strip_h, 0.0]` via `(H + 1) - (H + 1)^t`.
fn volume_db_to_y(volume_db: f32, strip_h: f32) -> f32 {
    let h = strip_h.max(1.0);
    let min_db = capcut_core::editor::VOLUME_DB_MIN;
    let max_db = capcut_core::editor::VOLUME_DB_MAX;
    let t = ((volume_db.clamp(min_db, max_db) - min_db) / (max_db - min_db)).clamp(0.0, 1.0);
    let base = h + 1.0;
    (base - base.powf(t)).clamp(0.0, h)
}

/// Exact inverse `SegmentKeyFrameAudioLine::yPositionToVolume` (`VECreator.dll` `0x182a0b530`):
/// maps local strip Y in `[0.0, strip_h]` back onto `volume_db` in `[+20.0, -60.0]`.
fn y_to_volume_db(local_y: f32, strip_h: f32) -> f32 {
    let h = strip_h.max(1.0);
    let min_db = capcut_core::editor::VOLUME_DB_MIN;
    let max_db = capcut_core::editor::VOLUME_DB_MAX;
    let y = local_y.clamp(0.0, h);
    let base = h + 1.0;
    let t = ((h - y + 1.0).ln() / base.ln()).clamp(0.0, 1.0);
    (min_db + t * (max_db - min_db)).clamp(min_db, max_db)
}

/// Exact CapCut 9.9 `MainTimeLineSegmentVideo.qml` L1683 + `VECreator.dll` `0x182a08a92` (`'f', 1`)
/// volume line tooltip label: `"-∞dB"` at `-60.0dB`, `"0.0dB"` at zero, else `"{:.1}dB"`.
fn format_volume_db_tip(volume_db: f32) -> String {
    let rounded = (volume_db.clamp(
        capcut_core::editor::VOLUME_DB_MIN,
        capcut_core::editor::VOLUME_DB_MAX,
    ) * 10.0)
        .round()
        / 10.0;
    if rounded <= capcut_core::editor::VOLUME_DB_MIN + 0.05 {
        "-∞dB".to_owned()
    } else if rounded.abs() < 0.05 {
        "0.0dB".to_owned()
    } else {
        format!("{rounded:.1}dB")
    }
}

/// Exact CapCut 9.9 `SoundWaveRenderer` colors (`VECreator.dll` + pixel-sampled live CapCut):
/// background `#004D52`, normal bar teal `#00777E`, peak warning amber-orange `#F08A34`, and
/// over-limit clipping red `#EA3223`.
const WAVE_STRIP_BG: Color32 = Color32::from_rgb(0x00, 0x4D, 0x52);
const WAVE_BAR_TEAL: Color32 = Color32::from_rgb(0x00, 0x77, 0x7E);
const WAVE_BAR_WARN_ORANGE: Color32 = Color32::from_rgb(0xF0, 0x8A, 0x34);
const WAVE_BAR_CLIP_RED: Color32 = Color32::from_rgb(0xEA, 0x32, 0x23);

/// CapCut 9.9 `SoundWaveRenderer` (`VECreator.dll` `0x181eba29f–0x181eba39a`, `.data` `0x18f57fde0..0x18f57fdf4`:
/// `max_db = +2.0`, `warn_db = -2.0`, `ref_db = -6.0`, `min_db = -50.0`, `gamma = 2.0`):
/// computes `(teal_px, orange_px, red_px)` stacked from the bottom of a waveform strip of height `strip_h`
/// for a scaled linear peak `amp = raw_peak * volume_linear_gain`.
fn compute_waveform_bar_zones(amp: f32, strip_h: f32) -> (f32, f32, f32) {
    let h = strip_h.floor();
    if amp <= 1e-4 || h < 1.0 {
        return (0.0, 0.0, 0.0);
    }
    const MIN_DB: f32 = -50.0;
    const REF_DB: f32 = -6.0;
    const MAX_DB: f32 = 2.0;
    const REF_SPAN: f32 = REF_DB - MIN_DB; // 44.0
    const MAX_SPAN: f32 = MAX_DB - MIN_DB; // 52.0
    const TEAL_FRAC: f32 = REF_SPAN / MAX_SPAN; // 44 / 52 ≈ 0.84615

    let db = (20.0 * amp.log10()).clamp(MIN_DB, MAX_DB);
    if db <= MIN_DB + 1e-4 {
        return (0.0, 0.0, 0.0);
    }
    let norm = ((db - MIN_DB) / REF_SPAN).max(0.0);
    let ratio = (norm * norm * TEAL_FRAC).clamp(0.0, 1.0);
    let total_px = (ratio * h).round().clamp(1.0, h);
    if h < 4.0 {
        return (total_px, 0.0, 0.0);
    }
    // Exact CapCut `VECreator.dll` `0x181ebc862–0x181ebc937` `[-50..-6] : [-6..-2] : [-2..+2]` (`44 : 4 : 4`)
    // pixel bands: on `16px` strip -> `14px` teal (`#00777E`), `1px` orange (`#F08A34`), `1px` red (`#EA3223`).
    let red_band = (h * (4.0 / MAX_SPAN)).round().max(1.0);
    let teal_cap = (h * TEAL_FRAC).round().clamp(1.0, (h - red_band - 1.0).max(1.0));
    let orange_cap = (h - red_band).max(teal_cap);

    let teal_px = total_px.min(teal_cap);
    let orange_px = (total_px - teal_px).clamp(0.0, (orange_cap - teal_cap).max(0.0));
    let red_px = (total_px - teal_px - orange_px).max(0.0);
    (teal_px, orange_px, red_px)
}

/// Appends one unfeathered pixel-aligned solid quad into `mesh` (matching CapCut's `QSGSoundWaveNode`
/// GPU geometry). Required for `1×1` px orange (`#F08A34`) and red (`#EA3223`) waveform peak tips
/// because `epaint`'s feathered `rect_filled` shrinks `1×1` rects inward by `0.5px` on all 4 sides,
/// collapsing their inner quad to zero area and causing 0 pixels to rasterize on the GPU.
#[inline]
fn push_crisp_quad(mesh: &mut egui::Mesh, rect: Rect, color: Color32) {
    let base = mesh.vertices.len() as u32;
    mesh.colored_vertex(rect.left_top(), color);
    mesh.colored_vertex(rect.right_top(), color);
    mesh.colored_vertex(rect.right_bottom(), color);
    mesh.colored_vertex(rect.left_bottom(), color);
    mesh.add_triangle(base, base + 1, base + 2);
    mesh.add_triangle(base, base + 2, base + 3);
}

const TIMELINE_CLIP_HEAD_H: f32 = 18.0; // `MainTimeLineSegmentVideo.qml` L2831-2833 (`topMargin: 2 + height: 16`), aligning thumbnail top with `Cover`.

/// Computes the strict clip rectangle for a timeline clip's `18px` caption band
/// (`MainTimeLineSegmentVideo.qml` L1366 `videoContent { clip: true; anchors.fill: parent }`),
/// ensuring filename and duration pills never overflow narrow or dragged clips.
#[inline]
fn compute_timeline_clip_head_clip_rect(head: Rect, parent_clip: Rect) -> Rect {
    head.intersect(parent_clip)
}

/// Paints one Timeline video clip block (`MainTimeLineSegmentVideo.qml`): `#004D52` `18px` title bar
/// with `#1A5F64` filename + `HH:MM:SS:FF` timecode pills, tiled filmstrip, `#004D52` audio waveform strip
/// with `#00777E` / `#F08A34` / `#EA3223` peak-colored bars, and `SegmentKeyFrameAudioLine`.
#[allow(clippy::too_many_arguments)]
fn paint_timeline_clip(
    ui: &mut egui::Ui,
    rect: Rect,
    clip: &capcut_core::editor::TimelineClip,
    asset: &ImportedMediaAsset,
    px_per_sec: f32,
    waveform_size: AudioWaveformSize,
    track_muted: bool,
    vol_line_active: bool,
    selected: bool,
    ui_state: &EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let is_audio_only =
        clip.quick_tools.is_extracted_audio || asset.kind == MediaAssetKind::Audio;
    let wave_h = if is_audio_only {
        (rect.height() - TIMELINE_CLIP_HEAD_H).max(0.0)
    } else if clip.quick_tools.audio_extracted || asset.kind == MediaAssetKind::Photo {
        0.0
    } else {
        waveform_size.waveform_height_px(rect.height(), TIMELINE_CLIP_HEAD_H)
    };
    let strip_h = (rect.height() - TIMELINE_CLIP_HEAD_H - wave_h).max(0.0);
    let head_bg = if is_audio_only {
        Color32::from_rgb(0x16, 0x3D, 0x62)
    } else {
        WAVE_STRIP_BG
    };
    let pill_bg = if is_audio_only {
        Color32::from_rgb(0x21, 0x52, 0x7E)
    } else {
        Color32::from_rgb(0x1A, 0x5F, 0x64)
    };
    let wave_bg = head_bg;
    let head = Rect::from_min_size(rect.min, Vec2::new(rect.width(), TIMELINE_CLIP_HEAD_H));
    let strip = Rect::from_min_size(Pos2::new(rect.min.x, head.max.y), Vec2::new(rect.width(), strip_h));
    let wave = Rect::from_min_max(Pos2::new(rect.min.x, strip.max.y), rect.max);

    // `MainTimeLineSegmentVideo.qml` L2676 (`radius: viewModel.selected ? 0 : 4`): square corners
    // when selected so `L-L`/`R-L` outer 3px caps and 1px top/bottom bars meet with zero dark gap.
    let head_radius = if selected {
        CornerRadius::ZERO
    } else {
        CornerRadius { nw: 4, ne: 4, sw: 0, se: 0 }
    };
    let wave_radius = if selected {
        CornerRadius::ZERO
    } else {
        CornerRadius { nw: 0, ne: 0, sw: 4, se: 4 }
    };
    ui.painter().rect_filled(head, head_radius, head_bg);
    if strip_h > 0.5 {
        // Fill full strip band in `shadowBkg` teal (`#004D52`) so `frameContent`'s `1px` left/right
        // side margins (`MainTimeLineSegmentVideo.qml` L1453-1454) frame every seam crisply.
        ui.painter().rect_filled(strip, CornerRadius::ZERO, head_bg);
    }
    ui.painter().rect_filled(wave, wave_radius, wave_bg);

    // Title pills: `[filename]` `[HH:MM:SS:FF]` matching CapCut 10.0 (`MainTimeLineSegmentVideo.qml`
    // L1366 `videoContent { clip: true }` + L1711-1740 `captionItem` `leftMargin: 4`, `topMargin: 2`,
    // `pill_h: 14`, strictly clipped inside `head` so narrow or dragged clips never bleed out).
    let vis_clip = rect.intersect(ui.clip_rect());
    let vis_head = compute_timeline_clip_head_clip_rect(head, ui.clip_rect());
    if vis_head.is_positive() {
        ui.scope_builder(egui::UiBuilder::new().max_rect(vis_head), |ui| {
            ui.set_clip_rect(vis_head);
            let fg = Color32::from_rgb(0xF0, 0xF0, 0xF0);
            let tc = ImportedMediaAsset::format_timecode(clip.duration_secs(), asset.fps);
            let name_w =
                cleartype_text.measure_width(ui, &asset.file_name, 10.0, CtWeight::Regular, fg, pill_bg);
            let tc_w = cleartype_text.measure_width(ui, &tc, 10.0, CtWeight::Regular, fg, pill_bg);
            let pill_y = (head.min.y + 2.0).round();
            let pill_h = 14.0;
            let pill_left = (rect.min.x.max(vis_clip.min.x) + 4.0)
                .min((rect.max.x - name_w - 10.0).max(rect.min.x + 4.0))
                .round();
            if pill_left < vis_head.max.x {
                let name_pill = Rect::from_min_size(
                    Pos2::new(pill_left, pill_y),
                    Vec2::new((name_w + 6.0).round(), pill_h),
                );
                ui.painter().rect_filled(name_pill, CornerRadius::same(2), pill_bg);
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(name_pill.min.x + 3.0, name_pill.center().y.round()),
                    &asset.file_name,
                    10.0,
                    CtWeight::Regular,
                    fg,
                    pill_bg,
                );
                let tc_x = (name_pill.max.x + 4.0).round();
                if tc_x + 24.0 < rect.max.x && tc_x < vis_head.max.x {
                    let tc_pill = Rect::from_min_size(
                        Pos2::new(tc_x, pill_y),
                        Vec2::new((tc_w + 6.0).round(), pill_h),
                    );
                    ui.painter().rect_filled(tc_pill, CornerRadius::same(2), pill_bg);
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(tc_pill.min.x + 3.0, tc_pill.center().y.round()),
                        &tc,
                        10.0,
                        CtWeight::Regular,
                        fg,
                        pill_bg,
                    );
                }
            }
        });
    }

    // Filmstrip tiles sampled at their timeline position, inset `1px` on left & right (`frameContent`
    // `anchors.{left,right}Margin: 1` in `MainTimeLineSegmentVideo.qml` L1453-1454) and culled to visible bounds.
    let dur_src = asset.duration_secs.max(0.1);
    if strip_h > 1.0 && strip.width() > TIMELINE_CLIP_FRAME_SIDE_MARGIN * 2.0 {
        let strip_inner = Rect::from_min_max(
            Pos2::new(strip.min.x + TIMELINE_CLIP_FRAME_SIDE_MARGIN, strip.min.y),
            Pos2::new(strip.max.x - TIMELINE_CLIP_FRAME_SIDE_MARGIN, strip.max.y),
        );
        let vis_strip = strip_inner.intersect(ui.clip_rect());
        if vis_strip.is_positive() {
            let painter = ui.painter().with_clip_rect(vis_strip);
            painter.rect_filled(vis_strip, CornerRadius::ZERO, Color32::from_rgb(0x0E, 0x3C, 0x40));
            if let Some(tex) = ui_state.media_filmstrips.get(&asset.id) {
                let ts = tex.resolution_vec2();
                let tiles = 8.0_f32;
                let tile_w = (strip_h * (ts.x / tiles) / ts.y.max(1.0)).max(8.0);
                let mut k = ((vis_strip.min.x - strip_inner.min.x) / tile_w).floor().max(0.0);
                while strip_inner.min.x + k * tile_w < vis_strip.max.x {
                    let x = (strip_inner.min.x + k * tile_w).round();
                    let t = clip.trim_in_secs + f64::from((k + 0.5) * tile_w / px_per_sec.max(0.01));
                    let frac = (t / dur_src).clamp(0.0, 0.999) as f32;
                    let idx = (frac * tiles).floor();
                    let tile_uv = Rect::from_min_max(
                        Pos2::new(idx / tiles, 0.0),
                        Pos2::new((idx + 1.0) / tiles, 1.0),
                    );
                    painter.image(
                        tex.id(),
                        Rect::from_min_size(Pos2::new(x, strip_inner.min.y), Vec2::new(tile_w.ceil(), strip_h)),
                        tile_uv,
                        Color32::WHITE,
                    );
                    k += 1.0;
                }
            } else if let Some(tex) = ui_state.media_textures.get(&asset.id) {
                let ts = tex.resolution_vec2();
                let tile_w = (strip_h * ts.x / ts.y.max(1.0)).max(8.0);
                let first_k = ((vis_strip.min.x - strip_inner.min.x) / tile_w).floor().max(0.0);
                let mut x = strip_inner.min.x + first_k * tile_w;
                while x < vis_strip.max.x {
                    painter.image(
                        tex.id(),
                        Rect::from_min_size(Pos2::new(x.round(), strip_inner.min.y), Vec2::new(tile_w.ceil(), strip_h)),
                        Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
                        Color32::WHITE,
                    );
                    x += tile_w;
                }
            }
        }
    }

    // Real PCM peak waveform bars scaled dynamically by `clip.volume_linear_gain()` using CapCut 9.9
    // `SoundWaveRenderer` dBFS curve + `#00777E` (teal) / `#F08A34` (amber-orange) / `#EA3223` (clip red)
    // peak zones (`VECreator.dll` `0x181eba29f–0x181eba39a`), plus `SegmentKeyFrameAudioLine`.
    if wave.height() > 2.0 {
        let vis_wave = wave.intersect(ui.clip_rect());
        if vis_wave.is_positive() {
            let wpainter = ui.painter().with_clip_rect(vis_wave);
            let gain = clip.volume_linear_gain();
            if let Some(peaks) = ui_state.media_waveforms.get(&asset.id).filter(|p| !p.is_empty()) {
                let bar_alpha = if track_muted { 77 } else { 255 };
                let teal_col = Color32::from_rgba_unmultiplied(
                    WAVE_BAR_TEAL.r(),
                    WAVE_BAR_TEAL.g(),
                    WAVE_BAR_TEAL.b(),
                    bar_alpha,
                );
                let warn_col = Color32::from_rgba_unmultiplied(
                    WAVE_BAR_WARN_ORANGE.r(),
                    WAVE_BAR_WARN_ORANGE.g(),
                    WAVE_BAR_WARN_ORANGE.b(),
                    bar_alpha,
                );
                let clip_col = Color32::from_rgba_unmultiplied(
                    WAVE_BAR_CLIP_RED.r(),
                    WAVE_BAR_CLIP_RED.g(),
                    WAVE_BAR_CLIP_RED.b(),
                    bar_alpha,
                );
                let base_y = wave.max.y.round();
                let strip_h = (base_y - wave.min.y.round()).max(1.0);
                let start_step = (((vis_wave.min.x - wave.min.x - 1.0) / 2.0).floor().max(0.0)) as u32;
                let mut dx = 1.0 + (start_step as f32) * 2.0;
                let dx_end = (vis_wave.max.x - wave.min.x).min(wave.width() - 1.0);
                let mut wave_mesh = egui::Mesh::default();
                while dx < dx_end {
                    let t0 = clip.trim_in_secs + f64::from(dx / px_per_sec.max(0.01));
                    let t1 = clip.trim_in_secs + f64::from((dx + 2.0) / px_per_sec.max(0.01));
                    let f0 = (t0 / dur_src).clamp(0.0, 0.999999);
                    let f1 = (t1 / dur_src).clamp(f0, 1.0);
                    let pi0 = ((f0 * peaks.len() as f64).floor() as usize).min(peaks.len() - 1);
                    let pi_end = ((f1 * peaks.len() as f64).floor() as usize)
                        .max(pi0 + 1)
                        .min(peaks.len());
                    let mut raw_peak = peaks[pi0];
                    for &p in &peaks[(pi0 + 1)..pi_end] {
                        if p > raw_peak {
                            raw_peak = p;
                        }
                    }
                    let (teal_h, orange_h, red_h) = compute_waveform_bar_zones(raw_peak * gain, strip_h);
                    let x = (wave.min.x + dx).round();
                    if teal_h >= 1.0 {
                        let y_top = base_y - teal_h;
                        push_crisp_quad(
                            &mut wave_mesh,
                            Rect::from_min_max(Pos2::new(x, y_top), Pos2::new(x + 1.0, base_y)),
                            teal_col,
                        );
                    }
                    if orange_h >= 1.0 {
                        let y_bot = base_y - teal_h;
                        let y_top = y_bot - orange_h;
                        push_crisp_quad(
                            &mut wave_mesh,
                            Rect::from_min_max(Pos2::new(x, y_top), Pos2::new(x + 1.0, y_bot)),
                            warn_col,
                        );
                    }
                    if red_h >= 1.0 {
                        let y_bot = base_y - teal_h - orange_h;
                        let y_top = y_bot - red_h;
                        push_crisp_quad(
                            &mut wave_mesh,
                            Rect::from_min_max(Pos2::new(x, y_top), Pos2::new(x + 1.0, y_bot)),
                            clip_col,
                        );
                    }
                    dx += 2.0;
                }
                if !wave_mesh.is_empty() {
                    wpainter.add(egui::Shape::mesh(wave_mesh));
                }
            }
            if asset.kind != MediaAssetKind::Photo {
                // `SegmentKeyFrameAudioLine`: 1px white horizontal line (`opacity: 0.3` idle, `1.0` hover/drag).
                let line_y = (wave.min.y + volume_db_to_y(clip.volume_db, wave.height()))
                    .clamp(wave.min.y + 0.5, wave.max.y - 0.5);
                let line_alpha = if vol_line_active { 255 } else { 77 };
                let line_col = Color32::from_rgba_unmultiplied(255, 255, 255, line_alpha);
                wpainter.hline(vis_wave.min.x..=vis_wave.max.x, line_y, Stroke::new(1.0, line_col));
            }
        }
    }

    // Deactivated clip (`V`: `Activate/Deactivate clip`) dim overlay matching CapCut's muted dark veil.
    if clip.disabled {
        let dim_rect = rect.intersect(ui.clip_rect());
        if dim_rect.is_positive() {
            let dim_radius = if selected { CornerRadius::ZERO } else { CornerRadius::same(4) };
            ui.painter().rect_filled(
                dim_rect,
                dim_radius,
                Color32::from_rgba_unmultiplied(0x1B, 0x1B, 0x1C, 155),
            );
        }
    }
}

/// CapCut 9.9 expanded track header `...` (`Track settings`) popup (`TimeLineTrackHeader.qml`):
/// `Track height >` (`Short` / `Default` / `Tall`) & `Audio waveform size >` (`30%` / `60%` / `100%`).
fn show_track_more_menu_popup(
    ui: &egui::Ui,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let bounds = ui.ctx().content_rect();
    let popup_size = Vec2::new(148.0, 62.0);
    let popup_pos = Pos2::new(
        ui_state.track_more_anchor.x.clamp(bounds.min.x + 4.0, (bounds.max.x - popup_size.x - 4.0).max(4.0)).round(),
        ui_state.track_more_anchor.y.clamp(bounds.min.y + 4.0, (bounds.max.y - popup_size.y - 4.0).max(4.0)).round(),
    );
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
    let hover_bg = Color32::from_rgb(0x48, 0x48, 0x4A);
    let mut close = false;
    let mut sub_rect: Option<Rect> = None;

    egui::Area::new(egui::Id::NULL.with("ed_tl_track_more_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            paint_lv_menu_surface(ui.painter(), rect, 8);
            for (idx, label) in ["Track height", "Audio waveform size"].into_iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0 + (idx as f32) * 27.0),
                    Vec2::new(rect.width() - 8.0, 27.0),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_th_more_row", idx)), Sense::click());
                let active = resp.hovered() || ui_state.track_more_submenu == Some(idx);
                if resp.hovered() || resp.clicked() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui_state.track_more_submenu = Some(idx);
                }
                let rbg = if active {
                    ui.painter().rect_filled(row, CornerRadius::same(4), hover_bg);
                    hover_bg
                } else {
                    menu_bg
                };
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((row.min.x + 8.0).round(), row.center().y.round()),
                    label,
                    11.5,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    rbg,
                );
                ui.painter().image(
                    editor_icons.menu_sub_arrow.id(),
                    Rect::from_center_size(Pos2::new((row.max.x - 10.0).round(), row.center().y.round()), Vec2::new(6.0, 10.0)),
                    uv,
                    Color32::WHITE,
                );
            }
        });

    if let Some(sub_idx) = ui_state.track_more_submenu {
        let sub_size = Vec2::new(102.0, 89.0);
        let raw_y = popup_rect.min.y + (sub_idx as f32) * 27.0;
        let sub_pos = Pos2::new(
            (popup_rect.max.x + 6.0).min(bounds.max.x - sub_size.x - 4.0).round(),
            raw_y.clamp(bounds.min.y + 4.0, (bounds.max.y - sub_size.y - 4.0).max(4.0)).round(),
        );
        let srect = Rect::from_min_size(sub_pos, sub_size);
        sub_rect = Some(srect);

        egui::Area::new(egui::Id::NULL.with("ed_tl_track_more_sub"))
            .order(egui::Order::Foreground)
            .fixed_pos(sub_pos)
            .interactable(true)
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(sub_size, Sense::hover());
                paint_lv_menu_surface(ui.painter(), rect, 8);
                if sub_idx == 0 {
                    for (i, mode) in TrackHeightMode::ALL.into_iter().enumerate() {
                        let row = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0 + (i as f32) * 27.0),
                            Vec2::new(rect.width() - 8.0, 27.0),
                        );
                        let resp = ui.interact(row, egui::Id::NULL.with(("ed_th_height_opt", i)), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            ui.painter().rect_filled(row, CornerRadius::same(4), hover_bg);
                            hover_bg
                        } else {
                            menu_bg
                        };
                        if state.main_track.height_mode == mode {
                            ui.painter().image(
                                editor_icons.menu_check_cyan.id(),
                                Rect::from_center_size(Pos2::new(row.min.x + 13.0, row.center().y.round()), Vec2::splat(16.0)),
                                uv,
                                Color32::WHITE,
                            );
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new((row.min.x + 26.0).round(), row.center().y.round()),
                            mode.label(),
                            11.5,
                            CtWeight::Regular,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            rbg,
                        );
                        if resp.clicked() {
                            state.main_track.height_mode = mode;
                            close = true;
                        }
                    }
                } else {
                    for (i, sz) in AudioWaveformSize::ALL.into_iter().enumerate() {
                        let row = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0 + (i as f32) * 27.0),
                            Vec2::new(rect.width() - 8.0, 27.0),
                        );
                        let resp = ui.interact(row, egui::Id::NULL.with(("ed_th_wave_opt", i)), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            ui.painter().rect_filled(row, CornerRadius::same(4), hover_bg);
                            hover_bg
                        } else {
                            menu_bg
                        };
                        if state.main_track.waveform_size == sz {
                            ui.painter().image(
                                editor_icons.menu_check_cyan.id(),
                                Rect::from_center_size(Pos2::new(row.min.x + 13.0, row.center().y.round()), Vec2::splat(16.0)),
                                uv,
                                Color32::WHITE,
                            );
                        }
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new((row.min.x + 26.0).round(), row.center().y.round()),
                            sz.label(),
                            11.5,
                            CtWeight::Regular,
                            rgb(EditorPalette::TEXT_PRIMARY),
                            rbg,
                        );
                        if resp.clicked() {
                            state.main_track.waveform_size = sz;
                            close = true;
                        }
                    }
                }
            });
    }

    let in_any = |p: Pos2| popup_rect.contains(p) || sub_rect.is_some_and(|r| r.contains(p));
    if ui.input(|i| i.pointer.interact_pos().is_some_and(in_any)) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        (i.pointer.primary_pressed() || i.pointer.secondary_pressed())
            && i.pointer.interact_pos().is_some_and(|p| !in_any(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.track_more_menu_open = false;
        ui_state.track_more_submenu = None;
    }
}

/// CapCut 9.9 folded populated track header `...` popup (`TimeLineTrackHeader.qml` L123-148):
/// `Lock track`, `Hide track`, `Mute track` (`frame_036.png`).
fn show_track_fold_menu_popup(
    ui: &egui::Ui,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let bounds = ui.ctx().content_rect();
    let popup_size = Vec2::new(176.0, 89.0);
    let popup_pos = Pos2::new(
        ui_state.track_fold_anchor.x.clamp(bounds.min.x + 4.0, (bounds.max.x - popup_size.x - 4.0).max(4.0)).round(),
        ui_state.track_fold_anchor.y.clamp(bounds.min.y + 4.0, (bounds.max.y - popup_size.y - 4.0).max(4.0)).round(),
    );
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
    let hover_bg = Color32::from_rgb(0x48, 0x48, 0x4A);
    let mut close = false;

    let labels = [
        if state.main_track.locked { "Unlock track" } else { "Lock track" },
        if state.main_track.hidden { "Show track" } else { "Hide track" },
        if state.main_track.muted { "Unmute track" } else { "Mute track" },
    ];

    egui::Area::new(egui::Id::NULL.with("ed_tl_track_fold_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            paint_lv_menu_surface(ui.painter(), rect, 8);
            for (idx, label) in labels.into_iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0 + (idx as f32) * 27.0),
                    Vec2::new(rect.width() - 8.0, 27.0),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_th_fold_row", idx)), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(row, CornerRadius::same(4), hover_bg);
                    hover_bg
                } else {
                    menu_bg
                };
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((row.min.x + 12.0).round(), row.center().y.round()),
                    label,
                    11.5,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    rbg,
                );
                if resp.clicked() {
                    handle_track_header_toggle(state, ui_state, 0, (idx + 1) as u8, ui.ctx());
                    close = true;
                }
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        (i.pointer.primary_pressed() || i.pointer.secondary_pressed())
            && i.pointer.interact_pos().is_some_and(|p| !popup_rect.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.track_fold_menu_open = false;
    }
}

/// Resolves the exact CapCut 9.9 REA `24×24` icon texture for each `TimelineSelectTool`.
fn select_tool_icon(
    editor_icons: &EditorIconTextures,
    tool: TimelineSelectTool,
) -> &egui::TextureHandle {
    match tool {
        TimelineSelectTool::Select => &editor_icons.tl_select,
        TimelineSelectTool::Split => &editor_icons.tl_mode_split,
        TimelineSelectTool::SelectLeftward => &editor_icons.tl_mode_select_left,
        TimelineSelectTool::SelectRightward => &editor_icons.tl_mode_select_right,
    }
}

/// Exact CapCut 10.0 Timeline left-toolbar geometry (`MainTimeLineToolBar.qml`:
/// `toolHeaderButtons` + scrollable `leftTabBar` + `leftSwitchBtn`).
#[derive(Debug, Clone)]
struct TimelineLeftToolbarLayout {
    add_btn: Rect,
    sep_1: Rect,
    select_combo: Rect,
    sep_2: Rect,
    viewport: Rect,
    item_rects: Vec<Rect>,
    #[cfg_attr(not(test), allow(dead_code))]
    content_width: f32,
    max_scroll: f32,
    max_wheel_scroll: f32,
    switch_btn: Option<Rect>,
}

/// Computes exact physical-pixel rects for `MainTimeLineToolBar.qml`'s dynamic left toolbar:
/// - `toolHeaderButtons`: `leftMargin: 4`, `spacing: 8`, `add (24)`, `sep (1×16)`, `IconComboBox (44×24)`, `sep (1×16)`
/// - `leftTabBar`: `leftMargin: 8`, `leftToolbarContent` `leftMargin: 8`, dynamic items (`24×24`
///   button or `1×16` separator) at `spacing: 12` (`contentWidth = leftToolbarContent.width` without
///   adding the `8px` left margin — exact `MainTimeLineToolBar.qml:303,313,772`)
/// - `leftSwitchBtn`: `32×32` `<`/`>` pill anchored to `currentDraftDescription.left` (`center.x - 30`) when overflowing.
fn compute_timeline_left_toolbar_layout(
    tb_rect: Rect,
    right_toolbar_min_x: f32,
    items: &[TimelineLeftItem],
    scroll_x: f32,
) -> TimelineLeftToolbarLayout {
    const HEADER_LEFT_MARGIN: f32 = 4.0;
    const HEADER_SPACING: f32 = 8.0;
    const BTN: f32 = 24.0;
    const COMBO_W: f32 = 44.0;
    const ITEM_SPACING: f32 = 12.0;
    const SWITCH_W: f32 = 32.0;

    let btn_y = (tb_rect.min.y + 4.0).round();
    let sep_y = (tb_rect.min.y + 8.0).round();
    let mut x = (tb_rect.min.x + HEADER_LEFT_MARGIN).round();

    let add_btn = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    x += BTN + HEADER_SPACING;

    let sep_1 = Rect::from_min_size(Pos2::new(x, sep_y), Vec2::new(1.0, 16.0));
    x += 1.0 + HEADER_SPACING;

    let select_combo = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::new(COMBO_W, BTN));
    x += COMBO_W + HEADER_SPACING;

    let sep_2 = Rect::from_min_size(Pos2::new(x, sep_y), Vec2::new(1.0, 16.0));
    let left_tab_min_x = (sep_2.max.x + 8.0).round();

    let items_sum: f32 = items.iter().map(|it| it.width_px()).sum();
    let content_width = items_sum + (items.len().saturating_sub(1) as f32) * ITEM_SPACING;

    // `leftSwitchBtn` anchors to `currentDraftDescription.left` (`center.x - 30`), never crossing `right_tb`.
    let center_limit = (tb_rect.center().x - 30.0)
        .min(right_toolbar_min_x - 12.0)
        .max(left_tab_min_x + 48.0)
        .round();
    let available_no_switch = center_limit - left_tab_min_x;
    let needs_switch = content_width > available_no_switch;

    let (viewport_max_x, switch_btn) = if needs_switch {
        let sw_min_x = (center_limit - SWITCH_W).max(left_tab_min_x + 24.0).round();
        let sw = Rect::from_min_size(
            Pos2::new(sw_min_x, tb_rect.min.y.round()),
            Vec2::new(SWITCH_W, tb_rect.height()),
        );
        (sw.min.x, Some(sw))
    } else {
        (center_limit, None)
    };
    let viewport = Rect::from_min_max(
        Pos2::new(left_tab_min_x, tb_rect.min.y),
        Pos2::new(viewport_max_x, tb_rect.max.y),
    );

    // Exact QML `leftSwitchBtn` toggle max (`contentWidth - viewport.width`), plus `+8px` wheel headroom
    // so mouse-wheel scrolling can reveal the final button's right edge cleanly if desired.
    let max_scroll = if needs_switch {
        (content_width - viewport.width()).max(0.0).round()
    } else {
        0.0
    };
    let max_wheel_scroll = if needs_switch {
        (content_width + 8.0 - viewport.width()).max(0.0).round()
    } else {
        0.0
    };
    let clamped_scroll = if needs_switch {
        scroll_x.clamp(0.0, max_wheel_scroll).round()
    } else {
        0.0
    };

    let mut item_rects = Vec::with_capacity(items.len());
    let mut cursor_x = (left_tab_min_x + 8.0 - clamped_scroll).round();
    for &item in items {
        let w = item.width_px();
        let rect = if matches!(item, TimelineLeftItem::Separator) {
            Rect::from_min_size(Pos2::new(cursor_x, sep_y), Vec2::new(w, 16.0))
        } else {
            Rect::from_min_size(Pos2::new(cursor_x, btn_y), Vec2::splat(BTN))
        };
        item_rects.push(rect);
        cursor_x += w + ITEM_SPACING;
    }

    TimelineLeftToolbarLayout {
        add_btn,
        sep_1,
        select_combo,
        sep_2,
        viewport,
        item_rects,
        content_width,
        max_scroll,
        max_wheel_scroll,
        switch_btn,
    }
}

/// Paints a CapCut 10.0 `MainTimelineToolbarPopup.qml` `#303030` surface (`r=4`, double border
/// `0.5px #000000` outer + `0.5px #3E3E40` inner + subtle drop shadow).
fn paint_toolbar_popup_surface(painter: &egui::Painter, rect: Rect) {
    painter.rect_filled(
        rect.expand(3.0).translate(Vec2::new(0.0, 2.0)),
        CornerRadius::same(6),
        Color32::from_rgba_unmultiplied(0, 0, 0, 56),
    );
    painter.rect_filled(rect, CornerRadius::same(4), Color32::from_rgb(0x30, 0x30, 0x30));
    painter.rect_stroke(
        rect,
        CornerRadius::same(4),
        Stroke::new(1.0, Color32::from_rgb(0x14, 0x14, 0x15)),
        StrokeKind::Outside,
    );
    painter.rect_stroke(
        rect.shrink(0.5),
        CornerRadius::same(4),
        Stroke::new(1.0, Color32::from_rgb(0x3E, 0x3E, 0x40)),
        StrokeKind::Inside,
    );
}

/// Paints a CapCut `12×12` checkbox inside `MainTimelineToolbarPopup.qml` (`#00C1CD` checked + SVG
/// checkmark, or `#303030` fill with `#666668` stroke unchecked).
fn paint_popup_checkbox(
    painter: &egui::Painter,
    box_rect: Rect,
    checked: bool,
    editor_icons: &EditorIconTextures,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    if checked {
        painter.rect_filled(box_rect, CornerRadius::same(2), rgb(EditorPalette::BRAND_CYAN));
        painter.image(editor_icons.checkbox_checked.id(), box_rect, uv, Color32::WHITE);
    } else {
        painter.rect_filled(box_rect, CornerRadius::same(2), Color32::from_rgb(0x30, 0x30, 0x30));
        painter.rect_stroke(
            box_rect,
            CornerRadius::same(2),
            Stroke::new(1.0, Color32::from_rgb(0x66, 0x66, 0x6A)),
            StrokeKind::Inside,
        );
    }
}

/// Paints an interactive horizontal slider row inside `MainTimelineToolbarPopup.qml`
/// (e.g., `Feather`, `Expand`, `Intensity`). Returns `Some(new_val)` when dragged/clicked.
#[allow(clippy::too_many_arguments)]
fn paint_popup_slider_row(
    ui: &mut egui::Ui,
    id: &str,
    row_rect: Rect,
    label: &str,
    value: i32,
    min_val: i32,
    max_val: i32,
    cleartype_text: &mut ClearTypeTextCache,
) -> Option<i32> {
    let bg = Color32::from_rgb(0x30, 0x30, 0x30);
    let fg = Color32::from_rgb(0xD8, 0xD8, 0xDC);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(row_rect.min.x + 12.0, row_rect.center().y.round()),
        label,
        11.0,
        CtWeight::Regular,
        fg,
        bg,
    );
    let val_str = value.to_string();
    let val_w = cleartype_text.measure_width(ui, &val_str, 11.0, CtWeight::Regular, fg, bg);
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((row_rect.max.x - 12.0 - val_w).round(), row_rect.center().y.round()),
        &val_str,
        11.0,
        CtWeight::Regular,
        fg,
        bg,
    );
    let track_min_x = (row_rect.min.x + 68.0).round();
    let track_max_x = (row_rect.max.x - 42.0).round();
    let track_y = row_rect.center().y.round();
    let track_rect = Rect::from_min_max(
        Pos2::new(track_min_x, track_y - 8.0),
        Pos2::new(track_max_x, track_y + 8.0),
    );
    let resp = ui.interact(track_rect, egui::Id::NULL.with(id), Sense::click_and_drag());
    if resp.hovered() || resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let span = (max_val - min_val).max(1) as f32;
    let frac = ((value - min_val) as f32 / span).clamp(0.0, 1.0);
    let thumb_x = (track_min_x + frac * (track_max_x - track_min_x)).round();
    ui.painter().rect_filled(
        Rect::from_min_max(Pos2::new(track_min_x, track_y - 1.0), Pos2::new(track_max_x, track_y + 1.0)),
        CornerRadius::same(1),
        Color32::from_rgb(0x56, 0x56, 0x5A),
    );
    let active_x0 = if min_val < 0 {
        let zero_x = (track_min_x + ((-min_val) as f32 / span) * (track_max_x - track_min_x)).round();
        zero_x.min(thumb_x)
    } else {
        track_min_x
    };
    let active_x1 = if min_val < 0 {
        let zero_x = (track_min_x + ((-min_val) as f32 / span) * (track_max_x - track_min_x)).round();
        zero_x.max(thumb_x)
    } else {
        thumb_x
    };
    ui.painter().rect_filled(
        Rect::from_min_max(Pos2::new(active_x0, track_y - 1.0), Pos2::new(active_x1, track_y + 1.0)),
        CornerRadius::same(1),
        rgb(EditorPalette::BRAND_CYAN),
    );
    ui.painter().circle_filled(Pos2::new(thumb_x, track_y), 5.0, Color32::WHITE);

    if resp.clicked() || resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let t = ((pos.x - track_min_x) / (track_max_x - track_min_x).max(1.0)).clamp(0.0, 1.0);
            let next = (min_val as f32 + t * span).round() as i32;
            if next != value {
                return Some(next.clamp(min_val, max_val));
            }
        }
    }
    None
}

/// Interactive CapCut Desktop 10.0 `MainTimelineToolbarPopup.qml` hover/click popup rendered
/// below the active left-toolbar button (`#303030`, `r=4`, double border `#000`/`#3E3E40`).
#[allow(clippy::too_many_arguments)]
fn show_left_toolbar_hover_popup(
    ui: &egui::Ui,
    item: TimelineLeftItem,
    anchor: Rect,
    tb_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    now: f64,
) {
    let qt = state
        .selected_timeline_clip()
        .map(|c| c.quick_tools)
        .unwrap_or_default();
    let (popup_w, popup_h): (f32, f32) = match item {
        TimelineLeftItem::MoreActions => (160.0, 152.0),
        TimelineLeftItem::RemoveBackground => {
            if qt.auto_removal { (240.0, 114.0) } else { (240.0, 88.0) }
        }
        TimelineLeftItem::AutoAdjust => {
            if qt.auto_adjust { (240.0, 82.0) } else { (240.0, 88.0) }
        }
        TimelineLeftItem::EnhanceVisuals => (240.0, 116.0),
        TimelineLeftItem::ExtractAudio => {
            if qt.vocal_isolation { (240.0, 150.0) } else { (240.0, 116.0) }
        }
        TimelineLeftItem::EnhanceAudio => (240.0, 152.0),
        TimelineLeftItem::AutoMarkBeats => (240.0, 152.0),
        TimelineLeftItem::VocalIsolation => {
            if qt.vocal_isolation { (240.0, 118.0) } else { (240.0, 88.0) }
        }
        TimelineLeftItem::NormalizeLoudness
        | TimelineLeftItem::EnhanceVoice
        | TimelineLeftItem::ReduceNoise
        | TimelineLeftItem::EnhanceQuality => (240.0, 88.0),
        TimelineLeftItem::AiExtend | TimelineLeftItem::AiEdit | TimelineLeftItem::SplitScenes => {
            (240.0, 74.0)
        }
        _ => return,
    };

    let win = ui.ctx().content_rect();
    let px = anchor
        .min
        .x
        .clamp(win.min.x + 8.0, (win.max.x - popup_w - 8.0).max(win.min.x + 8.0))
        .round();
    let below_y = (tb_rect.max.y + 2.0).round();
    let py = if below_y + popup_h <= win.max.y - 6.0 {
        below_y
    } else {
        (tb_rect.min.y - popup_h - 2.0).max(win.min.y + 6.0).round()
    };
    let popup_pos = Pos2::new(px, py);
    let popup_size = Vec2::new(popup_w, popup_h);
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let bg = Color32::from_rgb(0x30, 0x30, 0x30);
    let row_hover = Color32::from_rgb(0x42, 0x42, 0x45);
    let fg_primary = rgb(EditorPalette::TEXT_PRIMARY);
    let fg_muted = Color32::from_rgb(0x9A, 0x9A, 0xA0);
    let divider_col = Color32::from_rgb(0x3B, 0x3B, 0x3E);
    let mut close_now = false;

    egui::Area::new(egui::Id::NULL.with("ed_tl_left_hover_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            paint_toolbar_popup_surface(ui.painter(), rect);

            match item {
                TimelineLeftItem::MoreActions => {
                    let rows: [(&str, &egui::TextureHandle, &str, bool); 4] = [
                        ("more_freeze", &editor_icons.tl_freeze, "Freeze", false),
                        ("more_reverse", &editor_icons.tl_reverse, "Reverse", qt.reversed),
                        ("more_mirror", &editor_icons.tl_mirror, "Mirror", qt.mirror_h),
                        ("more_rotate", &editor_icons.tl_rotate, "Rotate", false),
                    ];
                    for (idx, (rid, icon, label, active)) in rows.into_iter().enumerate() {
                        let rrect = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0 + (idx as f32) * 36.0),
                            Vec2::new(rect.width() - 8.0, 36.0),
                        );
                        let resp = ui.interact(rrect, egui::Id::NULL.with(rid), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            ui.painter().rect_filled(rrect, CornerRadius::same(4), row_hover);
                            row_hover
                        } else {
                            bg
                        };
                        let icon_rect = Rect::from_min_size(
                            Pos2::new(rrect.min.x + 8.0, rrect.min.y + 6.0),
                            Vec2::splat(24.0),
                        );
                        let tint = if active { rgb(EditorPalette::BRAND_CYAN) } else { Color32::WHITE };
                        ui.painter().image(icon.id(), icon_rect, uv, tint);
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(icon_rect.max.x + 8.0, rrect.center().y.round()),
                            label,
                            11.5,
                            CtWeight::Regular,
                            if active { rgb(EditorPalette::BRAND_CYAN) } else { fg_primary },
                            rbg,
                        );
                        if resp.clicked() {
                            match idx {
                                0 => {
                                    if state.freeze_selected_timeline_clip_at_playhead() {
                                        ui_state.reset_player_cache();
                                        ui_state.show_toast("Freeze frame inserted", now);
                                        close_now = true;
                                    }
                                }
                                1 => {
                                    if state.toggle_reverse_selected_timeline_clip() {
                                        ui_state.reset_player_cache();
                                    }
                                }
                                2 => {
                                    let _ = state.mirror_selected_timeline_clip();
                                }
                                3 => {
                                    let _ = state.rotate_selected_timeline_clip_90();
                                }
                                _ => {}
                            }
                        }
                    }
                }
                TimelineLeftItem::RemoveBackground => {
                    let hdr = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 36.0));
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(hdr.min.x + 12.0, hdr.center().y.round()),
                        "Remove background",
                        11.5,
                        CtWeight::SemiBold,
                        fg_primary,
                        bg,
                    );
                    let title_w = cleartype_text.measure_width(
                        ui,
                        "Remove background",
                        11.5,
                        CtWeight::SemiBold,
                        fg_primary,
                        bg,
                    );
                    ui.painter().image(
                        editor_icons.proj_vip_diamond.id(),
                        Rect::from_min_size(
                            Pos2::new((hdr.min.x + 16.0 + title_w).round(), (hdr.center().y - 7.0).round()),
                            Vec2::splat(14.0),
                        ),
                        uv,
                        Color32::WHITE,
                    );
                    let cb_rect = Rect::from_min_size(
                        Pos2::new(hdr.max.x - 24.0, (hdr.center().y - 6.0).round()),
                        Vec2::splat(12.0),
                    );
                    let cb_resp = ui.interact(cb_rect.expand(4.0), egui::Id::NULL.with("pop_ar_cb"), Sense::click());
                    if cb_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    paint_popup_checkbox(ui.painter(), cb_rect, qt.auto_removal, editor_icons);
                    if cb_resp.clicked() {
                        let _ = state.mutate_selected_clip_quick_tools(true, |q| q.auto_removal = !q.auto_removal);
                    }
                    ui.painter().rect_filled(
                        Rect::from_min_size(Pos2::new(rect.min.x + 12.0, hdr.max.y), Vec2::new(rect.width() - 24.0, 1.0)),
                        CornerRadius::ZERO,
                        divider_col,
                    );
                    if qt.auto_removal {
                        let r1 = Rect::from_min_size(Pos2::new(rect.min.x, hdr.max.y + 6.0), Vec2::new(rect.width(), 32.0));
                        if let Some(v) = paint_popup_slider_row(ui, "pop_ar_feather", r1, "Feather", i32::from(qt.auto_removal_feather), 0, 100, cleartype_text) {
                            let _ = state.mutate_selected_clip_quick_tools(false, |q| q.auto_removal_feather = v as u8);
                        }
                        let r2 = Rect::from_min_size(Pos2::new(rect.min.x, hdr.max.y + 38.0), Vec2::new(rect.width(), 32.0));
                        if let Some(v) = paint_popup_slider_row(ui, "pop_ar_expand", r2, "Expand", i32::from(qt.auto_removal_expand), -20, 20, cleartype_text) {
                            let _ = state.mutate_selected_clip_quick_tools(false, |q| q.auto_removal_expand = v as i8);
                        }
                    } else {
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(rect.min.x + 12.0, hdr.max.y + 18.0),
                            "Automatically detect human subjects",
                            11.0,
                            CtWeight::Regular,
                            fg_muted,
                            bg,
                        );
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(rect.min.x + 12.0, hdr.max.y + 34.0),
                            "and remove the background.",
                            11.0,
                            CtWeight::Regular,
                            fg_muted,
                            bg,
                        );
                    }
                }
                TimelineLeftItem::AutoAdjust => {
                    let hdr = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 36.0));
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(hdr.min.x + 12.0, hdr.center().y.round()),
                        "Auto adjust",
                        11.5,
                        CtWeight::SemiBold,
                        fg_primary,
                        bg,
                    );
                    let title_w = cleartype_text.measure_width(ui, "Auto adjust", 11.5, CtWeight::SemiBold, fg_primary, bg);
                    ui.painter().image(
                        editor_icons.proj_vip_diamond.id(),
                        Rect::from_min_size(
                            Pos2::new((hdr.min.x + 16.0 + title_w).round(), (hdr.center().y - 7.0).round()),
                            Vec2::splat(14.0),
                        ),
                        uv,
                        Color32::WHITE,
                    );
                    let cb_rect = Rect::from_min_size(
                        Pos2::new(hdr.max.x - 24.0, (hdr.center().y - 6.0).round()),
                        Vec2::splat(12.0),
                    );
                    let cb_resp = ui.interact(cb_rect.expand(4.0), egui::Id::NULL.with("pop_aa_cb"), Sense::click());
                    if cb_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    paint_popup_checkbox(ui.painter(), cb_rect, qt.auto_adjust, editor_icons);
                    if cb_resp.clicked() {
                        let _ = state.mutate_selected_clip_quick_tools(true, |q| q.auto_adjust = !q.auto_adjust);
                    }
                    ui.painter().rect_filled(
                        Rect::from_min_size(Pos2::new(rect.min.x + 12.0, hdr.max.y), Vec2::new(rect.width() - 24.0, 1.0)),
                        CornerRadius::ZERO,
                        divider_col,
                    );
                    if qt.auto_adjust {
                        let r1 = Rect::from_min_size(Pos2::new(rect.min.x, hdr.max.y + 6.0), Vec2::new(rect.width(), 34.0));
                        if let Some(v) = paint_popup_slider_row(ui, "pop_aa_int", r1, "Intensity", i32::from(qt.auto_adjust_intensity), 0, 100, cleartype_text) {
                            let _ = state.mutate_selected_clip_quick_tools(false, |q| q.auto_adjust_intensity = v as u8);
                        }
                    } else {
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(rect.min.x + 12.0, hdr.max.y + 18.0),
                            "Auto-adjust color, brightness, and",
                            11.0,
                            CtWeight::Regular,
                            fg_muted,
                            bg,
                        );
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(rect.min.x + 12.0, hdr.max.y + 34.0),
                            "contrast for balanced visuals.",
                            11.0,
                            CtWeight::Regular,
                            fg_muted,
                            bg,
                        );
                    }
                }
                TimelineLeftItem::EnhanceVisuals => {
                    let hdr = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 36.0));
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(hdr.min.x + 12.0, hdr.center().y.round()),
                        "Enhance visuals",
                        11.5,
                        CtWeight::SemiBold,
                        fg_primary,
                        bg,
                    );
                    ui.painter().rect_filled(
                        Rect::from_min_size(Pos2::new(rect.min.x + 12.0, hdr.max.y), Vec2::new(rect.width() - 24.0, 1.0)),
                        CornerRadius::ZERO,
                        divider_col,
                    );
                    let rows: [(&str, &str, bool, bool); 2] = [
                        ("pop_ev_stab", "Stabilize", qt.stabilize, false),
                        ("pop_ev_qual", "Enhance quality", qt.enhance_quality, true),
                    ];
                    for (idx, (rid, label, checked, is_pro)) in rows.into_iter().enumerate() {
                        let rrect = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, hdr.max.y + 4.0 + (idx as f32) * 36.0),
                            Vec2::new(rect.width() - 8.0, 36.0),
                        );
                        let resp = ui.interact(rrect, egui::Id::NULL.with(rid), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            ui.painter().rect_filled(rrect, CornerRadius::same(4), row_hover);
                            row_hover
                        } else {
                            bg
                        };
                        let cb = Rect::from_min_size(
                            Pos2::new(rrect.min.x + 8.0, (rrect.center().y - 6.0).round()),
                            Vec2::splat(12.0),
                        );
                        paint_popup_checkbox(ui.painter(), cb, checked, editor_icons);
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(cb.max.x + 8.0, rrect.center().y.round()),
                            label,
                            11.5,
                            CtWeight::Regular,
                            fg_primary,
                            rbg,
                        );
                        if is_pro {
                            let lw = cleartype_text.measure_width(ui, label, 11.5, CtWeight::Regular, fg_primary, rbg);
                            ui.painter().image(
                                editor_icons.proj_vip_diamond.id(),
                                Rect::from_min_size(
                                    Pos2::new((cb.max.x + 12.0 + lw).round(), (rrect.center().y - 7.0).round()),
                                    Vec2::splat(14.0),
                                ),
                                uv,
                                Color32::WHITE,
                            );
                        }
                        if resp.clicked() {
                            if idx == 0 {
                                let _ = state.mutate_selected_clip_quick_tools(true, |q| q.stabilize = !q.stabilize);
                            } else {
                                let _ = state.mutate_selected_clip_quick_tools(true, |q| q.enhance_quality = !q.enhance_quality);
                            }
                        }
                    }
                }
                TimelineLeftItem::ExtractAudio => {
                    let hdr = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 36.0));
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(hdr.min.x + 12.0, hdr.center().y.round()),
                        "Extract audio",
                        11.5,
                        CtWeight::SemiBold,
                        fg_primary,
                        bg,
                    );
                    ui.painter().rect_filled(
                        Rect::from_min_size(Pos2::new(rect.min.x + 12.0, hdr.max.y), Vec2::new(rect.width() - 24.0, 1.0)),
                        CornerRadius::ZERO,
                        divider_col,
                    );
                    let rows: [(&str, &str, bool, bool); 2] = [
                        ("pop_ea_extract", "Extract audio", qt.audio_extracted, false),
                        ("pop_ea_vocal", "Isolate voice", qt.vocal_isolation, true),
                    ];
                    for (idx, (rid, label, checked, is_pro)) in rows.into_iter().enumerate() {
                        let rrect = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, hdr.max.y + 4.0 + (idx as f32) * 36.0),
                            Vec2::new(rect.width() - 8.0, 36.0),
                        );
                        let resp = ui.interact(rrect, egui::Id::NULL.with(rid), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            ui.painter().rect_filled(rrect, CornerRadius::same(4), row_hover);
                            row_hover
                        } else {
                            bg
                        };
                        let cb = Rect::from_min_size(
                            Pos2::new(rrect.min.x + 8.0, (rrect.center().y - 6.0).round()),
                            Vec2::splat(12.0),
                        );
                        paint_popup_checkbox(ui.painter(), cb, checked, editor_icons);
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(cb.max.x + 8.0, rrect.center().y.round()),
                            label,
                            11.5,
                            CtWeight::Regular,
                            fg_primary,
                            rbg,
                        );
                        if is_pro {
                            let lw = cleartype_text.measure_width(ui, label, 11.5, CtWeight::Regular, fg_primary, rbg);
                            ui.painter().image(
                                editor_icons.proj_vip_diamond.id(),
                                Rect::from_min_size(
                                    Pos2::new((cb.max.x + 12.0 + lw).round(), (rrect.center().y - 7.0).round()),
                                    Vec2::splat(14.0),
                                ),
                                uv,
                                Color32::WHITE,
                            );
                        }
                        if resp.clicked() {
                            if idx == 0 {
                                if let Some(extracted) = state.extract_or_restore_audio_selected_clip() {
                                    ui_state.reset_player_cache();
                                    ui_state.show_toast(
                                        if extracted { "Audio extracted" } else { "Audio restored" },
                                        now,
                                    );
                                }
                            } else {
                                let _ = state.mutate_selected_clip_quick_tools(true, |q| q.vocal_isolation = !q.vocal_isolation);
                            }
                        }
                    }
                    if qt.vocal_isolation {
                        let seg_y = hdr.max.y + 78.0;
                        let pill_w = ((rect.width() - 32.0) * 0.5).floor();
                        for (mi, (mid, mlabel, keep_flag)) in [
                            ("pop_ea_keep", "Keep vocal", true),
                            ("pop_ea_rem", "Remove vocal", false),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let prect = Rect::from_min_size(
                                Pos2::new(rect.min.x + 12.0 + (mi as f32) * (pill_w + 8.0), seg_y),
                                Vec2::new(pill_w, 26.0),
                            );
                            let active = qt.vocal_isolation_keep == keep_flag;
                            let resp = ui.interact(prect, egui::Id::NULL.with(mid), Sense::click());
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            let pbg = if active {
                                Color32::from_rgb(0x1E, 0x3D, 0x40)
                            } else if resp.hovered() {
                                row_hover
                            } else {
                                Color32::from_rgb(0x3A, 0x3A, 0x3D)
                            };
                            ui.painter().rect_filled(prect, CornerRadius::same(4), pbg);
                            if active {
                                ui.painter().rect_stroke(
                                    prect,
                                    CornerRadius::same(4),
                                    Stroke::new(1.0, rgb(EditorPalette::BRAND_CYAN)),
                                    StrokeKind::Inside,
                                );
                            }
                            cleartype_text.paint_center_w(
                                ui,
                                prect.center().round(),
                                mlabel,
                                11.0,
                                CtWeight::Regular,
                                if active { rgb(EditorPalette::BRAND_CYAN) } else { fg_primary },
                                pbg,
                            );
                            if resp.clicked() {
                                let _ = state.mutate_selected_clip_quick_tools(true, |q| q.vocal_isolation_keep = keep_flag);
                            }
                        }
                    }
                }
                TimelineLeftItem::EnhanceAudio => {
                    let hdr = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 36.0));
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(hdr.min.x + 12.0, hdr.center().y.round()),
                        "Enhance audio",
                        11.5,
                        CtWeight::SemiBold,
                        fg_primary,
                        bg,
                    );
                    ui.painter().rect_filled(
                        Rect::from_min_size(Pos2::new(rect.min.x + 12.0, hdr.max.y), Vec2::new(rect.width() - 24.0, 1.0)),
                        CornerRadius::ZERO,
                        divider_col,
                    );
                    let rows: [(&str, &str, bool, bool); 3] = [
                        ("pop_aud_rn", "Reduce noise", qt.reduce_noise, false),
                        ("pop_aud_ev", "Enhance voice", qt.enhance_voice, true),
                        ("pop_aud_nl", "Normalize loudness", qt.normalize_loudness, false),
                    ];
                    for (idx, (rid, label, checked, is_pro)) in rows.into_iter().enumerate() {
                        let rrect = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, hdr.max.y + 4.0 + (idx as f32) * 36.0),
                            Vec2::new(rect.width() - 8.0, 36.0),
                        );
                        let resp = ui.interact(rrect, egui::Id::NULL.with(rid), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            ui.painter().rect_filled(rrect, CornerRadius::same(4), row_hover);
                            row_hover
                        } else {
                            bg
                        };
                        let cb = Rect::from_min_size(
                            Pos2::new(rrect.min.x + 8.0, (rrect.center().y - 6.0).round()),
                            Vec2::splat(12.0),
                        );
                        paint_popup_checkbox(ui.painter(), cb, checked, editor_icons);
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(cb.max.x + 8.0, rrect.center().y.round()),
                            label,
                            11.5,
                            CtWeight::Regular,
                            fg_primary,
                            rbg,
                        );
                        if is_pro {
                            let lw = cleartype_text.measure_width(ui, label, 11.5, CtWeight::Regular, fg_primary, rbg);
                            ui.painter().image(
                                editor_icons.proj_vip_diamond.id(),
                                Rect::from_min_size(
                                    Pos2::new((cb.max.x + 12.0 + lw).round(), (rrect.center().y - 7.0).round()),
                                    Vec2::splat(14.0),
                                ),
                                uv,
                                Color32::WHITE,
                            );
                        }
                        if resp.clicked() {
                            match idx {
                                0 => {
                                    let _ = state.mutate_selected_clip_quick_tools(true, |q| q.reduce_noise = !q.reduce_noise);
                                }
                                1 => {
                                    let _ = state.mutate_selected_clip_quick_tools(true, |q| q.enhance_voice = !q.enhance_voice);
                                }
                                2 => {
                                    let _ = state.mutate_selected_clip_quick_tools(true, |q| q.normalize_loudness = !q.normalize_loudness);
                                }
                                _ => {}
                            }
                        }
                    }
                }
                TimelineLeftItem::AutoMarkBeats => {
                    let hdr = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 36.0));
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(hdr.min.x + 12.0, hdr.center().y.round()),
                        "Auto mark beats",
                        11.5,
                        CtWeight::SemiBold,
                        fg_primary,
                        bg,
                    );
                    ui.painter().rect_filled(
                        Rect::from_min_size(Pos2::new(rect.min.x + 12.0, hdr.max.y), Vec2::new(rect.width() - 24.0, 1.0)),
                        CornerRadius::ZERO,
                        divider_col,
                    );
                    for (idx, (rid, label)) in [
                        ("pop_beat_0", "Beats 1"),
                        ("pop_beat_1", "Beats 2"),
                        ("pop_beat_2", "Melody"),
                    ]
                    .into_iter()
                    .enumerate()
                    {
                        let rrect = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, hdr.max.y + 4.0 + (idx as f32) * 36.0),
                            Vec2::new(rect.width() - 8.0, 36.0),
                        );
                        let resp = ui.interact(rrect, egui::Id::NULL.with(rid), Sense::click());
                        let rbg = if resp.hovered() {
                            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            ui.painter().rect_filled(rrect, CornerRadius::same(4), row_hover);
                            row_hover
                        } else {
                            bg
                        };
                        let selected = qt.ai_beat_mode == Some(idx as u8);
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(rrect.min.x + 12.0, rrect.center().y.round()),
                            label,
                            11.5,
                            CtWeight::Regular,
                            if selected { rgb(EditorPalette::BRAND_CYAN) } else { fg_primary },
                            rbg,
                        );
                        if selected {
                            let chk = Rect::from_min_size(
                                Pos2::new(rrect.max.x - 24.0, (rrect.center().y - 7.0).round()),
                                Vec2::splat(14.0),
                            );
                            ui.painter().image(editor_icons.combobox_hook_cyan.id(), chk, uv, Color32::WHITE);
                        }
                        if resp.clicked() {
                            let mode = idx as u8;
                            let _ = state.mutate_selected_clip_quick_tools(true, |q| {
                                q.ai_beat_mode = if q.ai_beat_mode == Some(mode) { None } else { Some(mode) };
                            });
                        }
                    }
                }
                TimelineLeftItem::NormalizeLoudness
                | TimelineLeftItem::EnhanceVoice
                | TimelineLeftItem::ReduceNoise
                | TimelineLeftItem::VocalIsolation
                | TimelineLeftItem::EnhanceQuality => {
                    let (title, is_pro, checked, desc1, desc2) = match item {
                        TimelineLeftItem::NormalizeLoudness => (
                            "Normalize loudness",
                            false,
                            qt.normalize_loudness,
                            "Normalizes the original loudness of",
                            "the selected clip to a standard value.",
                        ),
                        TimelineLeftItem::EnhanceVoice => (
                            "Enhance voice",
                            true,
                            qt.enhance_voice,
                            "Remove echoes, mouth clicks, and",
                            "noise to studio voice quality.",
                        ),
                        TimelineLeftItem::ReduceNoise => (
                            "Reduce noise",
                            false,
                            qt.reduce_noise,
                            "Detect and reduce unwanted",
                            "background noise in audio clips.",
                        ),
                        TimelineLeftItem::VocalIsolation => (
                            "Vocal isolation",
                            true,
                            qt.vocal_isolation,
                            "Isolate or remove vocals from",
                            "the selected audio track.",
                        ),
                        _ => (
                            "Enhance quality",
                            true,
                            qt.enhance_quality,
                            "Improve image sharpness, clarity,",
                            "and detail automatically.",
                        ),
                    };
                    let hdr = Rect::from_min_size(rect.min, Vec2::new(rect.width(), 36.0));
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(hdr.min.x + 12.0, hdr.center().y.round()),
                        title,
                        11.5,
                        CtWeight::SemiBold,
                        fg_primary,
                        bg,
                    );
                    if is_pro {
                        let tw = cleartype_text.measure_width(ui, title, 11.5, CtWeight::SemiBold, fg_primary, bg);
                        ui.painter().image(
                            editor_icons.proj_vip_diamond.id(),
                            Rect::from_min_size(
                                Pos2::new((hdr.min.x + 16.0 + tw).round(), (hdr.center().y - 7.0).round()),
                                Vec2::splat(14.0),
                            ),
                            uv,
                            Color32::WHITE,
                        );
                    }
                    let cb = Rect::from_min_size(
                        Pos2::new(hdr.max.x - 24.0, (hdr.center().y - 6.0).round()),
                        Vec2::splat(12.0),
                    );
                    let cb_resp = ui.interact(cb.expand(4.0), egui::Id::NULL.with("pop_single_cb"), Sense::click());
                    if cb_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    paint_popup_checkbox(ui.painter(), cb, checked, editor_icons);
                    if cb_resp.clicked() {
                        let _ = state.mutate_selected_clip_quick_tools(true, |q| match item {
                            TimelineLeftItem::NormalizeLoudness => q.normalize_loudness = !q.normalize_loudness,
                            TimelineLeftItem::EnhanceVoice => q.enhance_voice = !q.enhance_voice,
                            TimelineLeftItem::ReduceNoise => q.reduce_noise = !q.reduce_noise,
                            TimelineLeftItem::VocalIsolation => q.vocal_isolation = !q.vocal_isolation,
                            TimelineLeftItem::EnhanceQuality => q.enhance_quality = !q.enhance_quality,
                            _ => {}
                        });
                    }
                    ui.painter().rect_filled(
                        Rect::from_min_size(Pos2::new(rect.min.x + 12.0, hdr.max.y), Vec2::new(rect.width() - 24.0, 1.0)),
                        CornerRadius::ZERO,
                        divider_col,
                    );
                    if matches!(item, TimelineLeftItem::VocalIsolation) && qt.vocal_isolation {
                        let seg_y = hdr.max.y + 12.0;
                        let pill_w = ((rect.width() - 32.0) * 0.5).floor();
                        for (mi, (mid, mlabel, keep_flag)) in [
                            ("pop_vi_keep", "Keep vocal", true),
                            ("pop_vi_rem", "Remove vocal", false),
                        ]
                        .into_iter()
                        .enumerate()
                        {
                            let prect = Rect::from_min_size(
                                Pos2::new(rect.min.x + 12.0 + (mi as f32) * (pill_w + 8.0), seg_y),
                                Vec2::new(pill_w, 26.0),
                            );
                            let active = qt.vocal_isolation_keep == keep_flag;
                            let resp = ui.interact(prect, egui::Id::NULL.with(mid), Sense::click());
                            if resp.hovered() {
                                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                            }
                            let pbg = if active {
                                Color32::from_rgb(0x1E, 0x3D, 0x40)
                            } else if resp.hovered() {
                                row_hover
                            } else {
                                Color32::from_rgb(0x3A, 0x3A, 0x3D)
                            };
                            ui.painter().rect_filled(prect, CornerRadius::same(4), pbg);
                            if active {
                                ui.painter().rect_stroke(
                                    prect,
                                    CornerRadius::same(4),
                                    Stroke::new(1.0, rgb(EditorPalette::BRAND_CYAN)),
                                    StrokeKind::Inside,
                                );
                            }
                            cleartype_text.paint_center_w(
                                ui,
                                prect.center().round(),
                                mlabel,
                                11.0,
                                CtWeight::Regular,
                                if active { rgb(EditorPalette::BRAND_CYAN) } else { fg_primary },
                                pbg,
                            );
                            if resp.clicked() {
                                let _ = state.mutate_selected_clip_quick_tools(true, |q| q.vocal_isolation_keep = keep_flag);
                            }
                        }
                    } else {
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(rect.min.x + 12.0, hdr.max.y + 18.0),
                            desc1,
                            11.0,
                            CtWeight::Regular,
                            fg_muted,
                            bg,
                        );
                        cleartype_text.paint_left_center_w(
                            ui,
                            Pos2::new(rect.min.x + 12.0, hdr.max.y + 34.0),
                            desc2,
                            11.0,
                            CtWeight::Regular,
                            fg_muted,
                            bg,
                        );
                    }
                }
                TimelineLeftItem::AiExtend
                | TimelineLeftItem::AiEdit
                | TimelineLeftItem::SplitScenes => {
                    let (title, l1, l2) = match item {
                        TimelineLeftItem::AiExtend => (
                            "AI extend",
                            "Drag to extend your clip from",
                            "either end.",
                        ),
                        TimelineLeftItem::AiEdit => (
                            "AI edit",
                            "Describe what to add, remove, or",
                            "change in your images or videos.",
                        ),
                        _ => (
                            "Split scenes",
                            "Automatically split your video",
                            "into multiple clips",
                        ),
                    };
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(rect.min.x + 12.0, rect.min.y + 18.0),
                        title,
                        11.5,
                        CtWeight::SemiBold,
                        fg_primary,
                        bg,
                    );
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(rect.min.x + 12.0, rect.min.y + 40.0),
                        l1,
                        11.0,
                        CtWeight::Regular,
                        fg_muted,
                        bg,
                    );
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(rect.min.x + 12.0, rect.min.y + 56.0),
                        l2,
                        11.0,
                        CtWeight::Regular,
                        fg_muted,
                        bg,
                    );
                }
                _ => {}
            }
        });

    let pointer = ui.input(|i| i.pointer.hover_pos().or_else(|| i.pointer.interact_pos()));
    let over_popup = pointer.is_some_and(|p| popup_rect.contains(p));
    let bridge = Rect::from_min_max(
        Pos2::new(anchor.min.x.min(popup_rect.min.x), anchor.min.y.min(popup_rect.min.y)),
        Pos2::new(anchor.max.x.max(popup_rect.max.x), anchor.max.y.max(popup_rect.max.y)),
    );
    let over_anchor_or_bridge = pointer.is_some_and(|p| {
        anchor.expand(4.0).contains(p)
            || (p.x >= anchor.min.x - 4.0 && p.x <= anchor.max.x + 4.0 && p.y >= bridge.min.y && p.y <= bridge.max.y)
    });
    if over_popup {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close_now || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.left_tb_popup_item = None;
        ui_state.left_tb_popup_anchor = None;
        ui_state.left_tb_popup_leave_since = None;
        ui_state.left_tb_popup_last_open_at = now;
    } else if over_popup || over_anchor_or_bridge {
        ui_state.left_tb_popup_leave_since = None;
    } else {
        let leave_since = *ui_state.left_tb_popup_leave_since.get_or_insert(now);
        let elapsed = now - leave_since;
        if elapsed >= 0.08 {
            ui_state.left_tb_popup_item = None;
            ui_state.left_tb_popup_anchor = None;
            ui_state.left_tb_popup_leave_since = None;
            ui_state.left_tb_popup_last_open_at = now;
        } else {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_secs_f64((0.08 - elapsed).max(0.01)));
        }
    }
}

/// CapCut 9.9 `IconComboBox.qml` dropdown popup (`148×118`, `#262626`, `r=4`, soft shadow,
/// `4 × 28px` rows with `#4F4F4F` active/hover pill, `24×24` tool icons, and white shortcuts `A B [ ]`).
fn show_select_tool_popup(
    ui: &egui::Ui,
    anchor: Rect,
    toolbar_bottom_y: f32,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    const POPUP_W: f32 = 148.0;
    const MARGIN: f32 = 3.0;
    const ROW_H: f32 = 28.0;
    const POPUP_H: f32 = MARGIN * 2.0 + ROW_H * 4.0; // 118px

    let popup_size = Vec2::new(POPUP_W, POPUP_H);
    let popup_pos = Pos2::new(anchor.min.x.round(), (toolbar_bottom_y + 1.0).round());
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_tl_select_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());

            // Tight GPU Gaussian drop shadow + subtle 0.5px hairline matching `IconComboBox.qml`
            // without casting a wide dark halo across the timeline canvas.
            let corner = CornerRadius::same(4);
            let drop_shadow = egui::Shadow {
                offset: [0, 3],
                blur: 10,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 95),
            };
            ui.painter().add(drop_shadow.as_shape(rect, corner));

            let menu_bg = Color32::from_rgb(0x26, 0x26, 0x26);
            let highlight_bg = Color32::from_rgb(0x4F, 0x4F, 0x4F);
            let text_fg = Color32::from_rgb(0xEB, 0xEB, 0xEB);
            ui.painter().rect(
                rect,
                corner,
                menu_bg,
                Stroke::new(0.5, Color32::from_rgba_unmultiplied(0x14, 0x14, 0x14, 120)),
                StrokeKind::Outside,
            );

            for (idx, tool) in TimelineSelectTool::ALL.into_iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + MARGIN, rect.min.y + MARGIN + (idx as f32) * ROW_H),
                    Vec2::new(POPUP_W - MARGIN * 2.0, ROW_H),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_sel_opt", idx)), Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui_state.select_tool_highlight_idx = idx;
                }
                let is_highlighted = ui_state.select_tool_highlight_idx == idx;
                let rbg = if is_highlighted {
                    ui.painter().rect_filled(row, corner, highlight_bg);
                    highlight_bg
                } else {
                    menu_bg
                };

                // `IconComboBox.qml`: vertically center the `24×24` icon inside the `28px` row
                // (`+2px` top/bottom) with label aligned cleanly to the row's vertical centerline.
                let icon_tex = select_tool_icon(editor_icons, tool);
                let icon_rect = Rect::from_min_size(
                    Pos2::new((row.min.x + 1.0).round(), (row.min.y + 2.0).round()),
                    Vec2::splat(24.0),
                );
                ui.painter().image(icon_tex.id(), icon_rect, uv, Color32::WHITE);

                // `nameText` (`left: image.right + 5`, `LVFont.ButtonRegular11`, white).
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((row.min.x + 30.0).round(), row.center().y.round()),
                    tool.label(),
                    11.5,
                    CtWeight::Regular,
                    text_fg,
                    rbg,
                );

                // `actionText` (`rightMargin: 8`, `LVFont.ButtonRegular11`, white `A B [ ]`).
                let sc = tool.shortcut();
                let sw = cleartype_text.measure_width(ui, sc, 11.5, CtWeight::Regular, text_fg, rbg);
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new((row.max.x - 8.0 - sw).round(), row.center().y.round()),
                    sc,
                    11.5,
                    CtWeight::Regular,
                    text_fg,
                    rbg,
                );

                if resp.clicked() {
                    set_timeline_select_tool(state, tool);
                    close = true;
                }
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.select_tool_menu_open = false;
    }
}

/// Exact CapCut 9.9 Timeline right-toolbar item geometry (`MainTimeLineToolBar.qml` `toolRightButtons`).
#[derive(Debug, Clone, Copy)]
struct TimelineRightToolbarLayout {
    voiceover: Rect,
    sep_left: Rect,
    magnet: Rect,
    snapping: Rect,
    linkage_main: Rect,
    linkage_arrow: Rect,
    preview_main: Rect,
    preview_arrow: Rect,
    sep_right: Rect,
    zoom_fit: Rect,
    zoom_out: Rect,
    zoom_slider: Option<Rect>,
    zoom_in: Rect,
}

/// Computes exact physical-pixel rects for `MainTimeLineToolBar.qml`'s `toolRightButtons` `Row`
/// (`spacing: 12`, `rightMargin: 4`, `24×24` icon buttons, `38×24` `VEAnimSwitchMenuButton` split pills,
/// top-anchored `1×16` vertical dividers, and adaptive `96px` `VESlider` when `tb_rect.width() >= 944px`).
fn compute_timeline_right_toolbar_layout(tb_rect: Rect) -> TimelineRightToolbarLayout {
    const SPACING: f32 = 12.0;
    const RIGHT_MARGIN: f32 = 4.0;
    const BTN: f32 = 24.0;
    const ARROW_W: f32 = 13.0;
    const SPLIT_GAP: f32 = 1.0;
    const SLIDER_W: f32 = 96.0;
    // Matches `MainTimeLineToolBar.qml` L85-127: `constRightX (438 + 4) <= root.width / 2 - 30`.
    let show_slider = tb_rect.width() >= 944.0;
    let total_width = if show_slider { 438.0 } else { 330.0 };

    let btn_y = (tb_rect.min.y + 4.0).round();
    let sep_y = tb_rect.min.y.round();
    let mut x = (tb_rect.max.x - RIGHT_MARGIN - total_width).round();

    let voiceover = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    x += BTN + SPACING;

    let sep_left = Rect::from_min_size(Pos2::new(x, sep_y), Vec2::new(1.0, 16.0));
    x += 1.0 + SPACING;

    let magnet = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    x += BTN + SPACING;

    let snapping = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    x += BTN + SPACING;

    let linkage_main = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    let linkage_arrow = Rect::from_min_size(
        Pos2::new(x + BTN + SPLIT_GAP, btn_y),
        Vec2::new(ARROW_W, BTN),
    );
    x += BTN + SPLIT_GAP + ARROW_W + SPACING;

    let preview_main = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    let preview_arrow = Rect::from_min_size(
        Pos2::new(x + BTN + SPLIT_GAP, btn_y),
        Vec2::new(ARROW_W, BTN),
    );
    x += BTN + SPLIT_GAP + ARROW_W + SPACING;

    let sep_right = Rect::from_min_size(Pos2::new(x, sep_y), Vec2::new(1.0, 16.0));
    x += 1.0 + SPACING;

    let zoom_fit = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    x += BTN + SPACING;

    let zoom_out = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));
    x += BTN + SPACING;

    let zoom_slider = if show_slider {
        let r = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::new(SLIDER_W, BTN));
        x += SLIDER_W + SPACING;
        Some(r)
    } else {
        None
    };

    let zoom_in = Rect::from_min_size(Pos2::new(x, btn_y), Vec2::splat(BTN));

    TimelineRightToolbarLayout {
        voiceover,
        sep_left,
        magnet,
        snapping,
        linkage_main,
        linkage_arrow,
        preview_main,
        preview_arrow,
        sep_right,
        zoom_fit,
        zoom_out,
        zoom_slider,
        zoom_in,
    }
}

/// Renders CapCut 9.9's `VEAnimSwitchMenuButton.qml` (`38×24`, outer `radius: 4`):
/// left `24×24` switch + `1px` `#262626` gap + right `13×24` `#141414` dropdown chevron cap
/// (`new_color_table_downIcon.svg` / `new_color_table_upIcon.svg`, `12×8`, `#EBEBEB`).
#[allow(clippy::too_many_arguments)]
fn paint_timeline_split_switch(
    ui: &mut egui::Ui,
    id: &str,
    main_rect: Rect,
    arrow_rect: Rect,
    checked: bool,
    menu_open: bool,
    tex_on: &egui::TextureHandle,
    tex_off: &egui::TextureHandle,
    arrow_down: &egui::TextureHandle,
    arrow_up: &egui::TextureHandle,
) -> (bool, bool, bool) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let main_resp = ui.interact(main_rect, egui::Id::NULL.with((id, "main")), Sense::click());
    let arrow_resp = ui.interact(arrow_rect, egui::Id::NULL.with((id, "arrow")), Sense::click());

    let main_hov = main_resp.hovered();
    let arrow_hov = arrow_resp.hovered();
    if main_hov || arrow_hov {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    let checked_bg = Color32::from_rgb(0x14, 0x14, 0x14);
    let hover_bg = Color32::from_rgb(0x3B, 0x3B, 0x3B);
    let partner_hover_bg = Color32::from_rgb(0x2F, 0x2F, 0x2F);
    let left_radius = CornerRadius { nw: 4, ne: 0, sw: 4, se: 0 };
    let right_radius = CornerRadius { nw: 0, ne: 4, sw: 0, se: 4 };

    // Left 24×24 switch half (`VEAnimSwitchButton` clipped on outer left corners, square inner seam).
    if checked {
        ui.painter().rect_filled(main_rect, left_radius, checked_bg);
        ui.painter().image(tex_on.id(), main_rect, uv, Color32::WHITE);
        if main_hov {
            ui.painter().rect_filled(
                main_rect,
                left_radius,
                Color32::from_rgba_unmultiplied(255, 255, 255, 14),
            );
        }
    } else {
        if main_hov {
            ui.painter().rect_filled(main_rect, left_radius, hover_bg);
        } else if arrow_hov || menu_open {
            ui.painter().rect_filled(main_rect, left_radius, partner_hover_bg);
        }
        ui.painter().image(tex_off.id(), main_rect, uv, Color32::WHITE);
    }

    // Right 13×24 dropdown chevron cap (`QUIButton`, `leftMargin: 1`, `checkedMaskColor: #141414`).
    let arrow_bg = if checked {
        Some(if arrow_hov { hover_bg } else { checked_bg })
    } else if arrow_hov || menu_open {
        Some(hover_bg)
    } else {
        None
    };
    if let Some(bg) = arrow_bg {
        ui.painter().rect_filled(arrow_rect, right_radius, bg);
    }
    let arrow_tex = if menu_open { arrow_up } else { arrow_down };
    let arrow_img_rect = Rect::from_min_size(
        Pos2::new((arrow_rect.min.x + 1.0).round(), (arrow_rect.min.y + 8.0).round()),
        Vec2::new(12.0, 8.0),
    );
    ui.painter().image(arrow_tex.id(), arrow_img_rect, uv, Color32::WHITE);

    (main_resp.clicked(), arrow_resp.clicked(), main_hov)
}

/// Renders CapCut 10.0's `VESlider` (`width: 96`, `#FFFFFF1F` track, `#D4D4D4` fill, `button.svg`
/// `8×12` shield thumb) between Zoom Out and Zoom In when Timeline width >= 944px.
fn paint_timeline_zoom_slider(
    ui: &mut egui::Ui,
    rect: Rect,
    zoom_level: &mut f32,
    enabled: bool,
    thumb_tex: &egui::TextureHandle,
) {
    let resp = ui.interact(
        rect,
        egui::Id::NULL.with("tl_zoom_slider"),
        if enabled { Sense::click_and_drag() } else { Sense::hover() },
    );
    if enabled && (resp.hovered() || resp.dragged()) {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    if enabled && (resp.clicked() || resp.dragged()) && rect.width() > 8.0 {
        if let Some(pos) = ui.input(|i| i.pointer.interact_pos()) {
            let t = ((pos.x - (rect.min.x + 4.0)) / (rect.width() - 8.0)).clamp(0.0, 1.0);
            *zoom_level = t;
        }
    }

    let cy = rect.center().y.round();
    let track_rect = Rect::from_min_size(
        Pos2::new(rect.min.x, cy - 1.0),
        Vec2::new(rect.width(), 2.0),
    );
    let track_alpha = if enabled { 31 } else { 15 };
    ui.painter().rect_filled(
        track_rect,
        CornerRadius::same(1),
        Color32::from_rgba_unmultiplied(255, 255, 255, track_alpha),
    );

    let frac = zoom_level.clamp(0.0, 1.0);
    let knob_x = (rect.min.x + 4.0 + frac * (rect.width() - 8.0)).round();
    if knob_x > rect.min.x {
        let fill_col = if enabled {
            Color32::from_rgb(0xD4, 0xD4, 0xD4)
        } else {
            Color32::from_rgba_unmultiplied(0xD4, 0xD4, 0xD4, 102)
        };
        ui.painter().rect_filled(
            Rect::from_min_max(track_rect.min, Pos2::new(knob_x, track_rect.max.y)),
            CornerRadius::same(1),
            fill_col,
        );
    }
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let thumb_tint = if enabled {
        Color32::WHITE
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 102)
    };
    let thumb_rect = Rect::from_center_size(Pos2::new(knob_x, cy), Vec2::new(8.0, 12.0));
    ui.painter().image(thumb_tex.id(), thumb_rect, uv, thumb_tint);
}

/// Switches Timeline select tool (`A`/`B`/`[`/`]`); CapCut 10.0 forces `Preview axis` ON in Split mode (`B`).
fn set_timeline_select_tool(state: &mut EditorWorkspaceState, tool: TimelineSelectTool) {
    state.timeline.select_tool = tool;
    if tool == TimelineSelectTool::Split {
        state.timeline.preview_axis = true;
    }
}

/// Handles `Main track magnet (P)` toggle with CapCut 10.0 locked-track guard & instant gap compaction.
fn handle_toggle_main_track_magnet(
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    now: f64,
) {
    match state.toggle_main_track_magnet() {
        Ok(_) => ui_state.reset_player_cache(),
        Err(msg) => ui_state.show_toast(msg, now),
    }
}

/// Handles `Preview axis (S)` toggle with CapCut 10.0 Split-mode guard (`pc_in_mouse_split_mode`).
fn handle_toggle_preview_axis(
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    now: f64,
) {
    if state.timeline.preview_axis && state.timeline.select_tool == TimelineSelectTool::Split {
        ui_state.show_toast("Couldn't turn off preview axis in mouse split mode", now);
        return;
    }
    state.timeline.preview_axis = !state.timeline.preview_axis;
    if !state.timeline.preview_axis {
        ui_state.preview_axis_hover_secs = None;
        ui_state.preview_axis_last_audio_secs = None;
        ui_state.audio_scrub_worker.clear();
        ui_state.timeline_still_key = None;
        ui_state.timeline_seek_dirty = true;
    }
}

/// Snaps a trimmed clip edge (`raw_edge_secs`) within `TIMELINE_ADSORB_RADIUS_PX` (`6.0px`) to
/// `00:00`, the playhead, all other clip start/end edges across all tracks, and all timeline markers.
fn snap_trim_edge_secs(
    clip_id: u64,
    raw_edge_secs: f64,
    origin_x: f32,
    px_per_sec: f32,
    state: &EditorWorkspaceState,
) -> (f64, Option<f32>) {
    if !state.timeline.auto_snapping {
        return (raw_edge_secs, None);
    }
    let pps = px_per_sec.max(0.01);
    let thresh_secs = (f64::from(TIMELINE_ADSORB_RADIUS_PX) + 1e-4) / f64::from(pps);
    let mut best_dist = thresh_secs;
    let mut snapped = raw_edge_secs;
    let mut snap_x: Option<f32> = None;

    let mut consider = |cand: f64| {
        let d = (raw_edge_secs - cand).abs();
        if d <= best_dist {
            best_dist = d;
            snapped = cand.max(0.0);
            snap_x = Some((origin_x + (cand as f32) * pps).round());
        }
    };
    consider(0.0);
    consider(state.timeline_playhead_secs.max(0.0));
    for c in &state.timeline_clips {
        if c.id == clip_id {
            continue;
        }
        consider(c.start_secs);
        consider(c.end_secs());
    }
    for m in &state.timeline_markers {
        consider(m.0.max(0.0));
    }
    (snapped, snap_x)
}

/// Paints CapCut 10.0 `MainTimeLine.qml:1711-1776` `MainTimeLineAxis` (`width: 1.5`, `dashPattern: [1, 3]`,
/// `lineColor: LVColor.State_Warning_Default` = `#FCCF15`) vertically across the Timeline canvas.
fn paint_preview_axis_dashed_line(painter: &egui::Painter, x: f32, y_min: f32, y_max: f32) {
    const PREVIEW_AXIS_COLOR: Color32 = Color32::from_rgb(0xFC, 0xCF, 0x15);
    let mut y = y_min.floor();
    let end_y = y_max.ceil();
    while y < end_y {
        let seg_h = (end_y - y).min(1.5);
        painter.rect_filled(
            Rect::from_min_size(Pos2::new(x - 0.75, y), Vec2::new(1.5, seg_h)),
            CornerRadius::ZERO,
            PREVIEW_AXIS_COLOR,
        );
        y += 4.0; // `dashPattern: [1, 3]` -> 4px period
    }
}

/// Compact popup for `Linkage` chevron (`MainTimeLineToolBar.qml:991` `customLinkageMenu` ->
/// `LVPopupMenu.qml`, measured `182×36`, `r=8`, `28px` row, `22px` left text inset).
fn show_linkage_menu_popup(
    ui: &egui::Ui,
    anchor: Rect,
    state: &EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let popup_size = Vec2::new(182.0, 36.0);
    let popup_pos = Pos2::new(anchor.min.x.round(), (anchor.max.y + 4.0).round());
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_tl_linkage_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            paint_lv_menu_surface(ui.painter(), rect, 8);
            let row = Rect::from_min_size(
                Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0),
                Vec2::new(rect.width() - 8.0, 28.0),
            );
            let resp = ui.interact(row, egui::Id::NULL.with("ed_tl_link_settings"), Sense::click());
            let rbg = if resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                ui.painter().rect_filled(row, CornerRadius::same(4), h);
                h
            } else {
                menu_bg
            };
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(rect.min.x + 22.0, row.center().y.round()),
                "Linkage settings",
                11.5,
                CtWeight::Regular,
                rgb(EditorPalette::TEXT_PRIMARY),
                rbg,
            );
            if resp.clicked() {
                ui_state.linkage_dialog_draft = Some(state.timeline.linkage_settings);
                ui_state.linkage_dialog_open = true;
                close = true;
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.linkage_menu_open = false;
    }
}

/// Compact popup for `Preview axis` chevron (`MainTimeLineToolBar.qml` `previewAxisMenu`).
fn show_preview_axis_menu_popup(
    ui: &egui::Ui,
    anchor: Rect,
    preview_axis_enabled: bool,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    now: f64,
) {
    let popup_size = Vec2::new(191.0, 64.0);
    let popup_pos = Pos2::new(anchor.min.x.round(), (anchor.max.y + 4.0).round());
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_tl_preview_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            paint_lv_menu_surface(ui.painter(), rect, 8);
            let items = [
                ("Preview video and audio", true),
                ("Preview video only", false),
            ];
            for (idx, (label, video_and_audio)) in items.into_iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, rect.min.y + 4.0 + (idx as f32) * 28.0),
                    Vec2::new(rect.width() - 8.0, 28.0),
                );
                let resp = ui.interact(
                    row,
                    egui::Id::NULL.with(("ed_tl_prev_opt", idx)),
                    if preview_axis_enabled { Sense::click() } else { Sense::hover() },
                );
                let active = ui_state.preview_video_and_audio == video_and_audio;
                let rbg = if resp.hovered() && preview_axis_enabled {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                    ui.painter().rect_filled(row, CornerRadius::same(4), h);
                    h
                } else {
                    menu_bg
                };
                if active {
                    let check_tint = if preview_axis_enabled {
                        Color32::WHITE
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 110)
                    };
                    ui.painter().image(
                        editor_icons.menu_check_cyan.id(),
                        Rect::from_center_size(Pos2::new(row.min.x + 15.0, row.center().y.round()), Vec2::splat(28.0)),
                        uv,
                        check_tint,
                    );
                }
                let text_fg = if preview_axis_enabled {
                    rgb(EditorPalette::TEXT_PRIMARY)
                } else {
                    Color32::from_rgb(0x68, 0x68, 0x6C)
                };
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(row.min.x + 30.0, row.center().y.round()),
                    label,
                    11.5,
                    CtWeight::Regular,
                    text_fg,
                    rbg,
                );
                if resp.clicked() && preview_axis_enabled {
                    ui_state.preview_video_and_audio = video_and_audio;
                    if !video_and_audio {
                        ui_state.audio_scrub_worker.clear();
                    }
                    ui_state.show_toast(label, now);
                    close = true;
                }
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.preview_axis_menu_open = false;
    }
}

/// Computes the Player video display `Rect` snapped to exact integer physical screen pixels
/// (even-aligned width & height) together with its physical `(w_px, h_px)` dimensions.
fn compute_player_frame_rect(
    canvas_rect: Rect,
    src_w: f32,
    src_h: f32,
    ppp: f32,
) -> (Rect, (u32, u32)) {
    let cw_px = (canvas_rect.width() * ppp).floor().max(2.0);
    let ch_px = (canvas_rect.height() * ppp).floor().max(2.0);
    let scale = (cw_px / src_w.max(1.0)).min(ch_px / src_h.max(1.0));
    let draw_w_px = (((src_w * scale).round() as u32).max(2) / 2) * 2;
    let draw_h_px = (((src_h * scale).round() as u32).max(2) / 2) * 2;
    let draw_w_px = draw_w_px.clamp(2, (cw_px as u32 & !1).max(2));
    let draw_h_px = draw_h_px.clamp(2, (ch_px as u32 & !1).max(2));
    let min_x_px = (canvas_rect.center().x * ppp - (draw_w_px as f32) * 0.5).round();
    let min_y_px = (canvas_rect.center().y * ppp - (draw_h_px as f32) * 0.5).round();
    let rect = Rect::from_min_size(
        Pos2::new(min_x_px / ppp, min_y_px / ppp),
        Vec2::new((draw_w_px as f32) / ppp, (draw_h_px as f32) / ppp),
    );
    (rect, (draw_w_px, draw_h_px))
}

/// Applies CapCut `Player.qml` `videoEntity.scale(zoomValue)` (`0.5..=4.0`) to the `100%` fitted
/// Player composition rect around `canvas_rect.center()`, snapped to physical display pixels.
fn compute_player_frame_rect_zoomed(
    canvas_rect: Rect,
    src_w: f32,
    src_h: f32,
    zoom_factor: f32,
    ppp: f32,
) -> (Rect, (u32, u32)) {
    let (base_rect, base_phys) = compute_player_frame_rect(canvas_rect, src_w, src_h, ppp);
    let z = zoom_factor.clamp(0.5, 4.0);
    if (z - 1.0).abs() < 1e-4 {
        return (base_rect, base_phys);
    }
    let scaled_w_px = ((((base_phys.0 as f32) * z).round() as u32).max(2) / 2) * 2;
    let scaled_h_px = ((((base_phys.1 as f32) * z).round() as u32).max(2) / 2) * 2;
    let min_x_px = (canvas_rect.center().x * ppp - (scaled_w_px as f32) * 0.5).round();
    let min_y_px = (canvas_rect.center().y * ppp - (scaled_h_px as f32) * 0.5).round();
    let rect = Rect::from_min_size(
        Pos2::new(min_x_px / ppp, min_y_px / ppp),
        Vec2::new((scaled_w_px as f32) / ppp, (scaled_h_px as f32) / ppp),
    );
    // Keep decode target capped sensibly so 400% zoom remains crisp without excessive decode cost.
    let decode_w = scaled_w_px.min(2048) & !1;
    let decode_h = scaled_h_px.min(2048) & !1;
    (rect, (decode_w.max(2), decode_h.max(2)))
}

/// Fits a media frame `(src_w, src_h)` centered inside composition canvas `base_rect` without
/// stretching when `state.details.aspect_ratio` overrides the original clip aspect ratio.
fn fit_media_rect_in_canvas(base_rect: Rect, src_w: f32, src_h: f32) -> Rect {
    if src_w <= 0.0 || src_h <= 0.0 || !base_rect.is_positive() {
        return base_rect;
    }
    let scale = (base_rect.width() / src_w).min(base_rect.height() / src_h);
    Rect::from_center_size(
        base_rect.center(),
        Vec2::new(src_w * scale, src_h * scale),
    )
}

/// Scales the Player decode resolution according to CapCut's `Playback quality` setting
/// (`Full = 100%`, `High = 75%`, `Medium = 50%`, `Low = 25%`; never affects export).
fn apply_playback_quality_dims(phys: (u32, u32), quality: PlayerPlaybackQuality) -> (u32, u32) {
    let f = quality.scale_factor();
    if (f - 1.0).abs() < 1e-4 {
        return phys;
    }
    let min_w = phys.0.min(64).max(2);
    let min_h = phys.1.min(64).max(2);
    let w = ((((phys.0 as f32) * f).round() as u32).max(min_w) / 2) * 2;
    let h = ((((phys.1 as f32) * f).round() as u32).max(min_h) / 2) * 2;
    (w.max(2), h.max(2))
}

/// Exact CapCut 10.0 `VEPlayerViewModel::canvasInfoLabel` (`VECreator.dll` `0x22d11b5` + `en.po`).
fn player_canvas_ratio_badge_label(aspect_ratio: &str) -> &'static str {
    match aspect_ratio {
        "Original" | "Adapted" => "Ratio",
        "Custom" | "Customized" => "Custom",
        "16:9" => "16:9",
        "4:3" => "4:3",
        "2.35:1" => "2.35",
        "2:1" => "2:1",
        "1.85:1" => "1.85",
        "9:16" => "9:16",
        "3:4" => "3:4",
        "5.8-inch" => "5.8\"",
        "1:1" => "1:1",
        _ => "Ratio",
    }
}

/// CapCut 10.0 `Player.qml:623` + `ControlItem.qml:102-617` exact right-side control bar metrics.
const PLAYER_CONTROL_RIGHT_MARGIN: f32 = 8.0;
const PLAYER_CONTROL_ROW_SPACING: f32 = 8.0;
const PLAYER_SAFE_AREA_BTN_SIZE: f32 = 24.0;
const PLAYER_BADGE_FONT_PX: f32 = 10.0;
const PLAYER_BADGE_HEIGHT: f32 = 12.0;
const PLAYER_BADGE_PAD_X: f32 = 4.0;
const PLAYER_SCALE_BTN_SIZE: f32 = 28.0;
const PLAYER_VLINE_WIDTH: f32 = 1.0;
const PLAYER_VLINE_HEIGHT: f32 = 8.0;
const PLAYER_FULLSCREEN_BTN_SIZE: f32 = 14.0;
/// `ControlItem.qml:588` (`LVColor.Black4`), verified pixel-exact `#29292D` in CapCut 10.0.
const PLAYER_VLINE_COLOR: Color32 = Color32::from_rgb(0x29, 0x29, 0x2D);
/// `ControlItem.qml:284, 536` (`opacity: 0.2` of `#E0E0E0` over `#262626` -> `#4B4B4B`).
const PLAYER_BADGE_DISABLED_FG: Color32 = Color32::from_rgb(0x4B, 0x4B, 0x4B);

#[derive(Debug, Clone, Copy, PartialEq)]
struct PlayerRightControlsLayout {
    safe_area_rect: Option<Rect>,
    quality_rect: Rect,
    zoom_rect: Rect,
    ratio_rect: Rect,
    vline_rect: Rect,
    fullscreen_rect: Rect,
}

impl PlayerRightControlsLayout {
    fn leftmost_x(&self) -> f32 {
        self.safe_area_rect
            .map_or(self.quality_rect.min.x, |r| r.min.x)
    }
}

/// Computes exact horizontal & vertical rectangles for the 5 right-side CapCut 10.0 Player bar
/// controls (`ControlItem.qml:199-617`: `safeAreaBtn`, `previewQualityInfo`, `scale`,
/// `canvasInfo`, `vLine`, `fullScreen`) with exact `spacing: 8` and `rightMargin: 8`.
fn compute_player_right_controls_layout(
    ctrl_rect: Rect,
    show_safe_area: bool,
    quality_text_w: f32,
    ratio_text_w: f32,
) -> PlayerRightControlsLayout {
    let cy = ctrl_rect.center().y.round();
    let mut right = (ctrl_rect.max.x - PLAYER_CONTROL_RIGHT_MARGIN).round();

    let fullscreen_rect = Rect::from_min_size(
        Pos2::new(
            right - PLAYER_FULLSCREEN_BTN_SIZE,
            (cy - PLAYER_FULLSCREEN_BTN_SIZE * 0.5).round(),
        ),
        Vec2::splat(PLAYER_FULLSCREEN_BTN_SIZE),
    );
    right = fullscreen_rect.min.x - PLAYER_CONTROL_ROW_SPACING;

    let vline_rect = Rect::from_min_size(
        Pos2::new(
            right - PLAYER_VLINE_WIDTH,
            (cy - PLAYER_VLINE_HEIGHT * 0.5).round(),
        ),
        Vec2::new(PLAYER_VLINE_WIDTH, PLAYER_VLINE_HEIGHT),
    );
    right = vline_rect.min.x - PLAYER_CONTROL_ROW_SPACING;

    let ratio_w = (ratio_text_w + PLAYER_BADGE_PAD_X).round().max(18.0);
    let ratio_rect = Rect::from_min_size(
        Pos2::new(right - ratio_w, (cy - PLAYER_BADGE_HEIGHT * 0.5).round()),
        Vec2::new(ratio_w, PLAYER_BADGE_HEIGHT),
    );
    right = ratio_rect.min.x - PLAYER_CONTROL_ROW_SPACING;

    let zoom_rect = Rect::from_min_size(
        Pos2::new(
            right - PLAYER_SCALE_BTN_SIZE,
            (cy - PLAYER_SCALE_BTN_SIZE * 0.5).round(),
        ),
        Vec2::splat(PLAYER_SCALE_BTN_SIZE),
    );
    right = zoom_rect.min.x - PLAYER_CONTROL_ROW_SPACING;

    let quality_w = (quality_text_w + PLAYER_BADGE_PAD_X).round().max(18.0);
    let quality_rect = Rect::from_min_size(
        Pos2::new(
            right - quality_w,
            (cy - PLAYER_BADGE_HEIGHT * 0.5).round(),
        ),
        Vec2::new(quality_w, PLAYER_BADGE_HEIGHT),
    );
    right = quality_rect.min.x - PLAYER_CONTROL_ROW_SPACING;

    let safe_area_rect = show_safe_area.then(|| {
        Rect::from_min_size(
            Pos2::new(
                right - PLAYER_SAFE_AREA_BTN_SIZE,
                (cy - PLAYER_SAFE_AREA_BTN_SIZE * 0.5).round(),
            ),
            Vec2::splat(PLAYER_SAFE_AREA_BTN_SIZE),
        )
    });

    PlayerRightControlsLayout {
        safe_area_rect,
        quality_rect,
        zoom_rect,
        ratio_rect,
        vline_rect,
        fullscreen_rect,
    }
}

/// CapCut 10.0 `Player.qml:622` + `ControlItem.qml:124-188` + `FusionUI.dll` REA metrics & colors
/// for the Player bottom-left timecode (`00:00:16:12 / 00:01:20:24`) and audio meter gap.
const PLAYER_TIMECODE_LEFT_MARGIN: f32 = 8.0;
const PLAYER_TIMECODE_FONT_PX: f32 = 11.0;
const PLAYER_TIMECODE_SEP_FONT_PX: f32 = 12.0;
const PLAYER_TIMECODE_ROW_SPACING: f32 = 4.0;
const PLAYER_AUDIO_INDICATOR_GAP: f32 = 12.0;
/// `FusionUI.dll:0x18001bda0` (`LVColor.Brand_Primary_Default`): `#00C1CD`.
const PLAYER_TIMECODE_CURRENT_FG: Color32 = Color32::from_rgb(0x00, 0xC1, 0xCD);
/// `FusionUI.dll:0x18001f5a0` (`LVColor.Line_Level3`): `#1FFFFFFF` composited over `#262626` (`#404040`).
const PLAYER_TIMECODE_SEP_FG: Color32 = Color32::from_rgb(0x40, 0x40, 0x40);
/// `FusionUI.dll:0x180021d60` (`LVColor.Text_Primary`): `#E0E0E0`.
const PLAYER_TIMECODE_TOTAL_FG: Color32 = Color32::from_rgb(0xE0, 0xE0, 0xE0);
/// `ControlItem.qml:140, 158` disabled timecode color: `"#343435"`.
const PLAYER_TIMECODE_DISABLED_FG: Color32 = Color32::from_rgb(0x34, 0x34, 0x35);

#[derive(Debug, Clone, Copy, PartialEq)]
struct PlayerTimecodeLayout {
    cur_pos: Pos2,
    sep_pos: Pos2,
    tot_pos: Pos2,
    meter_x: f32,
}

/// Computes exact horizontal & vertical positions of CapCut 10.0 `ControlItem.qml:124-188`
/// (`timeTextRowLayout`: `progressText` -> `4px` -> `sepLine "/"` -> `4px` -> `totalTextEntity`
/// -> `12px` -> `AudioIndicatorIcon`), using fixed `LVFont.getTextRect(font, "00:00:00:00").width`
/// slots so `/` and total duration never jitter horizontally during playback or scrubbing.
fn compute_player_timecode_layout(
    ctrl_rect: Rect,
    slot_w: f32,
    sep_w: f32,
) -> PlayerTimecodeLayout {
    let cy = ctrl_rect.center().y.round();
    let cur_x = (ctrl_rect.min.x + PLAYER_TIMECODE_LEFT_MARGIN).round();
    let sep_x = (cur_x + slot_w + PLAYER_TIMECODE_ROW_SPACING).round();
    let tot_x = (sep_x + sep_w + PLAYER_TIMECODE_ROW_SPACING).round();
    let meter_x = (tot_x + slot_w + PLAYER_AUDIO_INDICATOR_GAP).round();
    PlayerTimecodeLayout {
        cur_pos: Pos2::new(cur_x, cy),
        sep_pos: Pos2::new(sep_x, cy),
        tot_pos: Pos2::new(tot_x, cy),
        meter_x,
    }
}

fn resolve_player_timecode_colors(enabled: bool) -> (Color32, Color32, Color32) {
    if enabled {
        (
            PLAYER_TIMECODE_CURRENT_FG,
            PLAYER_TIMECODE_SEP_FG,
            PLAYER_TIMECODE_TOTAL_FG,
        )
    } else {
        // `ControlItem.qml:151`: `sepLine` stays `LVColor.Line_Level3` even when disabled.
        (
            PLAYER_TIMECODE_DISABLED_FG,
            PLAYER_TIMECODE_SEP_FG,
            PLAYER_TIMECODE_DISABLED_FG,
        )
    }
}

/// Panel 4: Right Full-Height Player (`Player.qml` + `ControlItem.qml` + `AudioIndicatorIcon.qml`).
fn show_player_panel(
    ui: &mut egui::Ui,
    rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let (header_rect, body_rect) =
        paint_panel_shell(ui.painter(), rect, EditorLayoutMetrics::PANEL_HEADER_HEIGHT);
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let header_bg = rgb(EditorPalette::PANEL_HEADER_BG);
    let panel_bg = rgb(EditorPalette::PANEL_BG);
    let now = ui.input(|i| i.time);

    // Header: `"Previewing — video"` when a Media bin asset is selected, else `"Player-Timeline 01"`.
    let selected_asset = state.selected_media().cloned();
    let header_title: &str = selected_asset
        .as_ref()
        .map_or(state.player_title.as_str(), |a| a.kind.preview_header_label());
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((header_rect.min.x + 12.0).round(), header_rect.center().y.round()),
        header_title,
        12.0,
        CtWeight::Regular,
        rgb(EditorPalette::TEXT_PRIMARY),
        header_bg,
    );
    // Player More Menu (`Player.qml` L477-501: `width: 30`, `rightMargin: 8`, `topMargin: 5`, `bottomMargin: 5`, `opacity: 0.5` when idle/empty).
    let menu_rect = Rect::from_min_size(
        Pos2::new((header_rect.max.x - 8.0 - 30.0).round(), (header_rect.min.y + 5.0).round()),
        Vec2::new(30.0, (header_rect.height() - 10.0).max(20.0)),
    );
    let menu_resp = ui.interact(menu_rect, egui::Id::NULL.with("ed_player_menu"), Sense::click());
    let menu_tint = if ui_state.player_menu_open || menu_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        ui.painter().rect_filled(
            menu_rect,
            CornerRadius::same(4),
            Color32::from_rgba_unmultiplied(255, 255, 255, 16),
        );
        Color32::from_rgb(0xE0, 0xE0, 0xE6)
    } else {
        Color32::from_rgba_unmultiplied(255, 255, 255, 128)
    };
    ui.painter().image(
        editor_icons.player_menu.id(),
        menu_rect,
        uv,
        menu_tint,
    );
    if menu_resp.clicked() {
        ui_state.player_menu_open = !ui_state.player_menu_open;
        if ui_state.player_menu_open {
            ui_state.player_bar_popup = None;
        }
    }

    if ui_state.player_menu_open {
        show_player_menu_popup(ui, menu_rect, ui_state, editor_icons, cleartype_text, now);
    }

    // Bottom Player Transport Bar (`ControlItem.qml`: `height: 36`).
    let ctrl_h = EditorLayoutMetrics::PLAYER_CONTROL_HEIGHT;
    let ctrl_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x, (body_rect.max.y - ctrl_h).max(body_rect.min.y)),
        body_rect.max,
    );

    // Live Preview Canvas (`Player.qml` L621-624: `topMargin: 1, left/right/bottomMargin: 8`).
    // Snap `frame_rect` to exact integer physical display pixels (`ppp`) so 1:1 Lanczos-3 frames
    // render with zero sub-pixel offset and zero GPU bilinear softening.
    let canvas_rect = Rect::from_min_max(
        Pos2::new(body_rect.min.x + 8.0, body_rect.min.y + 1.0),
        Pos2::new(body_rect.max.x - 8.0, (ctrl_rect.min.y - 8.0).max(body_rect.min.y + 8.0)),
    );
    if canvas_rect.is_positive() {
        let ppp = ui.ctx().pixels_per_point().clamp(0.5, 4.0);
        ui_state.player_canvas_phys_size = (
            ((canvas_rect.width() * ppp).floor() as u32).max(2),
            ((canvas_rect.height() * ppp).floor() as u32).max(2),
        );
    }
    let preview_hovering = selected_asset.is_none() && ui_state.preview_axis_hover_secs.is_some();
    let display_timeline_secs = ui_state
        .preview_axis_hover_secs
        .unwrap_or(state.timeline_playhead_secs);
    let active_timeline = selected_asset.is_none().then(|| {
        state
            .active_visible_video_clip_at(display_timeline_secs)
            .map(|(c, a)| (c.clone(), a.clone()))
    }).flatten();
    let has_timeline = !state.timeline_clips.is_empty();
    let zoom_factor = ui_state.player_zoom.factor();
    if zoom_factor <= 1.0 + 1e-4 {
        ui_state.player_pan_norm = Vec2::ZERO;
    }
    let mut timeline_canvas_is_portrait = false;
    let mut active_zoomed_frame: Option<Rect> = None;

    if let Some(ref asset) = selected_asset {
        ui_state.player_edit_drag = None;
        let (src_w, src_h) = if asset.width > 0 && asset.height > 0 {
            (asset.width as f32, asset.height as f32)
        } else {
            ui_state
                .player_live_texture
                .as_ref()
                .and_then(|(id, tex)| (*id == asset.id).then_some(tex))
                .or_else(|| ui_state.media_textures.get(&asset.id))
                .map_or((0.0, 0.0), |tex| {
                    let ts = tex.resolution_vec2();
                    (ts.x, ts.y)
                })
        };
        if src_w > 0.0 && src_h > 0.0 && canvas_rect.is_positive() {
            let ppp = ui.ctx().pixels_per_point().clamp(0.5, 4.0);
            let (raw_frame_rect, raw_phys) =
                compute_player_frame_rect_zoomed(canvas_rect, src_w, src_h, zoom_factor, ppp);
            active_zoomed_frame = Some(raw_frame_rect);
            let frame_rect = apply_player_zoom_pan(
                raw_frame_rect,
                canvas_rect,
                zoom_factor,
                ui_state.player_pan_norm,
                ppp,
            );
            let frame_phys = apply_playback_quality_dims(raw_phys, ui_state.player_quality);
            ui_state.player_target_phys_size = frame_phys;

            if asset.kind == MediaAssetKind::Video {
                ui_state
                    .scrub_cache
                    .ensure_cached(asset, frame_phys, ui.ctx().clone());
            }

            // When paused on a video, automatically decode a crisp Lanczos-3 frame at the exact
            // Player physical pixel size (scaled by active `Playback quality` setting).
            if asset.kind == MediaAssetKind::Video && !state.is_playing {
                let target_phys = media_playback::compute_viewport_playback_dimensions(
                    asset.width,
                    asset.height,
                    frame_phys.0,
                    frame_phys.1,
                );
                let live_matches = ui_state.player_live_texture.as_ref().is_some_and(|(id, tex)| {
                    if *id != asset.id {
                        return false;
                    }
                    let [tw, th] = tex.resolution();
                    (tw as i32 - target_phys.0 as i32).abs() <= 4
                        && (th as i32 - target_phys.1 as i32).abs() <= 4
                });
                let req_key = (asset.id, target_phys.0, target_phys.1);
                if !live_matches && ui_state.player_still_req_key != Some(req_key) {
                    ui_state.player_still_req_key = Some(req_key);
                    ui_state.seek_worker.request(
                        asset.id,
                        asset.path.clone(),
                        state.preview_time_secs,
                        target_phys,
                        SeekMode::Exact,
                        ui.ctx().clone(),
                    );
                }
            }

            let preview_tex = ui_state
                .player_live_texture
                .as_ref()
                .and_then(|(id, tex)| (*id == asset.id).then_some(tex))
                .or_else(|| ui_state.media_textures.get(&asset.id));
            if let Some(tex) = preview_tex {
                let canvas_painter = ui.painter().with_clip_rect(canvas_rect);
                canvas_painter.rect_filled(frame_rect, CornerRadius::ZERO, Color32::BLACK);
                canvas_painter.image(tex.id(), frame_rect, uv, Color32::WHITE);
                if ui_state.player_operator_safe_area {
                    paint_player_safe_area_overlay(
                        &canvas_painter,
                        frame_rect,
                        canvas_rect,
                        true,
                        None,
                    );
                }
            }
        }
    } else if has_timeline {
        let canvas_dims = state.timeline_canvas_dimensions().or_else(|| {
            active_timeline.as_ref().and_then(|(_, a)| {
                (a.width > 0 && a.height > 0).then_some((a.width, a.height))
            })
        });
        let (canvas_w, canvas_h) = canvas_dims.map_or_else(
            || {
                active_timeline
                    .as_ref()
                    .and_then(|(_, a)| {
                        ui_state
                            .player_live_texture
                            .as_ref()
                            .and_then(|(id, tex)| (*id == a.id).then_some(tex))
                            .or_else(|| ui_state.media_textures.get(&a.id))
                            .map(|tex| {
                                let ts = tex.resolution_vec2();
                                (ts.x, ts.y)
                            })
                    })
                    .unwrap_or((0.0, 0.0))
            },
            |(w, h)| (w as f32, h as f32),
        );
        timeline_canvas_is_portrait = canvas_h > canvas_w && canvas_w > 0.0;
        if canvas_w > 0.0 && canvas_h > 0.0 && canvas_rect.is_positive() {
            let ppp = ui.ctx().pixels_per_point().clamp(0.5, 4.0);
            let (raw_base_rect, raw_phys) =
                compute_player_frame_rect_zoomed(canvas_rect, canvas_w, canvas_h, zoom_factor, ppp);
            active_zoomed_frame = Some(raw_base_rect);
            let base_rect = apply_player_zoom_pan(
                raw_base_rect,
                canvas_rect,
                zoom_factor,
                ui_state.player_pan_norm,
                ppp,
            );
            let frame_phys = apply_playback_quality_dims(raw_phys, ui_state.player_quality);
            ui_state.player_target_phys_size = frame_phys;
            let visible_canvas_clip = base_rect.intersect(canvas_rect);

            // CapCut 10.0 `EditControl.qml` + `EditPanel.qml`: process direct canvas transform
            // interactions (move, corner scale, rotate, top-left delete, click-to-select) BEFORE
            // painting the video frame so both video and selection handles move with zero-frame lag.
            let minimap_rect = (zoom_factor > 1.0 + 1e-4)
                .then(|| {
                    compute_player_minimap_layout(
                        canvas_rect,
                        raw_base_rect,
                        zoom_factor,
                        ui_state.player_pan_norm,
                    )
                    .map(|m| m.global_rect)
                })
                .flatten();
            let edit_hovered_corner = update_player_edit_control_interaction(
                ui,
                canvas_rect,
                base_rect,
                canvas_w,
                canvas_h,
                minimap_rect,
                state,
                ui_state,
            );

            // Re-read the active visible video clip after interactive transform / delete updates.
            let active_timeline = state
                .active_visible_video_clip_at(display_timeline_secs)
                .map(|(c, a)| (c.clone(), a.clone()));

            // Black composition viewport canvas (`base_rect`), shown even in empty gaps or when hidden.
            let canvas_painter = ui.painter().with_clip_rect(canvas_rect);
            canvas_painter.rect_filled(base_rect, CornerRadius::ZERO, Color32::BLACK);

            if let Some((ref clip, ref asset)) = active_timeline {
                let src_w = if asset.width > 0 { asset.width as f32 } else { canvas_w };
                let src_h = if asset.height > 0 { asset.height as f32 } else { canvas_h };
                let src_time = timeline_clip_effective_source_secs(clip, display_timeline_secs);
                if asset.kind == MediaAssetKind::Video {
                    ui_state
                        .scrub_cache
                        .ensure_cached(asset, frame_phys, ui.ctx().clone());
                }
                if asset.kind == MediaAssetKind::Video && !state.is_playing {
                    let target_phys = media_playback::compute_viewport_playback_dimensions(
                        asset.width,
                        asset.height,
                        frame_phys.0,
                        frame_phys.1,
                    );
                    if ui_state.playhead_scrubbing || preview_hovering {
                        // CapCut realtime scrubbing (`SeekMode::FastScrub` + in-memory frame cache):
                        // 0ms synchronous GPU texture swap from `ScrubCacheManager`, falling back
                        // to ONE coalesced `FastScrub` worker only before the cache covers `src_time`.
                        ui_state.timeline_still_key = None;
                        ui_state.timeline_seek_dirty = false;
                        if !ui_state.apply_cached_scrub_frame(ui.ctx(), asset.id, src_time, 0.35) {
                            let bucket = (src_time * 30.0).round() as i64;
                            if ui_state.last_fast_scrub_key != Some((asset.id, bucket)) {
                                ui_state.last_fast_scrub_key = Some((asset.id, bucket));
                                ui_state.seek_worker.request(
                                    asset.id,
                                    asset.path.clone(),
                                    src_time,
                                    target_phys,
                                    SeekMode::FastScrub,
                                    ui.ctx().clone(),
                                );
                            }
                        }
                    } else {
                        let src_ms = (src_time * 1000.0).round() as i64;
                        let req_key = (clip.id, target_phys.0, target_phys.1, src_ms);
                        if ui_state.timeline_still_key != Some(req_key) {
                            ui_state.timeline_still_key = Some(req_key);
                            ui_state.last_fast_scrub_key = None;
                            // On direct ruler jumps (or when no live texture exists for this asset),
                            // swap in the nearest cached frame synchronously before Exact Lanczos-3 arrives.
                            let needs_instant_preview = ui_state.timeline_seek_dirty
                                || ui_state
                                    .player_live_texture
                                    .as_ref()
                                    .is_none_or(|(id, _)| *id != asset.id);
                            if needs_instant_preview {
                                let _ = ui_state.apply_cached_scrub_frame(
                                    ui.ctx(),
                                    asset.id,
                                    src_time,
                                    0.35,
                                );
                            }
                            ui_state.timeline_seek_dirty = false;
                            ui_state.seek_worker.request(
                                asset.id,
                                asset.path.clone(),
                                src_time,
                                target_phys,
                                SeekMode::Exact,
                                ui.ctx().clone(),
                            );
                        }
                    }
                }

                let preview_tex = ui_state
                    .player_live_texture
                    .as_ref()
                    .and_then(|(id, tex)| (*id == asset.id).then_some(tex))
                    .or_else(|| ui_state.media_textures.get(&asset.id));
                let media_fit = fit_media_rect_in_canvas(base_rect, src_w, src_h);
                let draw_rect = apply_video_transform_rect(media_fit, src_w, &clip.transform);
                if let Some(tex) = preview_tex {
                    if visible_canvas_clip.is_positive() {
                        let clip_painter = ui.painter().with_clip_rect(visible_canvas_clip);
                        if clip.transform.rotate_deg.abs() < 1e-4 && !clip.quick_tools.mirror_h {
                            clip_painter.image(tex.id(), draw_rect, uv, Color32::WHITE);
                        } else {
                            paint_rotated_image_mirrored(
                                &clip_painter,
                                tex.id(),
                                draw_rect.center(),
                                draw_rect.size(),
                                clip.transform.rotate_deg.to_radians(),
                                clip.quick_tools.mirror_h,
                                Color32::WHITE,
                            );
                        }
                    }
                }
            }

            // CapCut `PlayerSafeArea.qml`: operator 5%/10% safe frame and portrait social-media HUD mask.
            let active_social = if timeline_canvas_is_portrait {
                ui_state.player_safe_area
            } else {
                PlayerSocialSafeArea::None
            };
            let social_tex = ui_state.social_safe_area_texture(ui.ctx(), active_social);
            if ui_state.player_operator_safe_area || social_tex.is_some() {
                paint_player_safe_area_overlay(
                    &canvas_painter,
                    base_rect,
                    canvas_rect,
                    ui_state.player_operator_safe_area,
                    social_tex,
                );
            }

            // CapCut 10.0 `EditControl.qml` + `EditPanel.qml`: cyan alignment snap guides,
            // rotated `1px #FFFFFF` selection frame, `16×16` top-left delete button (`close2.svg`),
            // `9×9` corner scale dots (`dotRT/dotLB/dotRB`), `16×16` bottom rotate handle (`rotation.svg`),
            // `70×24` white rotation angle pill, and custom rotated `30×20` `cursor_shape.svg` cursor.
            paint_player_edit_control_overlay(
                ui,
                canvas_rect,
                base_rect,
                canvas_w,
                canvas_h,
                state,
                ui_state,
                edit_hovered_corner,
                editor_icons,
                cleartype_text,
            );
        } else {
            ui_state.player_edit_drag = None;
        }
    } else {
        ui_state.player_edit_drag = None;
    }

    // CapCut `EditPanel.qml:115-145` + `VECreator.dll` `MiniMapView` (`0x1823c0680`/`0x1823c0750`/
    // `0x1823c0b70`): floating bottom-right minimap (`maxEdge: 64`, `rightMargin: 8`, `bottomMargin: 8`)
    // shown when `zoom > 100%`, supporting direct scope drag and middle-mouse canvas pan.
    if let Some(zoomed_frame_rect) = active_zoomed_frame {
        if zoom_factor > 1.0 + 1e-4 && canvas_rect.is_positive() {
            paint_and_interact_player_minimap(
                ui,
                canvas_rect,
                zoomed_frame_rect,
                zoom_factor,
                &mut ui_state.player_pan_norm,
            );
        }
    }

    let cy = ctrl_rect.center().y.round();
    let timecode_spec: Option<(f64, f64, f32)> = if let Some(ref asset) = selected_asset {
        Some((state.preview_time_secs, asset.duration_secs, asset.fps))
    } else if has_timeline {
        let fps = active_timeline
            .as_ref()
            .map(|(_, a)| a.fps)
            .or_else(|| {
                state
                    .timeline_clips
                    .first()
                    .and_then(|c| state.media_by_id(c.media_id))
                    .map(|a| a.fps)
            })
            .unwrap_or(30.0);
        Some((display_timeline_secs, state.timeline_duration_secs(), fps))
    } else {
        None
    };
    let (cur_tc, tot_tc, enabled_tc) = if let Some((cur_secs, tot_secs, fps)) = timecode_spec {
        (
            ImportedMediaAsset::format_timecode(cur_secs, fps),
            ImportedMediaAsset::format_timecode(tot_secs, fps),
            true,
        )
    } else {
        ("00:00:00:00".to_owned(), "00:00:00:00".to_owned(), false)
    };
    let (cur_fg, sep_fg, tot_fg) = resolve_player_timecode_colors(enabled_tc);
    let slot_w = cleartype_text.measure_width_tabular(
        ui,
        "00:00:00:00",
        PLAYER_TIMECODE_FONT_PX,
        CtWeight::Regular,
        tot_fg,
        panel_bg,
    );
    let sep_w = cleartype_text.measure_width(
        ui,
        "/",
        PLAYER_TIMECODE_SEP_FONT_PX,
        CtWeight::Regular,
        sep_fg,
        panel_bg,
    );
    let tc_layout = compute_player_timecode_layout(ctrl_rect, slot_w, sep_w);
    cleartype_text.paint_left_center_tabular_w(
        ui,
        tc_layout.cur_pos,
        &cur_tc,
        PLAYER_TIMECODE_FONT_PX,
        CtWeight::Regular,
        cur_fg,
        panel_bg,
    );
    cleartype_text.paint_left_center_w(
        ui,
        tc_layout.sep_pos,
        "/",
        PLAYER_TIMECODE_SEP_FONT_PX,
        CtWeight::Regular,
        sep_fg,
        panel_bg,
    );
    cleartype_text.paint_left_center_tabular_w(
        ui,
        tc_layout.tot_pos,
        &tot_tc,
        PLAYER_TIMECODE_FONT_PX,
        CtWeight::Regular,
        tot_fg,
        panel_bg,
    );

    // Stereo L/R 5-block audio level meter (`AudioIndicatorIcon.qml` / `VECreator.dll` `0x9449701`
    // `dBToRatio(db)`: 2 columns × 5 blocks; unlit `#373636`, green `#1C6F1C`, orange `#AC5702`,
    // red `#BE0301`; single clip lights 3 green bars, overlapping mixed tracks push into orange/red).
    const METER_THRESHOLDS: [f32; 5] = [0.85, 0.70, 0.44, 0.28, 0.10];
    let meter_x = tc_layout.meter_x;
    let meter_top = (cy - 7.0).round();
    let active_transport = selected_asset.is_some() || has_timeline;
    let active_meter = active_transport;
    for col_idx in 0..2 {
        let bx = meter_x + (col_idx as f32) * 7.0;
        let level = ui_state.audio_levels[col_idx];
        for row_idx in 0..5 {
            let by = meter_top + (row_idx as f32) * 3.0;
            let threshold = METER_THRESHOLDS[row_idx];
            let lit = active_meter && level >= threshold;
            let col = if !active_meter {
                Color32::from_rgb(0x33, 0x33, 0x36)
            } else if !lit {
                Color32::from_rgb(0x37, 0x36, 0x36)
            } else if row_idx == 0 {
                Color32::from_rgb(0xBE, 0x03, 0x01)
            } else if row_idx == 1 {
                Color32::from_rgb(0xAC, 0x57, 0x02)
            } else {
                Color32::from_rgb(0x1C, 0x6F, 0x1C)
            };
            ui.painter().rect_filled(
                Rect::from_min_size(Pos2::new(bx, by), Vec2::new(5.0, 2.0)),
                CornerRadius::same(1),
                col,
            );
        }
    }

    // Right-side CapCut 10.0 Player controls (`ControlItem.qml:199-617`):
    // `[Social Safe Area (portrait)]` `[Full]` `[🔍]` `[Ratio]` `|` `[⛶]`
    let show_safe_area = has_timeline && selected_asset.is_none() && timeline_canvas_is_portrait;
    let quality_label = ui_state.player_quality.badge_label();
    let ratio_label = player_canvas_ratio_badge_label(&state.details.aspect_ratio);
    let badge_enabled_fg = PLAYER_TIMECODE_TOTAL_FG; // `LVColor.Text_Primary` `#E0E0E0`
    let quality_text_w = cleartype_text.measure_width(
        ui,
        quality_label,
        PLAYER_BADGE_FONT_PX,
        CtWeight::Regular,
        badge_enabled_fg,
        panel_bg,
    );
    let ratio_text_w = cleartype_text.measure_width(
        ui,
        ratio_label,
        PLAYER_BADGE_FONT_PX,
        CtWeight::Regular,
        badge_enabled_fg,
        panel_bg,
    );
    let right_layout = compute_player_right_controls_layout(
        ctrl_rect,
        show_safe_area,
        quality_text_w,
        ratio_text_w,
    );

    // Centered Play/Pause button (`ControlItem.qml:619-654`: `28×28`, centered between left meter & right strip).
    let play_min_x = meter_x + 28.0;
    let play_max_x = (right_layout.leftmost_x() - 18.0).max(play_min_x);
    let play_cx = ctrl_rect.center().x.clamp(play_min_x, play_max_x).round();
    let play_rect = Rect::from_center_size(Pos2::new(play_cx, cy), Vec2::splat(26.0));
    let play_resp = ui.interact(play_rect, egui::Id::NULL.with("ed_player_play"), Sense::click());
    if play_resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }
    let play_tex = if state.is_playing {
        &editor_icons.player_pause
    } else {
        &editor_icons.player_play
    };
    let play_tint = if active_transport {
        if play_resp.hovered() {
            Color32::WHITE
        } else {
            Color32::from_rgb(0xE0, 0xE0, 0xE6)
        }
    } else if play_resp.hovered() {
        Color32::from_rgb(0xB0, 0xB0, 0xB8)
    } else {
        Color32::from_rgb(0x64, 0x64, 0x6A)
    };
    ui.painter().image(play_tex.id(), play_rect, uv, play_tint);
    if play_resp.clicked() && active_transport {
        if selected_asset.is_some() {
            toggle_media_preview_playback(state, ui_state, ui.ctx());
        } else {
            toggle_timeline_playback(state, ui_state, ui.ctx());
        }
    }

    let window_rect = ui.ctx().content_rect();
    let mut hover_tip: Option<(Pos2, &'static str)> = None;
    let disabled_icon_tint = Color32::from_rgba_unmultiplied(255, 255, 255, 51); // `opacity: 0.2`

    // 1. Social media safe-area preview (`ControlItem.qml:199-253`: `24×24`, `off_tiktok` / `on_*`).
    if let Some(safe_rect) = right_layout.safe_area_rect {
        let safe_resp = ui.interact(safe_rect, egui::Id::NULL.with("ed_player_safe_area"), Sense::click());
        let safe_open = ui_state.player_bar_popup == Some(PlayerBarPopup::SafeArea);
        if safe_resp.hovered() || safe_open {
            if safe_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                if !safe_open {
                    hover_tip = Some((
                        player_bar_tooltip_anchor(safe_rect, window_rect),
                        "Social media preview",
                    ));
                }
            }
            ui.painter().rect_filled(
                safe_rect,
                CornerRadius::same(4),
                Color32::from_rgba_unmultiplied(255, 255, 255, 26),
            );
        }
        let safe_tex = match ui_state.player_safe_area {
            PlayerSocialSafeArea::None => &editor_icons.player_safe_off_tiktok,
            PlayerSocialSafeArea::TikTok => &editor_icons.player_safe_on_tiktok,
            PlayerSocialSafeArea::YouTubeShorts => &editor_icons.player_safe_on_youtube,
            PlayerSocialSafeArea::InstagramReels => &editor_icons.player_safe_on_instagram,
        };
        ui.painter().image(safe_tex.id(), safe_rect, uv, Color32::WHITE);
        if safe_resp.clicked() {
            ui_state.player_menu_open = false;
            ui_state.player_bar_popup = if safe_open { None } else { Some(PlayerBarPopup::SafeArea) };
        }
    }

    // 2. Playback quality badge (`ControlItem.qml:279-316`: `[Full]`, `1px` border, `radius: 1`, `10px`).
    let quality_enabled = active_transport;
    let quality_hit = right_layout.quality_rect.expand2(Vec2::new(2.0, 4.0));
    let quality_resp = ui.interact(quality_hit, egui::Id::NULL.with("ed_player_quality"), Sense::click());
    let quality_open = ui_state.player_bar_popup == Some(PlayerBarPopup::PlaybackQuality);
    let quality_fg = if quality_enabled {
        badge_enabled_fg
    } else {
        PLAYER_BADGE_DISABLED_FG
    };
    if quality_resp.hovered() {
        if quality_enabled {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if !quality_open {
            hover_tip = Some((
                player_bar_tooltip_anchor(right_layout.quality_rect, window_rect),
                "Playback quality",
            ));
        }
    }
    ui.painter().rect_stroke(
        right_layout.quality_rect,
        CornerRadius::same(1),
        Stroke::new(1.0, quality_fg),
        StrokeKind::Inside,
    );
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(
            right_layout.quality_rect.center().x.round(),
            right_layout.quality_rect.center().y.round(),
        ),
        quality_label,
        PLAYER_BADGE_FONT_PX,
        CtWeight::Regular,
        quality_fg,
        panel_bg,
    );
    if quality_resp.clicked() && quality_enabled {
        ui_state.player_menu_open = false;
        ui_state.player_bar_popup = if quality_open {
            None
        } else {
            Some(PlayerBarPopup::PlaybackQuality)
        };
    }

    // 3. Player zoom button (`ControlItem.qml:318-519`: `28×28`, `magnification_disable`/`enable`).
    let zoom_enabled = active_transport;
    let zoom_resp = ui.interact(right_layout.zoom_rect, egui::Id::NULL.with("ed_player_zoom"), Sense::click());
    let zoom_open = ui_state.player_bar_popup == Some(PlayerBarPopup::ZoomSlider);
    if zoom_resp.hovered() {
        if zoom_enabled {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if !zoom_open {
            hover_tip = Some((
                player_bar_tooltip_anchor(right_layout.zoom_rect, window_rect),
                "Zoom",
            ));
        }
    }
    let zoom_tex = if zoom_open {
        &editor_icons.player_scale_enable
    } else {
        &editor_icons.player_scale_disable
    };
    ui.painter().image(
        zoom_tex.id(),
        right_layout.zoom_rect,
        uv,
        if zoom_enabled { Color32::WHITE } else { disabled_icon_tint },
    );
    if zoom_resp.clicked() && zoom_enabled {
        ui_state.player_menu_open = false;
        ui_state.player_bar_popup = if zoom_open { None } else { Some(PlayerBarPopup::ZoomSlider) };
    }

    // 4. Canvas aspect ratio badge (`ControlItem.qml:521-581`: `[Ratio]`, `1px` border, `radius: 1`, `10px`).
    let ratio_enabled = has_timeline && selected_asset.is_none();
    let ratio_hit = right_layout.ratio_rect.expand2(Vec2::new(2.0, 4.0));
    let ratio_resp = ui.interact(ratio_hit, egui::Id::NULL.with("ed_player_ratio"), Sense::click());
    let ratio_open = ui_state.player_bar_popup == Some(PlayerBarPopup::AspectRatio);
    let ratio_fg = if ratio_enabled {
        badge_enabled_fg
    } else {
        PLAYER_BADGE_DISABLED_FG
    };
    if ratio_resp.hovered() {
        if ratio_enabled {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if !ratio_open {
            hover_tip = Some((
                player_bar_tooltip_anchor(right_layout.ratio_rect, window_rect),
                "Aspect ratio",
            ));
        }
    }
    ui.painter().rect_stroke(
        right_layout.ratio_rect,
        CornerRadius::same(1),
        Stroke::new(1.0, ratio_fg),
        StrokeKind::Inside,
    );
    cleartype_text.paint_center_w(
        ui,
        Pos2::new(
            right_layout.ratio_rect.center().x.round(),
            right_layout.ratio_rect.center().y.round(),
        ),
        ratio_label,
        PLAYER_BADGE_FONT_PX,
        CtWeight::Regular,
        ratio_fg,
        panel_bg,
    );
    if ratio_resp.clicked() && ratio_enabled {
        ui_state.player_menu_open = false;
        ui_state.player_bar_popup = if ratio_open { None } else { Some(PlayerBarPopup::AspectRatio) };
    }

    // 5. Vertical separator (`ControlItem.qml:583-590`: `1×8` `LVColor.Black4` `#29292D`).
    ui.painter().rect_filled(right_layout.vline_rect, CornerRadius::ZERO, PLAYER_VLINE_COLOR);

    // 6. Fullscreen toggle button (`ControlItem.qml:591-616`: `14×14`, `fullscreen.svg`).
    let fs_enabled = active_transport;
    let fs_hit = right_layout.fullscreen_rect.expand(4.0);
    let fs_resp = ui.interact(fs_hit, egui::Id::NULL.with("ed_player_fullscreen"), Sense::click());
    if fs_resp.hovered() {
        if fs_enabled {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        hover_tip = Some((
            player_bar_tooltip_anchor(right_layout.fullscreen_rect, window_rect),
            "Full screen",
        ));
    }
    ui.painter().image(
        editor_icons.player_fullscreen.id(),
        right_layout.fullscreen_rect,
        uv,
        if fs_enabled { Color32::WHITE } else { disabled_icon_tint },
    );
    if fs_resp.clicked() && fs_enabled {
        if ui_state.player_fullscreen_active {
            exit_player_fullscreen(ui, ui_state);
        } else {
            enter_player_fullscreen(ui, ui_state);
        }
    }

    if let Some((tip_pos, tip_text)) = hover_tip {
        paint_instant_lv_tooltip(ui, tip_pos, window_rect, tip_text, cleartype_text);
    }

    // Active Player bottom bar popup (`SafeArea`, `PlaybackQuality`, `ZoomSlider`, `AspectRatio`).
    match ui_state.player_bar_popup {
        Some(PlayerBarPopup::SafeArea) => {
            if let Some(safe_rect) = right_layout.safe_area_rect {
                show_player_safe_area_popup(
                    ui,
                    safe_rect,
                    window_rect,
                    ui_state,
                    editor_icons,
                    cleartype_text,
                );
            } else {
                ui_state.player_bar_popup = None;
            }
        }
        Some(PlayerBarPopup::PlaybackQuality) => {
            show_player_quality_popup(
                ui,
                quality_hit,
                window_rect,
                ui_state,
                editor_icons,
                cleartype_text,
            );
        }
        Some(PlayerBarPopup::ZoomSlider) => {
            show_player_zoom_popup(
                ui,
                right_layout.zoom_rect,
                window_rect,
                ui_state,
                editor_icons,
                cleartype_text,
            );
        }
        Some(PlayerBarPopup::AspectRatio) => {
            show_player_ratio_popup(
                ui,
                ratio_hit,
                window_rect,
                state,
                ui_state,
                editor_icons,
                cleartype_text,
            );
        }
        None => {}
    }
}

/// Computes the `anchor` for `paint_instant_lv_tooltip` (`tip_y = anchor.y + 11.0`, `tip_h = 18.0`)
/// so Player bottom-bar tooltips sit cleanly **below** the button when room exists (matching CapCut's
/// top-docked Default/Media/Adjustment layouts) and cleanly **above** when near the window bottom.
fn player_bar_tooltip_anchor(btn_rect: Rect, window_rect: Rect) -> Pos2 {
    if btn_rect.max.y + 6.0 + 18.0 + 4.0 <= window_rect.max.y {
        Pos2::new(btn_rect.center().x, btn_rect.max.y - 5.0)
    } else {
        Pos2::new(btn_rect.center().x, btn_rect.min.y - 35.0)
    }
}

/// Paints CapCut `PlayerSafeArea.qml` overlays over `base_rect`:
/// - `operator_safe`: 5% action-safe & 10% title-safe `0.5px` white inset rectangles (`L43-62`).
/// - `social_tex`: exact CapCut 10.0 `144×256` vector-rasterized `mask_tiktok.svg` /
///   `mask_youtube.svg` / `mask_instagram.svg` texture with `#60000000` `DropShadow` (`L21-104`).
fn paint_player_safe_area_overlay(
    canvas_painter: &egui::Painter,
    base_rect: Rect,
    canvas_rect: Rect,
    operator_safe: bool,
    social_tex: Option<egui::TextureId>,
) {
    let clip = base_rect.intersect(canvas_rect);
    if !clip.is_positive() {
        return;
    }
    let painter = canvas_painter.with_clip_rect(clip);
    if operator_safe {
        let white_thin = Stroke::new(0.75, Color32::from_rgba_unmultiplied(255, 255, 255, 210));
        for frac in [0.05_f32, 0.10_f32] {
            let inset = Rect::from_min_max(
                Pos2::new(
                    base_rect.min.x + base_rect.width() * frac,
                    base_rect.min.y + base_rect.height() * frac,
                ),
                Pos2::new(
                    base_rect.max.x - base_rect.width() * frac,
                    base_rect.max.y - base_rect.height() * frac,
                ),
            );
            painter.rect_stroke(inset, CornerRadius::ZERO, white_thin, StrokeKind::Inside);
        }
    }
    if let Some(tex_id) = social_tex {
        let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
        painter.image(tex_id, base_rect, uv, Color32::WHITE);
    }
}

/// Exact CapCut 10.0 `LVMenu` + `LVMenuWithTitle` + `LVCheckMenuItem` geometry for the
/// Social Media Preview popup (`ControlItem.qml:231-247`, `menuItemPreferWidth: 250`,
/// `contentPadding: 6`, `titleHeight: 44`, `menuItemHeight: 36`, divider only before `None`,
/// cyan checkmark aligned on the RIGHT edge).
#[derive(Debug, Clone, Copy, PartialEq)]
struct PlayerSafeAreaPopupLayout {
    size: Vec2,
    title_pos: Pos2,
    subtitle_pos: Pos2,
    subtitle_max_w: f32,
    platform_rows: [Rect; 3],
    divider_y: f32,
    none_row: Rect,
    icon_x: f32,
    platform_text_x: f32,
    none_text_x: f32,
    check_center_x: f32,
}

fn compute_player_safe_area_popup_layout(origin: Pos2) -> PlayerSafeAreaPopupLayout {
    const MENU_PAD_X: f32 = 6.0;
    const MENU_PAD_Y: f32 = 4.0;
    const ITEM_W: f32 = 250.0;
    const TITLE_H: f32 = 44.0;
    const ROW_H: f32 = 36.0;
    const DIV_H: f32 = 5.0;

    let pop_w = ITEM_W + MENU_PAD_X * 2.0; // 262.0
    let pop_h = MENU_PAD_Y + TITLE_H + ROW_H * 3.0 + DIV_H + ROW_H + MENU_PAD_Y; // 201.0
    let left_x = origin.x + MENU_PAD_X + 8.0; // +14.0 (`contentPadding 6 + leftMargin 8`)
    let top_rows_y = origin.y + MENU_PAD_Y + TITLE_H; // +48.0

    let row_rect = |y: f32| {
        Rect::from_min_size(Pos2::new(origin.x + MENU_PAD_X, y), Vec2::new(ITEM_W, ROW_H))
    };
    let platform_rows = [
        row_rect(top_rows_y),
        row_rect(top_rows_y + ROW_H),
        row_rect(top_rows_y + ROW_H * 2.0),
    ];
    let divider_y = top_rows_y + ROW_H * 3.0 + 2.0; // +158.0 (`rel_y = 157` inside #303030)
    let none_row = row_rect(top_rows_y + ROW_H * 3.0 + DIV_H); // +161.0

    PlayerSafeAreaPopupLayout {
        size: Vec2::new(pop_w, pop_h),
        title_pos: Pos2::new(left_x, origin.y + 16.5),
        subtitle_pos: Pos2::new(left_x, origin.y + 33.0),
        subtitle_max_w: ITEM_W - 16.0, // 234.0
        platform_rows,
        divider_y,
        none_row,
        icon_x: left_x,                 // +14.0 (`24×24` icon; phone box starts at +19)
        platform_text_x: left_x + 28.0, // +42.0 (`24px icon + 4px spacing`)
        none_text_x: left_x,            // +14.0 (`LVCheckMenuItem` hides empty iconLoader)
        check_center_x: origin.x + pop_w - MENU_PAD_X - 14.0, // right-aligned `hook.svg`
    }
}

/// Truncates `text` with `"..."` to fit within `max_w` (matching Qt `Text.ElideRight`).
fn elide_text_right(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    text: &str,
    font_px: f32,
    weight: CtWeight,
    fg: Color32,
    bg: Color32,
    max_w: f32,
) -> (String, bool) {
    if cleartype_text.measure_width(ui, text, font_px, weight, fg, bg) <= max_w {
        return (text.to_owned(), false);
    }
    let ellipsis = "...";
    let ell_w = cleartype_text.measure_width(ui, ellipsis, font_px, weight, fg, bg);
    let budget = (max_w - ell_w).max(8.0);
    let mut best = String::new();
    for (idx, _) in text.char_indices().skip(1) {
        let prefix = &text[..idx];
        if cleartype_text.measure_width(ui, prefix, font_px, weight, fg, bg) <= budget {
            best = prefix.to_owned();
        } else {
            break;
        }
    }
    let trimmed = best.trim_end();
    (format!("{trimmed}{ellipsis}"), true)
}

/// CapCut 10.0 `ControlItem.qml:231-247` + `LVMenuWithTitle.qml` + `LVCheckMenuItem.qml`
/// (`262×201`, `radius: 8`, `titleHeight: 44`, 3×`36px` platform rows with left `24×24` icons,
/// `#404040` divider before `None`, cyan `✓` on the RIGHT edge).
fn show_player_safe_area_popup(
    ui: &egui::Ui,
    anchor: Rect,
    window_rect: Rect,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let probe = compute_player_safe_area_popup_layout(Pos2::ZERO);
    let pop_size = probe.size;
    let pop_x = (anchor.center().x - pop_size.x * 0.5)
        .clamp(
            window_rect.min.x + 8.0,
            (window_rect.max.x - pop_size.x - 8.0).max(window_rect.min.x + 8.0),
        )
        .round();
    let pop_y = (anchor.min.y - pop_size.y - 6.0)
        .clamp(
            window_rect.min.y + 8.0,
            (window_rect.max.y - pop_size.y - 8.0).max(window_rect.min.y + 8.0),
        )
        .round();
    let pop_pos = Pos2::new(pop_x, pop_y);
    let pop_rect = Rect::from_min_size(pop_pos, pop_size);
    let mut close = false;
    let mut sub_tip: Option<(Pos2, &'static str)> = None;

    const SUBTITLE_FULL: &str = "What you see may vary depending on your device.";
    let platform_items: [(PlayerSocialSafeArea, &str, &egui::TextureHandle); 3] = [
        (PlayerSocialSafeArea::TikTok, "TikTok", &editor_icons.player_safe_menu_tiktok),
        (
            PlayerSocialSafeArea::YouTubeShorts,
            "YouTube Shorts",
            &editor_icons.player_safe_menu_youtube,
        ),
        (
            PlayerSocialSafeArea::InstagramReels,
            "Instagram Reels",
            &editor_icons.player_safe_menu_instagram,
        ),
    ];

    egui::Area::new(egui::Id::NULL.with("ed_player_safe_area_popup"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pop_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(pop_size, Sense::hover());
            let layout = compute_player_safe_area_popup_layout(rect.min);
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            let hover_bg = Color32::from_rgb(0x40, 0x40, 0x40); // `LVColor.Alpha8W_White_008` over `#303030`
            let title_fg = rgb(EditorPalette::TEXT_PRIMARY);
            let sub_fg = Color32::from_rgb(0x8E, 0x8E, 0x94);
            paint_lv_menu_surface(ui.painter(), rect, 8);

            // Header (`LVMenuWithTitle.qml`: `titleHeight: 44`, NO separator under subtitle).
            cleartype_text.paint_left_center_w(
                ui,
                layout.title_pos,
                "Preview your video for social media",
                12.0,
                CtWeight::Medium,
                title_fg,
                menu_bg,
            );
            let (sub_elided, sub_truncated) = elide_text_right(
                ui,
                cleartype_text,
                SUBTITLE_FULL,
                10.5,
                CtWeight::Regular,
                sub_fg,
                menu_bg,
                layout.subtitle_max_w,
            );
            cleartype_text.paint_left_center_w(
                ui,
                layout.subtitle_pos,
                &sub_elided,
                10.5,
                CtWeight::Regular,
                sub_fg,
                menu_bg,
            );
            if sub_truncated {
                let sub_hit = Rect::from_min_size(
                    Pos2::new(layout.subtitle_pos.x, layout.subtitle_pos.y - 8.0),
                    Vec2::new(layout.subtitle_max_w, 16.0),
                );
                if ui.interact(sub_hit, egui::Id::NULL.with("ed_psafe_sub"), Sense::hover()).hovered()
                {
                    sub_tip = Some((
                        Pos2::new(sub_hit.center().x, rect.min.y - 35.0),
                        SUBTITLE_FULL,
                    ));
                }
            }

            // 3 social platform items (`LVCheckMenuItem.qml`: `height: 36`, icon left, cyan `✓` right).
            for (idx, (mode, label, tex)) in platform_items.iter().enumerate() {
                let row = layout.platform_rows[idx];
                let bg_rect = row.shrink2(Vec2::new(0.0, 2.0)); // `menuSpacing / 2 = 2`
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_psafe_opt", idx)), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(bg_rect, CornerRadius::same(4), hover_bg);
                    hover_bg
                } else {
                    menu_bg
                };
                let ic_rect = Rect::from_min_size(
                    Pos2::new(layout.icon_x, (row.center().y - 12.0).round()),
                    Vec2::splat(24.0),
                );
                ui.painter().image(tex.id(), ic_rect, uv, Color32::WHITE);
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(layout.platform_text_x, row.center().y.round()),
                    label,
                    12.0,
                    CtWeight::Regular,
                    title_fg,
                    rbg,
                );
                if ui_state.player_safe_area == *mode {
                    let chk_rect = Rect::from_center_size(
                        Pos2::new(layout.check_center_x.round(), row.center().y.round()),
                        Vec2::splat(28.0),
                    );
                    ui.painter()
                        .image(editor_icons.menu_check_cyan.id(), chk_rect, uv, Color32::WHITE);
                }
                if resp.clicked() {
                    ui_state.player_safe_area = *mode;
                    close = true;
                }
            }

            // Divider ONLY between `Instagram Reels` and `None` (`#404040` `1px`).
            ui.painter().hline(
                (rect.min.x + 6.0)..=(rect.max.x - 6.0),
                layout.divider_y.round(),
                Stroke::new(1.0, Color32::from_rgb(0x40, 0x40, 0x40)),
            );

            // `None` row (`LVCheckMenuItem.qml`: no icon -> flush left at `+14`, cyan `✓` on right).
            let none_row = layout.none_row;
            let none_bg = none_row.shrink2(Vec2::new(0.0, 2.0));
            let none_resp = ui.interact(none_row, egui::Id::NULL.with("ed_psafe_none"), Sense::click());
            let nrbg = if none_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                ui.painter().rect_filled(none_bg, CornerRadius::same(4), hover_bg);
                hover_bg
            } else {
                menu_bg
            };
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(layout.none_text_x, none_row.center().y.round()),
                "None",
                12.0,
                CtWeight::Regular,
                title_fg,
                nrbg,
            );
            if ui_state.player_safe_area == PlayerSocialSafeArea::None {
                let chk_rect = Rect::from_center_size(
                    Pos2::new(layout.check_center_x.round(), none_row.center().y.round()),
                    Vec2::splat(28.0),
                );
                ui.painter()
                    .image(editor_icons.menu_check_cyan.id(), chk_rect, uv, Color32::WHITE);
            }
            if none_resp.clicked() {
                ui_state.player_safe_area = PlayerSocialSafeArea::None;
                close = true;
            }
        });

    if let Some((tip_pos, tip_text)) = sub_tip {
        paint_instant_lv_tooltip(ui, tip_pos, window_rect, tip_text, cleartype_text);
    }

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| pop_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !pop_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.player_bar_popup = None;
    }
}

/// Exact CapCut 10.0 `LVMenu.qml` + `VEShortcutMenuItem.qml` (`height: tip.length > 0 ? 46 : ...`,
/// `checkimage: 14×14` left vertically centered, `textColunm` `spacing: 4`, `334×192`, `radius: 8`)
/// layout for the Player `Playback quality` popup menu.
#[derive(Debug, Clone, Copy, PartialEq)]
struct PlayerQualityPopupLayout {
    size: Vec2,
    rows: [Rect; 4],
    check_center_x: f32,
    text_x: f32,
    title_offset_y: f32,
    subtext_offset_y: f32,
}

fn compute_player_quality_popup_layout(origin: Pos2) -> PlayerQualityPopupLayout {
    const MENU_PAD_X: f32 = 6.0;
    const MENU_PAD_Y: f32 = 4.0;
    const POP_W: f32 = 334.0; // `332px` `#303030` interior + `1px` border on each side
    const ROW_H: f32 = 46.0;  // `VEShortcutMenuItem.qml:40`: `tip.length > 0 ? 46 : ...`
    const ITEM_W: f32 = POP_W - MENU_PAD_X * 2.0; // 322.0

    let pop_h = MENU_PAD_Y + ROW_H * 4.0 + MENU_PAD_Y; // 192.0 (`190px` interior)
    let row_at = |idx: usize| {
        Rect::from_min_size(
            Pos2::new(origin.x + MENU_PAD_X, origin.y + MENU_PAD_Y + (idx as f32) * ROW_H),
            Vec2::new(ITEM_W, ROW_H),
        )
    };
    PlayerQualityPopupLayout {
        size: Vec2::new(POP_W, pop_h),
        rows: [row_at(0), row_at(1), row_at(2), row_at(3)],
        check_center_x: origin.x + 23.0, // `rel_x = 22.0` inside `#303030`
        text_x: origin.x + 42.0,         // `rel_x = 41.0` inside `#303030`
        title_offset_y: 14.5,            // `rel_y = 17.5, 63.5, 109.5, 155.5` inside `#303030`
        subtext_offset_y: 32.0,          // `rel_y = 35.0, 81.0, 127.0, 173.0` inside `#303030`
    }
}

/// CapCut 10.0 `VEPlayerViewModel::previewQualityMenu` (`VECreator.dll` `0x22da4b2` + `VEShortcutMenuItem.qml`):
/// Full / High / Medium / Low quality (`334×192`, `r=8`, `row_h=46`, left centered cyan check, `#FAFAFA` + `#747478`).
fn show_player_quality_popup(
    ui: &egui::Ui,
    anchor: Rect,
    window_rect: Rect,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let pop_size = compute_player_quality_popup_layout(Pos2::ZERO).size;
    let pop_x = (anchor.center().x - pop_size.x * 0.5)
        .clamp(
            window_rect.min.x + 8.0,
            (window_rect.max.x - pop_size.x - 8.0).max(window_rect.min.x + 8.0),
        )
        .round();
    let pop_y = (anchor.min.y - pop_size.y - 6.0)
        .clamp(
            window_rect.min.y + 8.0,
            (window_rect.max.y - pop_size.y - 8.0).max(window_rect.min.y + 8.0),
        )
        .round();
    let pop_pos = Pos2::new(pop_x, pop_y);
    let pop_rect = Rect::from_min_size(pop_pos, pop_size);
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_player_quality_popup"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pop_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(pop_size, Sense::hover());
            let layout = compute_player_quality_popup_layout(rect.min);
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            let hover_bg = Color32::from_rgb(0x40, 0x40, 0x40); // `LVColor.Alpha8W_White_008` over `#303030`
            let title_fg = Color32::from_rgb(0xFA, 0xFA, 0xFA); // `LVColor.White0_Text_Primary`
            let sub_fg = Color32::from_rgb(0x74, 0x74, 0x78);   // `LVColor.Grey1` (`max_r ≈ 113`)
            paint_lv_menu_surface(ui.painter(), rect, 8);

            for (idx, &mode) in PlayerPlaybackQuality::ALL.iter().enumerate() {
                let row = layout.rows[idx];
                let bg_rect = row.shrink2(Vec2::new(0.0, 2.0)); // `menuSpacing / 2 = 2`
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_pqual_opt", idx)), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(bg_rect, CornerRadius::same(4), hover_bg);
                    hover_bg
                } else {
                    menu_bg
                };
                if ui_state.player_quality == mode {
                    let chk_rect = Rect::from_center_size(
                        Pos2::new(layout.check_center_x.round(), row.center().y.round()),
                        Vec2::splat(28.0),
                    );
                    ui.painter()
                        .image(editor_icons.menu_check_cyan.id(), chk_rect, uv, Color32::WHITE);
                }
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(layout.text_x, (row.min.y + layout.title_offset_y).round()),
                    mode.menu_title(),
                    12.0,
                    CtWeight::Medium,
                    title_fg,
                    rbg,
                );
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(layout.text_x, (row.min.y + layout.subtext_offset_y).round()),
                    mode.menu_subtext(),
                    11.0,
                    CtWeight::Regular,
                    sub_fg,
                    rbg,
                );
                if resp.clicked() {
                    if ui_state.player_quality != mode {
                        ui_state.player_quality = mode;
                        ui_state.player_still_req_key = None;
                        ui_state.timeline_still_key = None;
                    }
                    close = true;
                }
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| pop_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !pop_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.player_bar_popup = None;
    }
}

/// Exact CapCut 10.0 `EditPanel.qml:115-145` + `VECreator.dll` `MiniMapView`:
/// - `initGlobalAreaSize` (`0x1823c0680`): `maxEdge = 64.0` sized to the video canvas aspect ratio
///   (e.g. `9:16` -> `36×64`, `16:9` -> `64×36`), anchored at `rightMargin: 8, bottomMargin: 8`.
/// - `initScopeAreaSize` (`0x1823c0750`): inner teal scope sized by visible viewport ratio
///   `(canvas_rect / zoomed_frame_rect)` clamped to `[0, 1]`.
/// - `paint` (`0x1823be810`/`0x1823bef20`/`0x1823bf5d0`): `#4D6C6C6C` + `Transparency_White_012`
///   fill & `1px` border (`#3B3B3B` / `#505050` over black) + `#6600C1CD` teal scope (`#237075`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct PlayerMiniMapLayout {
    global_rect: Rect,
    scope_rect: Rect,
}

fn compute_player_minimap_layout(
    canvas_rect: Rect,
    zoomed_frame_rect: Rect,
    zoom_factor: f32,
    pan_norm: Vec2,
) -> Option<PlayerMiniMapLayout> {
    if zoom_factor <= 1.0 + 1e-4 || !canvas_rect.is_positive() || !zoomed_frame_rect.is_positive() {
        return None;
    }
    const MAX_EDGE: f32 = 64.0;
    const MARGIN: f32 = 8.0;
    let ratio = (zoomed_frame_rect.width() / zoomed_frame_rect.height().max(1.0)).max(0.1);
    let (gw, gh) = if ratio >= 1.0 {
        (MAX_EDGE, (MAX_EDGE / ratio).round().clamp(12.0, MAX_EDGE))
    } else {
        ((MAX_EDGE * ratio).round().clamp(12.0, MAX_EDGE), MAX_EDGE)
    };
    let global_rect = Rect::from_min_size(
        Pos2::new(
            (canvas_rect.max.x - MARGIN - gw).round(),
            (canvas_rect.max.y - MARGIN - gh).round(),
        ),
        Vec2::new(gw, gh),
    );
    let vis_x = (canvas_rect.width() / zoomed_frame_rect.width().max(1.0)).clamp(0.0, 1.0);
    let vis_y = (canvas_rect.height() / zoomed_frame_rect.height().max(1.0)).clamp(0.0, 1.0);
    let sw = (gw * vis_x).clamp(6.0, gw).round();
    let sh = (gh * vis_y).clamp(6.0, gh).round();
    let travel_x = (gw - sw).max(0.0);
    let travel_y = (gh - sh).max(0.0);
    let px = pan_norm.x.clamp(-1.0, 1.0);
    let py = pan_norm.y.clamp(-1.0, 1.0);
    let sx = (global_rect.min.x + travel_x * (0.5 + 0.5 * px)).round();
    let sy = (global_rect.min.y + travel_y * (0.5 + 0.5 * py)).round();
    let scope_rect = Rect::from_min_size(Pos2::new(sx, sy), Vec2::new(sw, sh));
    Some(PlayerMiniMapLayout { global_rect, scope_rect })
}

/// Applies `MiniMapView`'s normalized `pan_norm` (`[-1.0..=1.0]`) translation to the zoomed Player
/// frame rect around `canvas_rect` (`EditPanel.qml:178-181`), clamped strictly to overflowing axes
/// and snapped to integer physical pixels.
fn apply_player_zoom_pan(
    frame_rect: Rect,
    canvas_rect: Rect,
    zoom_factor: f32,
    pan_norm: Vec2,
    ppp: f32,
) -> Rect {
    if zoom_factor <= 1.0 + 1e-4 {
        return frame_rect;
    }
    let max_dx = ((frame_rect.width() - canvas_rect.width()) * 0.5).max(0.0);
    let max_dy = ((frame_rect.height() - canvas_rect.height()) * 0.5).max(0.0);
    let dx = ((-pan_norm.x.clamp(-1.0, 1.0) * max_dx) * ppp).round() / ppp;
    let dy = ((-pan_norm.y.clamp(-1.0, 1.0) * max_dy) * ppp).round() / ppp;
    frame_rect.translate(Vec2::new(dx, dy))
}

fn paint_and_interact_player_minimap(
    ui: &egui::Ui,
    canvas_rect: Rect,
    zoomed_frame_rect: Rect,
    zoom_factor: f32,
    pan_norm: &mut Vec2,
) {
    let Some(mut mm) =
        compute_player_minimap_layout(canvas_rect, zoomed_frame_rect, zoom_factor, *pan_norm)
    else {
        return;
    };
    let resp = ui.interact(
        mm.global_rect,
        egui::Id::NULL.with("ed_player_minimap"),
        Sense::click_and_drag(),
    );
    if resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    } else if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::Grab);
    }
    if resp.clicked() || resp.dragged() {
        if let Some(pos) = resp.interact_pointer_pos() {
            let sw = mm.scope_rect.width();
            let sh = mm.scope_rect.height();
            let travel_x = (mm.global_rect.width() - sw).max(0.0);
            let travel_y = (mm.global_rect.height() - sh).max(0.0);
            let nx = if travel_x > 0.5 {
                (((pos.x - mm.global_rect.min.x - sw * 0.5) / travel_x).clamp(0.0, 1.0) - 0.5) * 2.0
            } else {
                0.0
            };
            let ny = if travel_y > 0.5 {
                (((pos.y - mm.global_rect.min.y - sh * 0.5) / travel_y).clamp(0.0, 1.0) - 0.5) * 2.0
            } else {
                0.0
            };
            *pan_norm = Vec2::new(nx.clamp(-1.0, 1.0), ny.clamp(-1.0, 1.0));
            if let Some(updated) = compute_player_minimap_layout(
                canvas_rect,
                zoomed_frame_rect,
                zoom_factor,
                *pan_norm,
            ) {
                mm = updated;
            }
        }
    }
    // Middle-button drag anywhere on the zoomed Player canvas also pans (`EditPanel.qml:196`).
    let mid_drag = ui.input(|i| {
        i.pointer.button_down(egui::PointerButton::Middle)
            && i.pointer.hover_pos().is_some_and(|p| canvas_rect.contains(p))
    });
    if mid_drag {
        let delta = ui.input(|i| i.pointer.delta());
        let max_dx = ((zoomed_frame_rect.width() - canvas_rect.width()) * 0.5).max(0.0);
        let max_dy = ((zoomed_frame_rect.height() - canvas_rect.height()) * 0.5).max(0.0);
        if max_dx > 0.5 {
            pan_norm.x = (pan_norm.x - delta.x / max_dx).clamp(-1.0, 1.0);
        }
        if max_dy > 0.5 {
            pan_norm.y = (pan_norm.y - delta.y / max_dy).clamp(-1.0, 1.0);
        }
        if let Some(updated) =
            compute_player_minimap_layout(canvas_rect, zoomed_frame_rect, zoom_factor, *pan_norm)
        {
            mm = updated;
        }
    }

    let painter = ui.painter().with_clip_rect(canvas_rect);
    // Exact CapCut 10.0 `VECreator.dll` `MiniMapView::paint` (`0x1823c0b70`):
    // 1. `#4D6C6C6C` base fill (`0x1823be810`),
    // 2. `LVColor::Transparency_White_012` overlay fill + `1px` border (`0x1823bef20`),
    // 3. `#6600C1CD` teal viewport scope rect (`0x1823bf5d0`).
    painter.rect_filled(
        mm.global_rect,
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(0x6C, 0x6C, 0x6C, 0x4D),
    );
    painter.rect(
        mm.global_rect,
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 29),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 29)),
        StrokeKind::Inside,
    );
    painter.rect_filled(
        mm.scope_rect,
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(0x00, 0xC1, 0xCD, 0x66),
    );
}

/// CapCut 10.0 `EditControl.qml` + `EditPanel.qml` interactive Player canvas transform constants.
const PLAYER_EDIT_ABSOR_DISTANCE_PX: f32 = 5.0; // EditControl.qml:44 `absorDistance: 5`
const PLAYER_EDIT_ABSOR_ANGLE_DEG: f32 = 4.0; // EditControl.qml:43 `absorAngle: 4`
const PLAYER_EDIT_DOT_WIDTH: f32 = 9.0; // EditControl.qml:45 `dotWidth: 9`
const PLAYER_EDIT_CLOSE_DOT_WIDTH: f32 = 16.0; // EditControl.qml:50 `closeDotWidth: 16`
const PLAYER_EDIT_CLOSE_ICON_SIZE: f32 = 10.0; // EditControl.qml:1564-1565 `width: 10; height: 10`
const PLAYER_EDIT_ROT_BTN_WIDTH: f32 = 16.0; // EditControl.qml:1885 `width: 16`
const PLAYER_EDIT_ROT_TOP_MARGIN: f32 = 11.0; // EditControl.qml:53 `rotationTopMargin: 11`
const PLAYER_EDIT_DOT_HIT_MARGIN: f32 = 4.0; // EditControl.qml:1451, 1906 `anchors.margins: -4`
const PLAYER_EDIT_ROT_PILL_MIN_W: f32 = 70.0; // EditControl.qml:2166 `width: 70`
const PLAYER_EDIT_ROT_PILL_H: f32 = 24.0; // EditControl.qml:2167 `height: 24`
const PLAYER_EDIT_ROT_PILL_TOP_MARGIN: f32 = 12.0; // EditControl.qml:2170 `anchors.topMargin: 12`
const PLAYER_EDIT_MIN_SIZE_PX: f32 = 10.0; // EditControl.qml:149-150 `minWidth/minHeight: 10`
const PLAYER_EDIT_DOT_VISIBLE_MIN_PX: f32 = 20.0; // EditControl.qml:147 `>= 20`
const PLAYER_EDIT_DOT_COLOR: Color32 = Color32::from_rgb(0xE0, 0xE0, 0xE0); // LVColor.Text_Primary
const PLAYER_EDIT_SNAP_LINE_COLOR: Color32 = Color32::from_rgb(0x00, 0xC1, 0xCD); // LVColor.Brand_Primary_Default
const PLAYER_EDIT_SCALE_MIN_PCT: f32 = 1.0; // EditControl.qml:514 `0.01`
const PLAYER_EDIT_SCALE_MAX_PCT: f32 = 5000.0; // CapCut 10.0 50x max scale
const PLAYER_EDIT_ROT_MIN_DEG: f32 = -9999.0; // EditControl.qml:110
const PLAYER_EDIT_ROT_MAX_DEG: f32 = 9999.0; // EditControl.qml:109
const PLAYER_EDIT_CURSOR_W: f32 = 30.0; // EditControl.qml:1537 `sourceSize: Qt.size(30, 20)`
const PLAYER_EDIT_CURSOR_H: f32 = 20.0;

/// Paints a textured quad rotated clockwise by `angle_rad` around `center`, with optional
/// horizontal mirror flip (`Mirror`, `mirror_1.svg`).
fn paint_rotated_image_mirrored(
    painter: &egui::Painter,
    texture_id: egui::TextureId,
    center: Pos2,
    size: Vec2,
    angle_rad: f32,
    mirror_h: bool,
    tint: Color32,
) {
    if size.x <= 0.0 || size.y <= 0.0 {
        return;
    }
    let hw = size.x * 0.5;
    let hh = size.y * 0.5;
    let (s, c) = angle_rad.sin_cos();
    let rot = |lx: f32, ly: f32| -> Pos2 {
        Pos2::new(center.x + lx * c - ly * s, center.y + lx * s + ly * c)
    };
    let (u0, u1) = if mirror_h { (1.0, 0.0) } else { (0.0, 1.0) };
    let mut mesh = egui::Mesh::with_texture(texture_id);
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rot(-hw, -hh),
        uv: Pos2::new(u0, 0.0),
        color: tint,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rot(hw, -hh),
        uv: Pos2::new(u1, 0.0),
        color: tint,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rot(hw, hh),
        uv: Pos2::new(u1, 1.0),
        color: tint,
    });
    mesh.vertices.push(egui::epaint::Vertex {
        pos: rot(-hw, hh),
        uv: Pos2::new(u0, 1.0),
        color: tint,
    });
    mesh.indices.extend_from_slice(&[0, 1, 2, 0, 2, 3]);
    painter.add(Shape::mesh(mesh));
}

/// Paints a textured quad rotated clockwise by `angle_rad` around `center`.
fn paint_rotated_image(
    painter: &egui::Painter,
    texture_id: egui::TextureId,
    center: Pos2,
    size: Vec2,
    angle_rad: f32,
    tint: Color32,
) {
    paint_rotated_image_mirrored(painter, texture_id, center, size, angle_rad, false, tint);
}

/// Rotated screen-space geometry of CapCut 10.0 `EditControl.qml` (`editArea`, `segmentOverArea`,
/// `dotLT`/`dotRT`/`dotLB`/`dotRB`, and `rotationBtn`).
#[derive(Debug, Clone, Copy)]
struct PlayerEditControlGeometry {
    center: Pos2,
    size: Vec2,
    rotation_deg: f32,
    lt: Pos2,
    rt: Pos2,
    rb: Pos2,
    lb: Pos2,
    rot_btn_center: Pos2,
    dots_visible: bool,
}

impl PlayerEditControlGeometry {
    #[must_use]
    const fn corner_pos(self, corner: PlayerEditCorner) -> Pos2 {
        match corner {
            PlayerEditCorner::Rt => self.rt,
            PlayerEditCorner::Lb => self.lb,
            PlayerEditCorner::Rb => self.rb,
        }
    }
}

/// Computes exact CapCut 10.0 `EditControl.qml` corner and rotation handle screen coordinates.
#[must_use]
fn compute_player_edit_geometry(draw_rect: Rect, rotation_deg: f32) -> PlayerEditControlGeometry {
    let center = draw_rect.center();
    let size = draw_rect.size();
    let hw = size.x * 0.5;
    let hh = size.y * 0.5;
    let (s, c) = rotation_deg.to_radians().sin_cos();
    let rot = |lx: f32, ly: f32| -> Pos2 {
        Pos2::new(center.x + lx * c - ly * s, center.y + lx * s + ly * c)
    };
    let rot_btn_offset_y =
        hh + PLAYER_EDIT_DOT_WIDTH * 0.5 + PLAYER_EDIT_ROT_TOP_MARGIN + PLAYER_EDIT_ROT_BTN_WIDTH * 0.5;
    PlayerEditControlGeometry {
        center,
        size,
        rotation_deg,
        lt: rot(-hw, -hh),
        rt: rot(hw, -hh),
        rb: rot(hw, hh),
        lb: rot(-hw, hh),
        rot_btn_center: rot(0.0, rot_btn_offset_y),
        dots_visible: size.x >= PLAYER_EDIT_DOT_VISIBLE_MIN_PX
            && size.y >= PLAYER_EDIT_DOT_VISIBLE_MIN_PX,
    }
}

/// Tests whether screen point `p` falls inside the rotated rectangle centered at `center`.
#[must_use]
fn point_in_rotated_box(p: Pos2, center: Pos2, size: Vec2, rotation_deg: f32) -> bool {
    if size.x <= 0.0 || size.y <= 0.0 {
        return false;
    }
    let d = p - center;
    let (s, c) = rotation_deg.to_radians().sin_cos();
    let lx = d.x * c + d.y * s;
    let ly = -d.x * s + d.y * c;
    lx.abs() <= size.x * 0.5 && ly.abs() <= size.y * 0.5
}

#[must_use]
fn is_right_angle_rotation(deg: f32) -> bool {
    let r = deg.rem_euclid(90.0);
    r < 0.05 || (90.0 - r) < 0.05
}

#[must_use]
fn is_half_turn_rotation(deg: f32) -> bool {
    let r = deg.rem_euclid(180.0);
    r < 0.05 || (180.0 - r) < 0.05
}

/// CapCut 10.0 `EditControl.qml:857-943` drag-move magnetic snapping (`absorDistance: 5px`,
/// `lineV`/`lineH` canvas center, `lineL`/`lineR`/`lineT`/`lineB` canvas edges when `rot % 90 == 0`,
/// optional 5%/10% operator safe-area guides, `±0.004` center deadzone, and `Ctrl` bypass).
#[must_use]
fn apply_player_edit_move_snap(
    candidate_center: Pos2,
    clip_size: Vec2,
    rotation_deg: f32,
    base_rect: Rect,
    operator_safe_area: bool,
    ctrl_held: bool,
) -> (Pos2, PlayerEditSnapGuides) {
    let mut guides = PlayerEditSnapGuides::default();
    if ctrl_held || !base_rect.is_positive() {
        return (candidate_center, guides);
    }

    let mut offset_x = 0.0_f32;
    let mut offset_y = 0.0_f32;
    let mut has_x = false;
    let mut has_y = false;

    let cx = base_rect.center().x;
    if (candidate_center.x - cx).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
        offset_x = cx - candidate_center.x;
        guides.line_v = true;
        has_x = true;
    }
    let cy = base_rect.center().y;
    if (candidate_center.y - cy).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
        offset_y = cy - candidate_center.y;
        guides.line_h = true;
        has_y = true;
    }

    if operator_safe_area {
        for frac in [0.05_f32, 0.10, 0.90, 0.95] {
            if !has_x {
                let lx = base_rect.min.x + base_rect.width() * frac;
                if (candidate_center.x - lx).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
                    offset_x = lx - candidate_center.x;
                    has_x = true;
                }
            }
            if !has_y {
                let ly = base_rect.min.y + base_rect.height() * frac;
                if (candidate_center.y - ly).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
                    offset_y = ly - candidate_center.y;
                    has_y = true;
                }
            }
        }
    }

    if is_right_angle_rotation(rotation_deg) {
        let (eff_w, eff_h) = if is_half_turn_rotation(rotation_deg) {
            (clip_size.x, clip_size.y)
        } else {
            (clip_size.y, clip_size.x)
        };
        let p1_x = candidate_center.x - eff_w * 0.5;
        let p4_x = candidate_center.x + eff_w * 0.5;
        let p1_y = candidate_center.y - eff_h * 0.5;
        let p4_y = candidate_center.y + eff_h * 0.5;

        for edge_x in [p1_x, p4_x] {
            if !has_x {
                if (edge_x - base_rect.max.x).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
                    offset_x = base_rect.max.x - edge_x;
                    guides.line_r = true;
                    has_x = true;
                } else if (edge_x - base_rect.min.x).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
                    offset_x = base_rect.min.x - edge_x;
                    guides.line_l = true;
                    has_x = true;
                } else if operator_safe_area {
                    for frac in [0.05_f32, 0.10, 0.90, 0.95] {
                        let lx = base_rect.min.x + base_rect.width() * frac;
                        if (edge_x - lx).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
                            offset_x = lx - edge_x;
                            has_x = true;
                            break;
                        }
                    }
                }
            }
        }
        for edge_y in [p1_y, p4_y] {
            if !has_y {
                if (edge_y - base_rect.min.y).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
                    offset_y = base_rect.min.y - edge_y;
                    guides.line_t = true;
                    has_y = true;
                } else if (edge_y - base_rect.max.y).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
                    offset_y = base_rect.max.y - edge_y;
                    guides.line_b = true;
                    has_y = true;
                } else if operator_safe_area {
                    for frac in [0.05_f32, 0.10, 0.90, 0.95] {
                        let ly = base_rect.min.y + base_rect.height() * frac;
                        if (edge_y - ly).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
                            offset_y = ly - edge_y;
                            has_y = true;
                            break;
                        }
                    }
                }
            }
        }

        // Light up any coincident edge guides after the final offset is chosen (e.g. centered full-size clip).
        let final_l = p1_x + offset_x;
        let final_r = p4_x + offset_x;
        let final_t = p1_y + offset_y;
        let final_b = p4_y + offset_y;
        if (final_l - base_rect.min.x).abs() <= 0.5 || (final_r - base_rect.min.x).abs() <= 0.5 {
            guides.line_l = true;
        }
        if (final_r - base_rect.max.x).abs() <= 0.5 || (final_l - base_rect.max.x).abs() <= 0.5 {
            guides.line_r = true;
        }
        if (final_t - base_rect.min.y).abs() <= 0.5 || (final_b - base_rect.min.y).abs() <= 0.5 {
            guides.line_t = true;
        }
        if (final_b - base_rect.max.y).abs() <= 0.5 || (final_t - base_rect.max.y).abs() <= 0.5 {
            guides.line_b = true;
        }
    }

    let mut snapped = candidate_center + Vec2::new(offset_x, offset_y);
    if is_right_angle_rotation(rotation_deg) {
        if ((snapped.x - base_rect.center().x) / base_rect.width().max(1.0)).abs() < 0.004 {
            snapped.x = base_rect.center().x;
        }
        if ((snapped.y - base_rect.center().y) / base_rect.height().max(1.0)).abs() < 0.004 {
            snapped.y = base_rect.center().y;
        }
    }
    (snapped, guides)
}

/// CapCut 10.0 `EditControl.qml:511-628` corner-scale snapping (`99%..101% -> 100%`,
/// `absorDistance: 5px` canvas edge snapping on `lineL`/`lineR`/`lineT`/`lineB`, uniform aspect
/// preservation, `minWidth/minHeight >= 10px`, and `Ctrl` bypass).
#[allow(clippy::too_many_arguments)]
#[must_use]
fn apply_player_edit_scale_snap(
    raw_scale_x_pct: f32,
    raw_scale_y_pct: f32,
    uniform_scale: bool,
    center: Pos2,
    orig_fit_size: Vec2,
    rotation_deg: f32,
    base_rect: Rect,
    operator_safe_area: bool,
    ctrl_held: bool,
) -> (f32, f32, PlayerEditSnapGuides) {
    let min_x_pct =
        ((PLAYER_EDIT_MIN_SIZE_PX / orig_fit_size.x.max(1.0)) * 100.0).max(PLAYER_EDIT_SCALE_MIN_PCT);
    let min_y_pct =
        ((PLAYER_EDIT_MIN_SIZE_PX / orig_fit_size.y.max(1.0)) * 100.0).max(PLAYER_EDIT_SCALE_MIN_PCT);
    let mut sx = raw_scale_x_pct.clamp(min_x_pct, PLAYER_EDIT_SCALE_MAX_PCT);
    let mut sy = if uniform_scale {
        sx
    } else {
        raw_scale_y_pct.clamp(min_y_pct, PLAYER_EDIT_SCALE_MAX_PCT)
    };
    let mut guides = PlayerEditSnapGuides::default();

    if ctrl_held || !base_rect.is_positive() || !is_right_angle_rotation(rotation_deg) {
        return (sx, sy, guides);
    }

    if sx > 99.0 && sx < 101.0 {
        sx = 100.0;
        if uniform_scale {
            sy = 100.0;
        }
    }
    if !uniform_scale && sy > 99.0 && sy < 101.0 {
        sy = 100.0;
    }

    let half_turn = is_half_turn_rotation(rotation_deg);
    let extents = |scale_x: f32, scale_y: f32| -> (f32, f32, f32, f32) {
        let w = orig_fit_size.x * (scale_x / 100.0);
        let h = orig_fit_size.y * (scale_y / 100.0);
        let (ew, eh) = if half_turn { (w, h) } else { (h, w) };
        (
            center.x - ew * 0.5,
            center.x + ew * 0.5,
            center.y - eh * 0.5,
            center.y + eh * 0.5,
        )
    };

    let (l, r, t, b) = extents(sx, sy);
    let denom_x = if half_turn { orig_fit_size.x } else { orig_fit_size.y }.max(1.0);
    let denom_y = if half_turn { orig_fit_size.y } else { orig_fit_size.x }.max(1.0);

    let find_snap_x = |edge: f32| -> Option<f32> {
        if (edge - base_rect.max.x).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
            return Some(base_rect.max.x);
        }
        if (edge - base_rect.min.x).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
            return Some(base_rect.min.x);
        }
        if operator_safe_area {
            for frac in [0.05_f32, 0.10, 0.90, 0.95] {
                let gx = base_rect.min.x + base_rect.width() * frac;
                if (edge - gx).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
                    return Some(gx);
                }
            }
        }
        None
    };
    let find_snap_y = |edge: f32| -> Option<f32> {
        if (edge - base_rect.min.y).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
            return Some(base_rect.min.y);
        }
        if (edge - base_rect.max.y).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
            return Some(base_rect.max.y);
        }
        if operator_safe_area {
            for frac in [0.05_f32, 0.10, 0.90, 0.95] {
                let gy = base_rect.min.y + base_rect.height() * frac;
                if (edge - gy).abs() <= PLAYER_EDIT_ABSOR_DISTANCE_PX {
                    return Some(gy);
                }
            }
        }
        None
    };

    // Exact priority order matching `EditControl.qml:570-612`: p1.x -> p1.y -> p4.x -> p4.y.
    let mut snapped_axis: Option<(bool, f32)> = None; // (is_x_axis_snapped, new_pct_on_that_axis)
    if let Some(gx) = find_snap_x(l) {
        let pct = ((center.x - gx) * 2.0 / denom_x) * 100.0;
        snapped_axis = Some((true, pct));
    } else if let Some(gy) = find_snap_y(t) {
        let pct = ((center.y - gy) * 2.0 / denom_y) * 100.0;
        snapped_axis = Some((false, pct));
    } else if let Some(gx) = find_snap_x(r) {
        let pct = ((gx - center.x) * 2.0 / denom_x) * 100.0;
        snapped_axis = Some((true, pct));
    } else if let Some(gy) = find_snap_y(b) {
        let pct = ((gy - center.y) * 2.0 / denom_y) * 100.0;
        snapped_axis = Some((false, pct));
    }

    if let Some((is_x_axis, new_pct)) = snapped_axis {
        let clamped = new_pct.clamp(
            if is_x_axis == half_turn { min_x_pct } else { min_y_pct },
            PLAYER_EDIT_SCALE_MAX_PCT,
        );
        if uniform_scale {
            sx = clamped.clamp(min_x_pct, PLAYER_EDIT_SCALE_MAX_PCT);
            sy = sx;
        } else if is_x_axis == half_turn {
            sx = clamped;
        } else {
            sy = clamped;
        }
    }

    // Re-evaluate all 4 edges (`retryHandleAbsor`, `EditControl.qml:556-562, 609`) to display
    // every coincident cyan guide line (`lineL`/`lineR`/`lineT`/`lineB`).
    let (fl, fr, ft, fb) = extents(sx, sy);
    if (fl - base_rect.min.x).abs() <= 0.75 || (fr - base_rect.min.x).abs() <= 0.75 {
        guides.line_l = true;
    }
    if (fr - base_rect.max.x).abs() <= 0.75 || (fl - base_rect.max.x).abs() <= 0.75 {
        guides.line_r = true;
    }
    if (ft - base_rect.min.y).abs() <= 0.75 || (fb - base_rect.min.y).abs() <= 0.75 {
        guides.line_t = true;
    }
    if (fb - base_rect.max.y).abs() <= 0.75 || (ft - base_rect.max.y).abs() <= 0.75 {
        guides.line_b = true;
    }

    (sx, sy, guides)
}

/// CapCut 10.0 `EditControl.qml:1989-2012` rotation magnetic snapping (`absorAngle: 4°` to any
/// exact multiple of `90°`, clamped to `[-9999°, 9999°]`, bypassed while holding `Ctrl`).
#[must_use]
fn apply_player_edit_rotate_snap(raw_deg: f32, ctrl_held: bool) -> f32 {
    let mut deg = raw_deg.clamp(PLAYER_EDIT_ROT_MIN_DEG, PLAYER_EDIT_ROT_MAX_DEG);
    if !ctrl_held {
        let rem = deg % 90.0;
        let abs_rem_round = rem.abs().round();
        if rem.abs() > 1e-4 {
            if abs_rem_round < PLAYER_EDIT_ABSOR_ANGLE_DEG {
                deg -= rem;
            } else if abs_rem_round > 90.0 - PLAYER_EDIT_ABSOR_ANGLE_DEG {
                if rem < 0.0 {
                    deg -= 90.0 + rem;
                } else {
                    deg += 90.0 - rem;
                }
            }
        }
    }
    let clamped = deg.clamp(PLAYER_EDIT_ROT_MIN_DEG, PLAYER_EDIT_ROT_MAX_DEG);
    if clamped.abs() < 1e-4 {
        0.0
    } else {
        clamped
    }
}

/// Exact CapCut 10.0 `EditControl.qml:2899-2911` `getRealPlayerRotation(rotation) + "°"` formatter
/// shown inside the floating `70×24` white rotation angle pill (`rotationInfo`).
#[must_use]
fn format_capcut_player_rotation(deg: f32) -> String {
    let clamped = deg.clamp(PLAYER_EDIT_ROT_MIN_DEG, PLAYER_EDIT_ROT_MAX_DEG);
    if clamped.abs() < 0.005 {
        return "0.00°".to_owned();
    }
    let sign = if clamped < 0.0 { "-" } else { "" };
    let abs_deg = clamped.abs();
    let turns = (abs_deg / 360.0).floor() as i32;
    let rem = abs_deg - (turns as f32) * 360.0;
    if turns > 0 {
        format!("{sign}{turns} | {rem:.2}°")
    } else {
        format!("{sign}{rem:.2}°")
    }
}

/// Collects visible Timeline clips spanning the current playhead, ordered topmost-track first.
fn active_visible_clips_at_playhead(state: &EditorWorkspaceState) -> Vec<u64> {
    let total = state.timeline_duration_secs();
    let mut clips: Vec<(usize, u64)> = state
        .timeline_clips
        .iter()
        .filter(|c| !state.is_track_hidden(c.track_index))
        .filter(|c| {
            (state.timeline_playhead_secs >= c.start_secs
                && state.timeline_playhead_secs < c.end_secs())
                || (total > 0.0
                    && state.timeline_playhead_secs >= total - 0.05
                    && (state.timeline_playhead_secs - c.end_secs()).abs() <= 0.05)
        })
        .map(|c| (c.track_index, c.id))
        .collect();
    clips.sort_by(|a, b| b.cmp(a));
    clips.into_iter().map(|(_, id)| id).collect()
}

/// Resolves a clip's `(src_w, src_h, media_fit, draw_rect, geometry)` on the Player canvas.
fn resolve_clip_edit_layout(
    state: &EditorWorkspaceState,
    clip: &TimelineClip,
    base_rect: Rect,
    canvas_w: f32,
    canvas_h: f32,
) -> (f32, Rect, Rect, PlayerEditControlGeometry) {
    let (src_w, src_h) = state
        .media_by_id(clip.media_id)
        .filter(|a| a.width > 0 && a.height > 0)
        .map_or((canvas_w, canvas_h), |a| (a.width as f32, a.height as f32));
    let media_fit = fit_media_rect_in_canvas(base_rect, src_w, src_h);
    let draw_rect = apply_video_transform_rect(media_fit, src_w, &clip.transform);
    let geom = compute_player_edit_geometry(draw_rect, clip.transform.rotate_deg);
    (src_w, media_fit, draw_rect, geom)
}

/// Runs CapCut 10.0 `EditControl.qml` pointer interaction (drag-move, corner scale, rotate,
/// top-left close/delete, and canvas click-to-select/deselect). Returns the active or hovered
/// scale corner `(corner, clip_rotation_deg)` for drawing the custom `30×20` `cursor_shape.svg`.
#[allow(clippy::too_many_arguments)]
fn update_player_edit_control_interaction(
    ui: &egui::Ui,
    canvas_rect: Rect,
    base_rect: Rect,
    canvas_w: f32,
    canvas_h: f32,
    minimap_rect: Option<Rect>,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
) -> Option<(PlayerEditCorner, f32)> {
    let (pointer_pos, primary_pressed, primary_down, ctrl_held, esc_pressed) = ui.input(|i| {
        (
            i.pointer.latest_pos(),
            i.pointer.primary_pressed(),
            i.pointer.primary_down(),
            i.modifiers.ctrl || i.modifiers.command,
            i.key_pressed(egui::Key::Escape),
        )
    });

    // 1. Continue, cancel, or commit an active Player EditControl drag.
    if let Some(mut drag) = ui_state.player_edit_drag.take() {
        if esc_pressed {
            state.timeline_clips = drag.undo_snapshot;
            ui.ctx().request_repaint();
            return None;
        }
        let clip_exists = state.timeline_clips.iter().any(|c| c.id == drag.clip_id);
        if !clip_exists {
            return None;
        }
        if !primary_down {
            let moved = match drag.mode {
                PlayerEditDragMode::Move { moved, .. }
                | PlayerEditDragMode::Scale { moved, .. }
                | PlayerEditDragMode::Rotate { moved, .. } => moved,
            };
            if moved && state.timeline_clips != drag.undo_snapshot {
                state.timeline_undo_stack.push(drag.undo_snapshot);
                state.timeline_redo_stack.clear();
            }
            ui.ctx().request_repaint();
            return None;
        }

        if let Some(pos) = pointer_pos {
            let clip_snapshot = state
                .timeline_clips
                .iter()
                .find(|c| c.id == drag.clip_id)
                .cloned();
            if let Some(clip_snap) = clip_snapshot {
                let (src_w, media_fit, draw_rect, _) =
                    resolve_clip_edit_layout(state, &clip_snap, base_rect, canvas_w, canvas_h);
                let unit = (media_fit.width() / src_w.max(1.0)).max(1e-5);
                let uniform_scale = clip_snap.transform.uniform_scale;
                let cur_rot = clip_snap.transform.rotate_deg;

                match &mut drag.mode {
                    PlayerEditDragMode::Move {
                        grab_offset,
                        press_pos,
                        moved,
                    } => {
                        if *moved || (pos - *press_pos).length() >= 1.5 {
                            *moved = true;
                            let candidate_center = pos - *grab_offset;
                            let (snapped_center, guides) = apply_player_edit_move_snap(
                                candidate_center,
                                draw_rect.size(),
                                cur_rot,
                                base_rect,
                                ui_state.player_operator_safe_area,
                                ctrl_held,
                            );
                            drag.guides = guides;
                            if let Some(c) =
                                state.timeline_clips.iter_mut().find(|c| c.id == drag.clip_id)
                            {
                                c.transform.pos_x = ((snapped_center.x - media_fit.center().x) / unit)
                                    .clamp(-9999.0, 9999.0);
                                c.transform.pos_y = (-(snapped_center.y - media_fit.center().y) / unit)
                                    .clamp(-9999.0, 9999.0);
                            }
                            ui.ctx().request_repaint();
                        }
                    }
                    PlayerEditDragMode::Scale {
                        start_pos,
                        center_pos,
                        offset_pos,
                        overturn,
                        start_scale_x,
                        start_scale_y,
                        moved,
                        ..
                    } => {
                        if *moved || (pos - *start_pos).length() >= 0.5 {
                            *moved = true;
                            let radio_w = (pos.x - start_pos.x) * overturn.x / offset_pos.x.max(1.0);
                            let radio_h = (pos.y - start_pos.y) * overturn.y / offset_pos.y.max(1.0);
                            let (raw_sx, raw_sy) = if uniform_scale {
                                let radio = (radio_w + radio_h) * 0.5;
                                (*start_scale_x * (1.0 + radio), *start_scale_y * (1.0 + radio))
                            } else {
                                (
                                    *start_scale_x * (1.0 + radio_w),
                                    *start_scale_y * (1.0 + radio_h),
                                )
                            };
                            let (sx, sy, guides) = apply_player_edit_scale_snap(
                                raw_sx,
                                raw_sy,
                                uniform_scale,
                                *center_pos,
                                media_fit.size(),
                                cur_rot,
                                base_rect,
                                ui_state.player_operator_safe_area,
                                ctrl_held,
                            );
                            drag.guides = guides;
                            if let Some(c) =
                                state.timeline_clips.iter_mut().find(|c| c.id == drag.clip_id)
                            {
                                c.transform.scale_x = sx;
                                c.transform.scale_y = if uniform_scale { sx } else { sy };
                            }
                            ui.ctx().request_repaint();
                        }
                    }
                    PlayerEditDragMode::Rotate {
                        center_pos,
                        last_vec,
                        base_deg,
                        unwrapped_delta_deg,
                        moved,
                    } => {
                        let cur_vec = pos - *center_pos;
                        if cur_vec.length_sq() > 4.0 && last_vec.length_sq() > 4.0 {
                            let cross = last_vec.x * cur_vec.y - last_vec.y * cur_vec.x;
                            let dot = last_vec.x * cur_vec.x + last_vec.y * cur_vec.y;
                            let step_deg = cross.atan2(dot).to_degrees();
                            if step_deg.abs() > 1e-4 {
                                *moved = true;
                                *unwrapped_delta_deg += step_deg;
                                *last_vec = cur_vec;
                                let raw_deg = *base_deg + *unwrapped_delta_deg;
                                let snapped_deg = apply_player_edit_rotate_snap(raw_deg, ctrl_held);
                                if let Some(c) =
                                    state.timeline_clips.iter_mut().find(|c| c.id == drag.clip_id)
                                {
                                    c.transform.rotate_deg = snapped_deg;
                                }
                                ui.ctx().request_repaint();
                            }
                        }
                    }
                }
            }
        }

        let active_cursor = match drag.mode {
            PlayerEditDragMode::Scale { corner, .. } => state
                .timeline_clips
                .iter()
                .find(|c| c.id == drag.clip_id)
                .map(|c| (corner, c.transform.rotate_deg)),
            _ => None,
        };
        ui_state.player_edit_drag = Some(drag);
        return active_cursor;
    }

    // 2. Idle state: check hover & press inside `canvas_rect` (respecting popups, minimap, and other drags).
    let blocked = ui_state.player_menu_open
        || ui_state.player_bar_popup.is_some()
        || ui_state.menu_open
        || ui_state.modify_dialog_open
        || ui_state.shortcuts_dialog_open
        || ui_state.linkage_dialog_open
        || ui_state.playhead_scrubbing
        || ui_state.dragging_media_id.is_some()
        || ui_state.dragging_timeline_clip.is_some()
        || ui_state.trimming_clip.is_some()
        || ui_state.dragging_volume_clip_id.is_some()
        || ui_state.timeline_marquee.as_ref().is_some_and(|m| m.active);
    if blocked {
        return None;
    }

    let Some(pos) = pointer_pos else {
        return None;
    };
    if !canvas_rect.contains(pos)
        || minimap_rect.is_some_and(|r| r.contains(pos))
        || ui_state.voiceover_dialog.contains_point(pos)
    {
        return None;
    }

    let active_ids = active_visible_clips_at_playhead(state);
    let selected_clip = active_ids
        .iter()
        .copied()
        .find(|id| state.is_timeline_clip_selected(*id))
        .and_then(|id| state.timeline_clips.iter().find(|c| c.id == id).cloned());

    let dot_hit_r = PLAYER_EDIT_DOT_WIDTH * 0.5 + PLAYER_EDIT_DOT_HIT_MARGIN;
    let close_hit_r = PLAYER_EDIT_CLOSE_DOT_WIDTH * 0.5 + 2.0;
    let rot_hit_r = PLAYER_EDIT_ROT_BTN_WIDTH * 0.5 + PLAYER_EDIT_DOT_HIT_MARGIN;

    let mut hovered_corner: Option<(PlayerEditCorner, f32)> = None;
    if let Some(ref sel) = selected_clip {
        if !state.is_track_locked(sel.track_index) {
            let (_, _, _, geom) =
                resolve_clip_edit_layout(state, sel, base_rect, canvas_w, canvas_h);
            if geom.dots_visible && pos.distance(geom.lt) > close_hit_r {
                for corner in [
                    PlayerEditCorner::Rb,
                    PlayerEditCorner::Rt,
                    PlayerEditCorner::Lb,
                ] {
                    if pos.distance(geom.corner_pos(corner)) <= dot_hit_r {
                        hovered_corner = Some((corner, geom.rotation_deg));
                        break;
                    }
                }
            }
        }
    }

    if !primary_pressed {
        return hovered_corner;
    }

    let pause_playback = |state: &mut EditorWorkspaceState, ui_state: &mut EditorUiState| {
        if state.is_playing {
            state.is_playing = false;
            ui_state.timeline_follow_suppressed = false;
            ui_state.stop_playback();
            ui_state.scrub_cache.set_playback_active(false);
        }
    };

    // Priority 1–4: active selected clip's `dotLT` (delete), scale corners, `rotationBtn`, or body.
    if let Some(ref sel) = selected_clip {
        let (_, _, _, geom) = resolve_clip_edit_layout(state, sel, base_rect, canvas_w, canvas_h);
        let locked = state.is_track_locked(sel.track_index);

        if !locked && pos.distance(geom.lt) <= close_hit_r {
            // CapCut `EditControl.qml:1574`: top-left `×` button deletes selected clip with undo.
            if state.delete_selected_timeline_clip() {
                if state.timeline_clips.is_empty() {
                    pause_playback(state, ui_state);
                }
                ui_state.timeline_still_key = None;
                ui.ctx().request_repaint();
            }
            return None;
        }

        if !locked && geom.dots_visible {
            if let Some((corner, rot_deg)) = hovered_corner {
                pause_playback(state, ui_state);
                let d = pos - geom.center;
                let overturn = Vec2::new(
                    if d.x > 0.0 { 1.0 } else { -1.0 },
                    if d.y > 0.0 { 1.0 } else { -1.0 },
                );
                let mut offset = Vec2::new(d.x.abs(), d.y.abs());
                if offset.x > offset.y {
                    offset.y += offset.x;
                } else {
                    offset.x += offset.y;
                }
                offset.x = offset.x.max(1.0);
                offset.y = offset.y.max(1.0);
                ui_state.player_edit_drag = Some(PlayerEditDragState {
                    clip_id: sel.id,
                    undo_snapshot: state.timeline_clips.clone(),
                    mode: PlayerEditDragMode::Scale {
                        corner,
                        start_pos: pos,
                        center_pos: geom.center,
                        offset_pos: offset,
                        overturn,
                        start_scale_x: sel.transform.scale_x,
                        start_scale_y: if sel.transform.uniform_scale {
                            sel.transform.scale_x
                        } else {
                            sel.transform.scale_y
                        },
                        moved: false,
                    },
                    guides: PlayerEditSnapGuides::default(),
                });
                ui.ctx().request_repaint();
                return Some((corner, rot_deg));
            }
        }

        if !locked && pos.distance(geom.rot_btn_center) <= rot_hit_r {
            pause_playback(state, ui_state);
            let mut init_vec = pos - geom.center;
            if init_vec.length_sq() < 4.0 {
                init_vec = Vec2::new(0.0, 24.0);
            }
            ui_state.player_edit_drag = Some(PlayerEditDragState {
                clip_id: sel.id,
                undo_snapshot: state.timeline_clips.clone(),
                mode: PlayerEditDragMode::Rotate {
                    center_pos: geom.center,
                    last_vec: init_vec,
                    base_deg: sel.transform.rotate_deg,
                    unwrapped_delta_deg: 0.0,
                    moved: false,
                },
                guides: PlayerEditSnapGuides::default(),
            });
            ui.ctx().request_repaint();
            return None;
        }

        if point_in_rotated_box(pos, geom.center, geom.size, geom.rotation_deg) {
            if !locked {
                pause_playback(state, ui_state);
                ui_state.player_edit_drag = Some(PlayerEditDragState {
                    clip_id: sel.id,
                    undo_snapshot: state.timeline_clips.clone(),
                    mode: PlayerEditDragMode::Move {
                        grab_offset: pos - geom.center,
                        press_pos: pos,
                        moved: false,
                    },
                    guides: PlayerEditSnapGuides::default(),
                });
                ui.ctx().request_repaint();
            }
            return None;
        }
    }

    // Priority 5: click an unselected visible clip at the playhead to select & immediately drag it,
    // or click empty canvas space outside all clips to deselect (`EditControl.qml:657-660`).
    let mut hit_clip: Option<(u64, Pos2, bool)> = None;
    for cid in active_ids {
        if let Some(clip) = state.timeline_clips.iter().find(|c| c.id == cid) {
            let (_, _, _, geom) =
                resolve_clip_edit_layout(state, clip, base_rect, canvas_w, canvas_h);
            if point_in_rotated_box(pos, geom.center, geom.size, geom.rotation_deg) {
                hit_clip = Some((cid, geom.center, state.is_track_locked(clip.track_index)));
                break;
            }
        }
    }

    if let Some((cid, center, locked)) = hit_clip {
        state.select_single_timeline_clip(cid);
        if !locked {
            pause_playback(state, ui_state);
            ui_state.player_edit_drag = Some(PlayerEditDragState {
                clip_id: cid,
                undo_snapshot: state.timeline_clips.clone(),
                mode: PlayerEditDragMode::Move {
                    grab_offset: pos - center,
                    press_pos: pos,
                    moved: false,
                },
                guides: PlayerEditSnapGuides::default(),
            });
        }
        ui.ctx().request_repaint();
    } else if state.selected_timeline_clip().is_some() {
        state.clear_timeline_selection();
        ui.ctx().request_repaint();
    }
    None
}

/// Paints CapCut 10.0 `EditControl.qml` + `EditPanel.qml`: cyan alignment snap guides, rotated
/// `1px #FFFFFF` selection box, top-left `16×16` delete circle (`close2.svg`), `9×9` scale corner
/// dots (hiding non-dragged corners while scaling), `16×16` bottom rotate handle (`rotation.svg`),
/// `70×24` white rotation angle pill, and custom rotated `30×20` `cursor_shape.svg` pointer.
#[allow(clippy::too_many_arguments)]
fn paint_player_edit_control_overlay(
    ui: &egui::Ui,
    canvas_rect: Rect,
    base_rect: Rect,
    canvas_w: f32,
    canvas_h: f32,
    state: &EditorWorkspaceState,
    ui_state: &EditorUiState,
    hovered_corner: Option<(PlayerEditCorner, f32)>,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let edit_painter = ui.painter().with_clip_rect(canvas_rect);

    // 1. Cyan `1px #00C1CD` magnetic snap guide lines (`EditPanel.qml:647-711`).
    if let Some(ref drag) = ui_state.player_edit_drag {
        let g = drag.guides;
        if g.line_l {
            edit_painter.rect_filled(
                Rect::from_min_size(base_rect.left_top(), Vec2::new(1.0, base_rect.height())),
                CornerRadius::ZERO,
                PLAYER_EDIT_SNAP_LINE_COLOR,
            );
        }
        if g.line_r {
            edit_painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(base_rect.max.x - 1.0, base_rect.min.y),
                    Vec2::new(1.0, base_rect.height()),
                ),
                CornerRadius::ZERO,
                PLAYER_EDIT_SNAP_LINE_COLOR,
            );
        }
        if g.line_t {
            edit_painter.rect_filled(
                Rect::from_min_size(base_rect.left_top(), Vec2::new(base_rect.width(), 1.0)),
                CornerRadius::ZERO,
                PLAYER_EDIT_SNAP_LINE_COLOR,
            );
        }
        if g.line_b {
            edit_painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(base_rect.min.x, base_rect.max.y - 1.0),
                    Vec2::new(base_rect.width(), 1.0),
                ),
                CornerRadius::ZERO,
                PLAYER_EDIT_SNAP_LINE_COLOR,
            );
        }
        if g.line_h {
            edit_painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(
                        base_rect.min.x,
                        (base_rect.min.y + (base_rect.height() - 1.0) * 0.5).round(),
                    ),
                    Vec2::new(base_rect.width(), 1.0),
                ),
                CornerRadius::ZERO,
                PLAYER_EDIT_SNAP_LINE_COLOR,
            );
        }
        if g.line_v {
            edit_painter.rect_filled(
                Rect::from_min_size(
                    Pos2::new(
                        (base_rect.min.x + (base_rect.width() - 1.0) * 0.5).round(),
                        base_rect.min.y,
                    ),
                    Vec2::new(1.0, base_rect.height()),
                ),
                CornerRadius::ZERO,
                PLAYER_EDIT_SNAP_LINE_COLOR,
            );
        }
    }

    // 2. Active selected visible clip bounding frame & handles (`EditControl.qml:1003-1908`).
    let active_ids = active_visible_clips_at_playhead(state);
    let selected_clip = active_ids
        .iter()
        .copied()
        .find(|id| state.is_timeline_clip_selected(*id))
        .and_then(|id| state.timeline_clips.iter().find(|c| c.id == id));

    let Some(sel) = selected_clip else {
        return;
    };
    let (_, _, draw_rect, geom) =
        resolve_clip_edit_layout(state, sel, base_rect, canvas_w, canvas_h);
    let rot_rad = geom.rotation_deg.to_radians();

    if geom.rotation_deg.abs() < 1e-4 {
        edit_painter.rect_stroke(
            draw_rect,
            CornerRadius::ZERO,
            Stroke::new(1.0, Color32::WHITE),
            StrokeKind::Inside,
        );
    } else {
        edit_painter.add(Shape::closed_line(
            vec![geom.lt, geom.rt, geom.rb, geom.lb],
            Stroke::new(1.0, Color32::WHITE),
        ));
    }

    let dragging_scale_corner = ui_state.player_edit_drag.as_ref().and_then(|d| {
        if d.clip_id == sel.id {
            match d.mode {
                PlayerEditDragMode::Scale { corner, .. } => Some(corner),
                _ => None,
            }
        } else {
            None
        }
    });
    let dragging_rotate = ui_state.player_edit_drag.as_ref().is_some_and(|d| {
        d.clip_id == sel.id && matches!(d.mode, PlayerEditDragMode::Rotate { .. })
    });

    // Top-left `dotLT`: `16×16` `#E0E0E0` circle + `10×10` `close2.svg` (always visible, `EditControl.qml:1546-1579`).
    edit_painter.circle_filled(
        geom.lt,
        PLAYER_EDIT_CLOSE_DOT_WIDTH * 0.5,
        PLAYER_EDIT_DOT_COLOR,
    );
    paint_rotated_image(
        &edit_painter,
        editor_icons.player_edit_close.id(),
        geom.lt,
        Vec2::splat(PLAYER_EDIT_CLOSE_ICON_SIZE),
        rot_rad,
        Color32::WHITE,
    );

    // 3 corner scale dots (`dotRT`, `dotLB`, `dotRB`, `9×9` `#E0E0E0`): while dragging ONE corner,
    // hide the other 2 corners (`EditControl.qml:1581-1624` + `changeDotState`).
    if geom.dots_visible {
        for corner in [
            PlayerEditCorner::Rt,
            PlayerEditCorner::Lb,
            PlayerEditCorner::Rb,
        ] {
            let visible = match dragging_scale_corner {
                Some(active) => active == corner,
                None => true,
            };
            if visible {
                edit_painter.circle_filled(
                    geom.corner_pos(corner),
                    PLAYER_EDIT_DOT_WIDTH * 0.5,
                    PLAYER_EDIT_DOT_COLOR,
                );
            }
        }
    }

    // Bottom-center `rotationBtn` (`16×16` `#FFFFFF` circle + `rotation.svg`, `EditControl.qml:1876-1902`):
    // hidden while dragging a scale corner dot (`!root.duringDotPressed`).
    if dragging_scale_corner.is_none() {
        edit_painter.circle_filled(
            geom.rot_btn_center,
            PLAYER_EDIT_ROT_BTN_WIDTH * 0.5,
            Color32::WHITE,
        );
        paint_rotated_image(
            &edit_painter,
            editor_icons.player_edit_rotate.id(),
            geom.rot_btn_center,
            Vec2::splat(PLAYER_EDIT_ROT_BTN_WIDTH),
            rot_rad,
            Color32::WHITE,
        );
    }

    // 3. Floating white rotation angle pill (`rotationInfo`, `EditControl.qml:2163-2184`):
    // `70×24`, `radius: 12`, `#FFFFFF` fill, `#000000` `12px` Regular text at `topMargin: 12`.
    if dragging_rotate {
        let label = format_capcut_player_rotation(geom.rotation_deg);
        let text_w = cleartype_text.measure_width(
            ui,
            &label,
            12.0,
            CtWeight::Regular,
            Color32::BLACK,
            Color32::WHITE,
        );
        let pill_w = (text_w + 18.0).max(PLAYER_EDIT_ROT_PILL_MIN_W).round();
        let pill_rect = Rect::from_min_size(
            Pos2::new(
                (canvas_rect.center().x - pill_w * 0.5).round(),
                (canvas_rect.min.y + PLAYER_EDIT_ROT_PILL_TOP_MARGIN).round(),
            ),
            Vec2::new(pill_w, PLAYER_EDIT_ROT_PILL_H),
        );
        edit_painter.rect_filled(pill_rect, CornerRadius::same(12), Color32::WHITE);
        cleartype_text.paint_center_w(
            ui,
            pill_rect.center(),
            &label,
            12.0,
            CtWeight::Regular,
            Color32::BLACK,
            Color32::WHITE,
        );
    }

    // 4. Custom rotated `30×20` diagonal double-arrow cursor (`cursor_shape.svg`, `EditControl.qml:1522-1543`):
    // replaces the OS cursor (`CursorIcon::None`) on scale-dot hover and throughout scale dragging.
    if let Some((corner, clip_rot_deg)) = hovered_corner {
        if let Some(pointer) = ui.input(|i| i.pointer.latest_pos()) {
            ui.ctx().set_cursor_icon(CursorIcon::None);
            let cursor_deg = clip_rot_deg + if corner.is_diag_nwse() { 45.0 } else { -45.0 };
            let cursor_painter = ui.ctx().layer_painter(egui::LayerId::new(
                egui::Order::Tooltip,
                egui::Id::NULL.with("ed_player_edit_cursor"),
            ));
            paint_rotated_image(
                &cursor_painter,
                editor_icons.player_edit_cursor_scale.id(),
                pointer,
                Vec2::new(PLAYER_EDIT_CURSOR_W, PLAYER_EDIT_CURSOR_H),
                cursor_deg.to_radians(),
                Color32::WHITE,
            );
        }
    }
}

/// Computes CapCut `ControlItem.qml:343-351` `180×37` Zoom popup position: displays **below** the
/// `[🔍]` button by default (`let y = scale.height; scale.mapToGlobal(x, y)`) and flips **above**
/// (`pos.y - nHeight - scale.height`) when near the bottom edge of the window.
fn compute_player_zoom_popup_pos(anchor: Rect, window_rect: Rect) -> Pos2 {
    const POP_W: f32 = 180.0;
    const POP_H: f32 = 37.0;
    let pop_x = (anchor.center().x - POP_W * 0.5)
        .clamp(
            window_rect.min.x + 8.0,
            (window_rect.max.x - POP_W - 8.0).max(window_rect.min.x + 8.0),
        )
        .round();
    let below_y = anchor.max.y;
    let pop_y = if below_y + POP_H + 6.0 <= window_rect.max.y {
        below_y
    } else {
        (anchor.min.y - POP_H)
            .clamp(
                window_rect.min.y + 8.0,
                (window_rect.max.y - POP_H - 8.0).max(window_rect.min.y + 8.0),
            )
    }
    .round();
    Pos2::new(pop_x, pop_y)
}

/// CapCut 10.0 `ControlItem.qml:365-511` + `VEDegreeSlider.qml`: exact `180×37` zoom slider popup
/// (`radius: 8`, `down.svg` `-10%`, linear `50%..=400%` track with `1×8` `100%` snap tick,
/// `8×12` `#FFFFFF` `button.svg` thumb & right-click reset, `up.svg` `+10%`).
fn show_player_zoom_popup(
    ui: &egui::Ui,
    anchor: Rect,
    window_rect: Rect,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let pop_w = 180.0_f32;
    let pop_h = 37.0_f32;
    let pop_pos = compute_player_zoom_popup_pos(anchor, window_rect);
    let pop_size = Vec2::new(pop_w, pop_h);
    let pop_rect = Rect::from_min_size(pop_pos, pop_size);
    let mut sub_tip: Option<(Pos2, String)> = None;

    egui::Area::new(egui::Id::NULL.with("ed_player_zoom_popup"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pop_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(pop_size, Sense::hover());
            paint_lv_menu_surface(ui.painter(), rect, 8);

            // Left `-` zoom-out button (`ControlItem.qml:400-432`: `24×24`, `leftMargin: 10`, `topMargin: 6`).
            let down_rect = Rect::from_min_size(
                Pos2::new(rect.min.x + 10.0, (rect.center().y - 12.0).round()),
                Vec2::splat(24.0),
            );
            let down_resp = ui.interact(down_rect, egui::Id::NULL.with("ed_pzoom_down"), Sense::click());
            if down_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                ui.painter().rect_filled(
                    down_rect,
                    CornerRadius::same(4),
                    Color32::from_rgb(0x42, 0x42, 0x46),
                );
                sub_tip = Some((
                    Pos2::new(down_rect.center().x, rect.min.y - 35.0),
                    "Zoom out player Alt+Shift+-".to_owned(),
                ));
            }
            ui.painter()
                .image(editor_icons.player_scale_down.id(), down_rect, uv, Color32::WHITE);
            if down_resp.clicked() {
                ui_state.player_zoom.step(-PlayerZoomPct::BUTTON_STEP);
                if ui_state.player_zoom.factor() <= 1.0 {
                    ui_state.player_pan_norm = Vec2::ZERO;
                }
            }

            // Right `+` zoom-in button (`ControlItem.qml:476-508`: `24×24`, `rightMargin: 10`).
            let up_rect = Rect::from_min_size(
                Pos2::new(rect.max.x - 10.0 - 24.0, (rect.center().y - 12.0).round()),
                Vec2::splat(24.0),
            );
            let up_resp = ui.interact(up_rect, egui::Id::NULL.with("ed_pzoom_up"), Sense::click());
            if up_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                ui.painter().rect_filled(
                    up_rect,
                    CornerRadius::same(4),
                    Color32::from_rgb(0x42, 0x42, 0x46),
                );
                sub_tip = Some((
                    Pos2::new(up_rect.center().x, rect.min.y - 35.0),
                    "Zoom in player Alt+Shift++".to_owned(),
                ));
            }
            ui.painter()
                .image(editor_icons.player_scale_up.id(), up_rect, uv, Color32::WHITE);
            if up_resp.clicked() {
                ui_state.player_zoom.step(PlayerZoomPct::BUTTON_STEP);
            }

            // Center `VEDegreeSlider` (`leftMargin: 38`, `rightMargin: 38`, `50..=400`, tick @ `100%`).
            let track_left = rect.min.x + 38.0;
            let track_right = rect.max.x - 38.0;
            let track_w = (track_right - track_left).max(16.0);
            let track_cy = rect.center().y.round();
            let slider_hit = Rect::from_min_max(
                Pos2::new(track_left - 4.0, rect.min.y + 4.0),
                Pos2::new(track_right + 4.0, rect.max.y - 4.0),
            );
            let slider_resp = ui.interact(
                slider_hit,
                egui::Id::NULL.with("ed_pzoom_slider"),
                Sense::click_and_drag(),
            );
            let base_t = (PlayerZoomPct::BASE - PlayerZoomPct::MIN)
                / (PlayerZoomPct::MAX - PlayerZoomPct::MIN);
            let base_x = track_left + track_w * base_t;

            if slider_resp.secondary_clicked() {
                ui_state.player_zoom.reset();
                ui_state.player_pan_norm = Vec2::ZERO;
            } else if slider_resp.clicked() || slider_resp.dragged() {
                if let Some(pos) = slider_resp.interact_pointer_pos() {
                    let shift = ui.input(|i| i.modifiers.shift);
                    let mut mx = pos.x.clamp(track_left, track_right);
                    if !shift && (mx - base_x).abs() <= 5.0 {
                        mx = base_x;
                    }
                    let t = ((mx - track_left) / track_w).clamp(0.0, 1.0);
                    let val = (PlayerZoomPct::MIN
                        + t * (PlayerZoomPct::MAX - PlayerZoomPct::MIN))
                        .round();
                    ui_state.player_zoom.set(val);
                    if ui_state.player_zoom.factor() <= 1.0 {
                        ui_state.player_pan_norm = Vec2::ZERO;
                    }
                }
            }
            if slider_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                let scroll_y = ui.input(|i| i.smooth_scroll_delta.y);
                if scroll_y.abs() > 0.5 {
                    let step = (scroll_y / 12.0).round();
                    if step.abs() >= 1.0 {
                        ui_state.player_zoom.set(ui_state.player_zoom.get() + step * 5.0);
                        if ui_state.player_zoom.factor() <= 1.0 {
                            ui_state.player_pan_norm = Vec2::ZERO;
                        }
                    }
                }
            }

            let cur_pct = ui_state.player_zoom.get();
            let cur_t = (cur_pct - PlayerZoomPct::MIN) / (PlayerZoomPct::MAX - PlayerZoomPct::MIN);
            let thumb_x = (track_left + track_w * cur_t).round();

            // `VEDegreeSlider.qml:51-55`: `sliderHeight: 2`, bg `Transparency_White_012`, fg `White0`.
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(track_left, track_cy - 1.0),
                    Pos2::new(track_right, track_cy + 1.0),
                ),
                CornerRadius::same(1),
                Color32::from_rgba_unmultiplied(255, 255, 255, 31),
            );
            ui.painter().rect_filled(
                Rect::from_min_max(
                    Pos2::new(track_left, track_cy - 1.0),
                    Pos2::new(thumb_x.max(track_left), track_cy + 1.0),
                ),
                CornerRadius::same(1),
                Color32::WHITE,
            );
            // `100%` tick mark (`markWidth: 1, markHeight: 8`, `#FFFFFF`).
            ui.painter().rect_filled(
                Rect::from_center_size(Pos2::new(base_x.round(), track_cy), Vec2::new(1.0, 8.0)),
                CornerRadius::ZERO,
                Color32::WHITE,
            );
            // Slider thumb (`GeneralBizUI/resources/controls/slider/button.svg`, `8×12`, `#FFFFFF`).
            let thumb_rect = Rect::from_center_size(Pos2::new(thumb_x, track_cy), Vec2::new(8.0, 12.0));
            ui.painter()
                .image(editor_icons.player_scale_slider.id(), thumb_rect, uv, Color32::WHITE);

            if slider_resp.dragged() || slider_resp.hovered() {
                sub_tip = Some((
                    Pos2::new(thumb_x, rect.min.y - 35.0),
                    format!("{:.0}%", cur_pct),
                ));
            }
        });

    if let Some((tip_pos, tip_text)) = sub_tip {
        paint_instant_lv_tooltip(ui, tip_pos, window_rect, &tip_text, cleartype_text);
    }

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| pop_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !pop_rect.contains(p) && !anchor.contains(p))
    });
    if clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.player_bar_popup = None;
    }
}

/// Exact CapCut 10.0 `RatioSelectMenu.qml` + `PopupItem.qml` + `LVMenu.qml` (`180×320`, `radius: 8`,
/// `left/rightPadding: 6`, `top/bottom: 5` incl. `1px` border, `11 × 28px` rows + `2 × 1px`
/// `#18FAFAFA` dividers at `y=61` & `y=202`, `12×12` `combobox/hook.svg` at `+12`, `11px` Regular
/// text at `+34`, right preview box centered at `max.x - 26` with `#20FAFAFA` fill + `1px #CCCCCC`).
#[derive(Debug, Clone, Copy, PartialEq)]
struct PlayerRatioPopupLayout {
    popup_rect: Rect,
    divider_ys: [f32; 2],
    row_rects: [Rect; 11],
    check_x: f32,
    text_x: f32,
    preview_cx: f32,
}

const PLAYER_RATIO_MENU_ITEMS: &[(&str, Option<(f32, f32)>)] = &[
    ("Original", None),
    ("Custom", None),
    ("16:9", Some((16.0, 9.0))),
    ("4:3", Some((16.0, 12.0))),
    ("2.35:1", Some((16.0, 7.0))),
    ("2:1", Some((16.0, 8.0))),
    ("1.85:1", Some((16.0, 9.0))),
    ("9:16", Some((9.0, 16.0))),
    ("3:4", Some((12.0, 16.0))),
    ("5.8-inch", Some((8.0, 16.0))),
    ("1:1", Some((16.0, 16.0))),
];

fn compute_player_ratio_popup_layout(anchor: Rect, window_rect: Rect) -> PlayerRatioPopupLayout {
    const POP_W: f32 = 180.0;
    const PAD_X: f32 = 6.0;
    const PAD_Y: f32 = 5.0; // `LVMenu.qml:104,117` (`contentPadding 6 - menuSpacing 4 / 2 = 4`) + `1px` border
    const ROW_H: f32 = 28.0; // `RatioSelectMenu.qml:12` (`canvasRateItemHeight: 28`)
    const DIV_H: f32 = 1.0; // `RatioSelectMenu.qml:201,292` (`splitLine1/2 height: 1`)
    let pop_h = PAD_Y * 2.0 + ROW_H * 11.0 + DIV_H * 2.0; // `320.0`
    let pop_x = (anchor.center().x - POP_W * 0.5)
        .clamp(
            window_rect.min.x + 8.0,
            (window_rect.max.x - POP_W - 8.0).max(window_rect.min.x + 8.0),
        )
        .round();
    let pop_y = (anchor.min.y - pop_h - 6.0)
        .clamp(
            window_rect.min.y + 8.0,
            (window_rect.max.y - pop_h - 8.0).max(window_rect.min.y + 8.0),
        )
        .round();
    let popup_rect = Rect::from_min_size(Pos2::new(pop_x, pop_y), Vec2::new(POP_W, pop_h));
    let content_x = popup_rect.min.x + PAD_X;
    let content_w = POP_W - PAD_X * 2.0;
    let mut cy = popup_rect.min.y + PAD_Y;
    let mut row_rects = [Rect::NOTHING; 11];
    let mut divider_ys = [0.0; 2];
    for (idx, slot) in row_rects.iter_mut().enumerate() {
        if idx == 2 {
            divider_ys[0] = cy;
            cy += DIV_H;
        } else if idx == 7 {
            divider_ys[1] = cy;
            cy += DIV_H;
        }
        *slot = Rect::from_min_size(Pos2::new(content_x, cy), Vec2::new(content_w, ROW_H));
        cy += ROW_H;
    }
    PlayerRatioPopupLayout {
        popup_rect,
        divider_ys,
        row_rects,
        // `PopupItem.qml:51,55,68,82`: `leftMargin: 6`, `hook: 12×12`, `text leftMargin: 10`, `preview cx: right - 20`.
        check_x: content_x + 6.0,
        text_x: content_x + 28.0,
        preview_cx: content_x + content_w - 20.0,
    }
}

/// CapCut 10.0 `RatioSelectMenu.qml` + `PopupItem.qml` (`180×320`, `itemHeight: 28`,
/// 3 groups with proportional preview rectangles and `combobox/hook.svg` cyan checkmarks).
fn show_player_ratio_popup(
    ui: &egui::Ui,
    anchor: Rect,
    window_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let layout = compute_player_ratio_popup_layout(anchor, window_rect);
    let pop_rect = layout.popup_rect;
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_player_ratio_popup"))
        .order(egui::Order::Tooltip)
        .fixed_pos(pop_rect.min)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(pop_rect.size(), Sense::hover());
            let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
            let hover_fill = Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x18); // `PopupItem.qml:120`
            let hover_blend_bg = Color32::from_rgb(0x43, 0x43, 0x43); // `#18FAFAFA` over `#303030`
            let divider_color = Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x18); // `RatioSelectMenu.qml:200,291`
            let preview_fill = Color32::from_rgba_unmultiplied(0xFA, 0xFA, 0xFA, 0x20); // `PopupItem.qml:86`
            let preview_border = Color32::from_rgb(0xCC, 0xCC, 0xCC); // `PopupItem.qml:89` (`LVColor.Text_Secondary`)
            paint_lv_menu_surface(ui.painter(), rect, 8);

            // `RatioSelectMenu.qml:198-207, 289-298`: 2 crisp `1px` `#18FAFAFA` dividers spanning `content` width.
            for div_y in layout.divider_ys {
                ui.painter().rect_filled(
                    Rect::from_min_size(
                        Pos2::new(rect.min.x + 6.0, div_y),
                        Vec2::new(rect.width() - 12.0, 1.0),
                    ),
                    CornerRadius::ZERO,
                    divider_color,
                );
            }

            for (idx, &(opt, icon_dims)) in PLAYER_RATIO_MENU_ITEMS.iter().enumerate() {
                let row = layout.row_rects[idx];
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_pratio_opt", idx)), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    ui.painter().rect_filled(row, CornerRadius::same(4), hover_fill);
                    hover_blend_bg
                } else {
                    menu_bg
                };
                let is_selected = state.details.aspect_ratio == opt
                    || (opt == "Original" && state.details.aspect_ratio == "Adapted")
                    || (opt == "Custom" && state.details.aspect_ratio == "Customized");
                if is_selected {
                    // `PopupItem.qml:47-60`: `12×12` `combobox/hook.svg` at `leftMargin: 6`, vertically centered.
                    let chk_rect = Rect::from_min_size(
                        Pos2::new(layout.check_x, (row.center().y - 6.0).round()),
                        Vec2::splat(12.0),
                    );
                    ui.painter().image(
                        editor_icons.combobox_hook_cyan.id(),
                        chk_rect,
                        uv,
                        Color32::WHITE,
                    );
                }
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(layout.text_x, row.center().y.round()),
                    opt,
                    11.0,
                    CtWeight::Regular,
                    Color32::from_rgb(0xFA, 0xFA, 0xFA),
                    rbg,
                );
                if let Some((iw, ih)) = icon_dims {
                    let ir = Rect::from_center_size(
                        Pos2::new(layout.preview_cx, row.center().y.round()),
                        Vec2::new(iw, ih),
                    );
                    ui.painter().rect(
                        ir,
                        CornerRadius::ZERO,
                        preview_fill,
                        Stroke::new(1.0, preview_border),
                        StrokeKind::Inside,
                    );
                }
                if resp.clicked() {
                    if opt == "Custom" {
                        ui_state.modify_dialog_open = true;
                        ui_state.modify_draft = None;
                    } else {
                        state.details.aspect_ratio = opt.to_owned();
                        ui_state.timeline_still_key = None;
                        if let Some((cw, ch)) = state.timeline_canvas_dimensions() {
                            if ch <= cw {
                                ui_state.player_safe_area = PlayerSocialSafeArea::None;
                            }
                        }
                    }
                    close = true;
                }
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| pop_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !pop_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.player_bar_popup = None;
    }
}

/// CapCut 10.0 `FullScreenToolBar.qml` + `VECreator.dll` (`0x1823ce924`/`0x1823ce92e`) constants:
/// `577×44`, `bottomMargin: 66`, `radius: 6`, `#E6070709` (`Black0A`), auto-hide `1000ms`.
const FULLSCREEN_TOOLBAR_WIDTH: f32 = 577.0;
const FULLSCREEN_TOOLBAR_HEIGHT: f32 = 44.0;
const FULLSCREEN_TOOLBAR_BOTTOM_MARGIN: f32 = 66.0;
const FULLSCREEN_TOOLBAR_RADIUS: u8 = 6;
const FULLSCREEN_TOOLBAR_HIDE_TIMEOUT_SECS: f64 = 1.0;
const FULLSCREEN_TOOLBAR_BG_RGBA: [u8; 4] = [0x07, 0x07, 0x09, 0xE6];
const FULLSCREEN_TOOLBAR_TRACK_BG: Color32 = Color32::from_rgb(0x25, 0x25, 0x28);
const FULLSCREEN_TOOLBAR_SEP_FG: Color32 = Color32::from_rgb(0x6C, 0x6C, 0x6C);

#[derive(Debug, Clone, Copy, PartialEq)]
struct FullScreenToolBarLayout {
    bar_rect: Rect,
    play_rect: Rect,
    cur_tc_x: f32,
    slash_x: f32,
    total_tc_x: f32,
    track_rect: Rect,
    sep2_x: f32,
    quit_rect: Rect,
}

fn compute_fullscreen_toolbar_layout(
    screen_rect: Rect,
    cur_tc_w: f32,
    slash_w: f32,
    total_tc_w: f32,
) -> FullScreenToolBarLayout {
    let bar_w = FULLSCREEN_TOOLBAR_WIDTH
        .min((screen_rect.width() - 40.0).max(260.0))
        .round();
    let bar_h = FULLSCREEN_TOOLBAR_HEIGHT;
    let bar_x = (screen_rect.center().x - bar_w * 0.5).round();
    let bar_y = (screen_rect.max.y - FULLSCREEN_TOOLBAR_BOTTOM_MARGIN - bar_h)
        .clamp(screen_rect.min.y + 8.0, (screen_rect.max.y - bar_h - 8.0).max(screen_rect.min.y + 8.0))
        .round();
    let bar_rect = Rect::from_min_size(Pos2::new(bar_x, bar_y), Vec2::new(bar_w, bar_h));
    let cy = bar_rect.center().y.round();

    // `FullScreenToolBar.qml:462-544, 711-720, 804-827`
    let play_rect = Rect::from_min_size(
        Pos2::new(bar_rect.min.x + 8.0, (cy - 14.0).round()),
        Vec2::splat(28.0),
    );
    let cur_tc_x = play_rect.max.x + 4.0;
    let slash_x = cur_tc_x + cur_tc_w + 4.0;
    let total_tc_x = slash_x + slash_w + 8.0;
    let total_tc_right = total_tc_x + total_tc_w + 15.0;

    let quit_rect = Rect::from_min_size(
        Pos2::new(bar_rect.max.x - 8.0 - 28.0, (cy - 14.0).round()),
        Vec2::splat(28.0),
    );
    let sep2_x = quit_rect.min.x - 8.0 - 1.0;

    let track_left = (total_tc_right + 8.0).round();
    let track_right = (sep2_x - 8.0).max(track_left + 16.0).round();
    let track_rect = Rect::from_min_max(
        Pos2::new(track_left, cy - 1.0),
        Pos2::new(track_right, cy + 1.0),
    );
    FullScreenToolBarLayout {
        bar_rect,
        play_rect,
        cur_tc_x,
        slash_x,
        total_tc_x,
        track_rect,
        sep2_x,
        quit_rect,
    }
}

fn enter_player_fullscreen(ui: &egui::Ui, ui_state: &mut EditorUiState) {
    ui_state.player_fullscreen_prev_window_fs = ui_state.fullscreen_active;
    ui_state.player_fullscreen_active = true;
    ui_state.player_fullscreen_seeking = false;
    ui_state.player_fullscreen_last_activity = ui.input(|i| i.time);
    ui_state.player_bar_popup = None;
    ui_state.player_menu_open = false;
    ui_state.player_edit_drag = None;
    ui_state.timeline_still_key = None;
    ui_state.player_still_req_key = None;
    ui.send_viewport_cmd(ViewportCommand::Fullscreen(true));
}

fn exit_player_fullscreen(ui: &egui::Ui, ui_state: &mut EditorUiState) {
    ui_state.player_fullscreen_active = false;
    ui_state.player_fullscreen_seeking = false;
    ui_state.timeline_still_key = None;
    ui_state.player_still_req_key = None;
    ui.send_viewport_cmd(ViewportCommand::Fullscreen(
        ui_state.player_fullscreen_prev_window_fs,
    ));
}

/// CapCut 10.0 Fullscreen Video Preview (`Player.qml:938` `videoEntity.showFullScreen(true)` +
/// `FullScreenToolBar.qml` floating bottom bar over a pure `#000000` full-screen stage).
fn show_player_fullscreen_overlay(
    ui: &mut egui::Ui,
    full: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);
    ui.painter().rect_filled(full, CornerRadius::ZERO, Color32::BLACK);

    let selected_asset = state.selected_media().cloned();
    let has_timeline = !state.timeline_clips.is_empty();
    let display_timeline_secs = ui_state
        .preview_axis_hover_secs
        .unwrap_or(state.timeline_playhead_secs);
    let active_timeline = selected_asset.is_none().then(|| {
        state
            .active_visible_video_clip_at(display_timeline_secs)
            .map(|(c, a)| (c.clone(), a.clone()))
    }).flatten();

    // CapCut `FullScreenToolBar.qml:180-278` shortcuts (`Esc`, `Ctrl+Shift+F`, `Ctrl+F`,
    // `Space`, `Left`/`Right`, `J`/`K`/`L`).
    let sc = ui_state.shortcuts_state.clone();
    let pressed = |id: &str| ui.input(|i| sc.matches_pressed(i, id));
    if pressed("ba_exit_full_screen") || pressed("pl_fullscreen") || pressed("ba_full_screen") {
        exit_player_fullscreen(ui, ui_state);
        return;
    }
    if pressed("pl_play_pause") {
        ui_state.shuttle_speed = 0.0;
        ui_state.player_fullscreen_last_activity = now;
        if selected_asset.is_some() {
            toggle_media_preview_playback(state, ui_state, ui.ctx());
        } else if has_timeline {
            toggle_timeline_playback(state, ui_state, ui.ctx());
        }
    } else if pressed("tl_shuttle_stop") {
        ui_state.shuttle_speed = 0.0;
        ui_state.player_fullscreen_last_activity = now;
        if state.is_playing {
            state.is_playing = false;
            ui_state.stop_playback();
        }
    } else if pressed("tl_shuttle_right") {
        ui_state.player_fullscreen_last_activity = now;
        ui_state.shuttle_speed = match ui_state.shuttle_speed as i32 {
            ..=0 => 1.0,
            1 => 2.0,
            _ => 4.0,
        };
        if !state.is_playing {
            if selected_asset.is_some() {
                toggle_media_preview_playback(state, ui_state, ui.ctx());
            } else if has_timeline {
                toggle_timeline_playback(state, ui_state, ui.ctx());
            }
        }
    } else if pressed("tl_shuttle_left") {
        ui_state.player_fullscreen_last_activity = now;
        ui_state.shuttle_speed = match ui_state.shuttle_speed as i32 {
            0.. => -1.0,
            -1 => -2.0,
            _ => -4.0,
        };
    } else if pressed("tl_prev_frame") || pressed("tl_next_frame") {
        let dir = if pressed("tl_next_frame") { 1.0 } else { -1.0 };
        ui_state.player_fullscreen_last_activity = now;
        ui_state.shuttle_speed = 0.0;
        if state.is_playing {
            state.is_playing = false;
            ui_state.stop_playback();
        }
        if let Some(ref asset) = selected_asset {
            let fps = f64::from(asset.fps.max(1.0));
            state.preview_time_secs =
                (state.preview_time_secs + dir / fps).clamp(0.0, asset.duration_secs.max(0.0));
            ui_state.player_still_req_key = None;
        } else if has_timeline {
            let fps = f64::from(active_timeline_fps(state)).max(1.0);
            let total = state.timeline_duration_secs();
            state.timeline_playhead_secs =
                (state.timeline_playhead_secs + dir / fps).clamp(0.0, total);
            ui_state.timeline_seek_dirty = true;
        }
        ui.ctx().request_repaint();
    }

    // 1. Full-screen video stage (`1:1` physical pixel fit over `#000000`).
    let ppp = ui.ctx().pixels_per_point().clamp(0.5, 4.0);
    if full.is_positive() {
        ui_state.player_canvas_phys_size = (
            ((full.width() * ppp).floor() as u32).max(2),
            ((full.height() * ppp).floor() as u32).max(2),
        );
    }
    if let Some(ref asset) = selected_asset {
        ui_state.player_edit_drag = None;
        let (src_w, src_h) = if asset.width > 0 && asset.height > 0 {
            (asset.width as f32, asset.height as f32)
        } else {
            ui_state
                .player_live_texture
                .as_ref()
                .and_then(|(id, tex)| (*id == asset.id).then_some(tex))
                .or_else(|| ui_state.media_textures.get(&asset.id))
                .map_or((0.0, 0.0), |tex| {
                    let ts = tex.resolution_vec2();
                    (ts.x, ts.y)
                })
        };
        if src_w > 0.0 && src_h > 0.0 && full.is_positive() {
            let (frame_rect, raw_phys) =
                compute_player_frame_rect_zoomed(full, src_w, src_h, 1.0, ppp);
            let frame_phys = apply_playback_quality_dims(raw_phys, ui_state.player_quality);
            ui_state.player_target_phys_size = frame_phys;
            if asset.kind == MediaAssetKind::Video {
                ui_state
                    .scrub_cache
                    .ensure_cached(asset, frame_phys, ui.ctx().clone());
            }
            if asset.kind == MediaAssetKind::Video && !state.is_playing {
                let target_phys = media_playback::compute_viewport_playback_dimensions(
                    asset.width,
                    asset.height,
                    frame_phys.0,
                    frame_phys.1,
                );
                if ui_state.player_fullscreen_seeking {
                    ui_state.player_still_req_key = None;
                    if !ui_state.apply_cached_scrub_frame(
                        ui.ctx(),
                        asset.id,
                        state.preview_time_secs,
                        0.35,
                    ) {
                        let bucket = (state.preview_time_secs * 30.0).round() as i64;
                        if ui_state.last_fast_scrub_key != Some((asset.id, bucket)) {
                            ui_state.last_fast_scrub_key = Some((asset.id, bucket));
                            ui_state.seek_worker.request(
                                asset.id,
                                asset.path.clone(),
                                state.preview_time_secs,
                                target_phys,
                                SeekMode::FastScrub,
                                ui.ctx().clone(),
                            );
                        }
                    }
                } else {
                    let req_key = (asset.id, target_phys.0, target_phys.1);
                    let live_matches = ui_state.player_live_texture.as_ref().is_some_and(|(id, tex)| {
                        if *id != asset.id {
                            return false;
                        }
                        let [tw, th] = tex.resolution();
                        (tw as i32 - target_phys.0 as i32).abs() <= 4
                            && (th as i32 - target_phys.1 as i32).abs() <= 4
                    });
                    if (!live_matches && ui_state.player_still_req_key != Some(req_key))
                        || ui_state.player_still_req_key.is_none()
                    {
                        ui_state.player_still_req_key = Some(req_key);
                        ui_state.last_fast_scrub_key = None;
                        ui_state.seek_worker.request(
                            asset.id,
                            asset.path.clone(),
                            state.preview_time_secs,
                            target_phys,
                            SeekMode::Exact,
                            ui.ctx().clone(),
                        );
                    }
                }
            }
            let preview_tex = ui_state
                .player_live_texture
                .as_ref()
                .and_then(|(id, tex)| (*id == asset.id).then_some(tex))
                .or_else(|| ui_state.media_textures.get(&asset.id));
            if let Some(tex) = preview_tex {
                let stage_painter = ui.painter().with_clip_rect(full);
                stage_painter.image(tex.id(), frame_rect, uv, Color32::WHITE);
                if ui_state.player_operator_safe_area {
                    paint_player_safe_area_overlay(&stage_painter, frame_rect, full, true, None);
                }
            }
        }
    } else if has_timeline {
        let canvas_dims = state.timeline_canvas_dimensions().or_else(|| {
            active_timeline
                .as_ref()
                .and_then(|(_, a)| (a.width > 0 && a.height > 0).then_some((a.width, a.height)))
        });
        let (canvas_w, canvas_h) = canvas_dims.map_or((0.0, 0.0), |(w, h)| (w as f32, h as f32));
        let is_portrait = canvas_h > canvas_w && canvas_w > 0.0;
        if canvas_w > 0.0 && canvas_h > 0.0 && full.is_positive() {
            let (base_rect, raw_phys) =
                compute_player_frame_rect_zoomed(full, canvas_w, canvas_h, 1.0, ppp);
            let frame_phys = apply_playback_quality_dims(raw_phys, ui_state.player_quality);
            ui_state.player_target_phys_size = frame_phys;
            let visible_clip = base_rect.intersect(full);
            let stage_painter = ui.painter().with_clip_rect(full);
            stage_painter.rect_filled(base_rect, CornerRadius::ZERO, Color32::BLACK);

            if let Some((ref clip, ref asset)) = active_timeline {
                let src_w = if asset.width > 0 { asset.width as f32 } else { canvas_w };
                let src_h = if asset.height > 0 { asset.height as f32 } else { canvas_h };
                let src_time =
                    timeline_clip_effective_source_secs(clip, state.timeline_playhead_secs);
                if asset.kind == MediaAssetKind::Video {
                    ui_state
                        .scrub_cache
                        .ensure_cached(asset, frame_phys, ui.ctx().clone());
                }
                if asset.kind == MediaAssetKind::Video && !state.is_playing {
                    let target_phys = media_playback::compute_viewport_playback_dimensions(
                        asset.width,
                        asset.height,
                        frame_phys.0,
                        frame_phys.1,
                    );
                    if ui_state.player_fullscreen_seeking {
                        ui_state.timeline_still_key = None;
                        ui_state.timeline_seek_dirty = false;
                        if !ui_state.apply_cached_scrub_frame(ui.ctx(), asset.id, src_time, 0.35) {
                            let bucket = (src_time * 30.0).round() as i64;
                            if ui_state.last_fast_scrub_key != Some((asset.id, bucket)) {
                                ui_state.last_fast_scrub_key = Some((asset.id, bucket));
                                ui_state.seek_worker.request(
                                    asset.id,
                                    asset.path.clone(),
                                    src_time,
                                    target_phys,
                                    SeekMode::FastScrub,
                                    ui.ctx().clone(),
                                );
                            }
                        }
                    } else {
                        let src_ms = (src_time * 1000.0).round() as i64;
                        let req_key = (clip.id, target_phys.0, target_phys.1, src_ms);
                        if ui_state.timeline_still_key != Some(req_key) {
                            ui_state.timeline_still_key = Some(req_key);
                            ui_state.last_fast_scrub_key = None;
                            if ui_state.timeline_seek_dirty
                                || ui_state
                                    .player_live_texture
                                    .as_ref()
                                    .is_none_or(|(id, _)| *id != asset.id)
                            {
                                let _ = ui_state.apply_cached_scrub_frame(
                                    ui.ctx(),
                                    asset.id,
                                    src_time,
                                    0.35,
                                );
                            }
                            ui_state.timeline_seek_dirty = false;
                            ui_state.seek_worker.request(
                                asset.id,
                                asset.path.clone(),
                                src_time,
                                target_phys,
                                SeekMode::Exact,
                                ui.ctx().clone(),
                            );
                        }
                    }
                }
                let preview_tex = ui_state
                    .player_live_texture
                    .as_ref()
                    .and_then(|(id, tex)| (*id == asset.id).then_some(tex))
                    .or_else(|| ui_state.media_textures.get(&asset.id));
                let media_fit = fit_media_rect_in_canvas(base_rect, src_w, src_h);
                let draw_rect = apply_video_transform_rect(media_fit, src_w, &clip.transform);
                if let Some(tex) = preview_tex {
                    if visible_clip.is_positive() {
                        let clip_painter = ui.painter().with_clip_rect(visible_clip);
                        if clip.transform.rotate_deg.abs() < 1e-4 && !clip.quick_tools.mirror_h {
                            clip_painter.image(tex.id(), draw_rect, uv, Color32::WHITE);
                        } else {
                            paint_rotated_image_mirrored(
                                &clip_painter,
                                tex.id(),
                                draw_rect.center(),
                                draw_rect.size(),
                                clip.transform.rotate_deg.to_radians(),
                                clip.quick_tools.mirror_h,
                                Color32::WHITE,
                            );
                        }
                    }
                }
            }
            let active_social = if is_portrait {
                ui_state.player_safe_area
            } else {
                PlayerSocialSafeArea::None
            };
            let social_tex = ui_state.social_safe_area_texture(ui.ctx(), active_social);
            if ui_state.player_operator_safe_area || social_tex.is_some() {
                paint_player_safe_area_overlay(
                    &stage_painter,
                    base_rect,
                    full,
                    ui_state.player_operator_safe_area,
                    social_tex,
                );
            }
        }
    }

    // 2. Compute `FullScreenToolBar` geometry (`577×44`, `bottomMargin: 66`, auto-hide `1000ms`).
    let (cur_secs, total_secs, fps) = if let Some(ref asset) = selected_asset {
        (state.preview_time_secs, asset.duration_secs.max(0.0), asset.fps.max(1.0))
    } else if has_timeline {
        let fps = active_timeline
            .as_ref()
            .map_or_else(|| active_timeline_fps(state), |(_, a)| a.fps.max(1.0));
        (state.timeline_playhead_secs, state.timeline_duration_secs(), fps)
    } else {
        (0.0, 0.0, 30.0)
    };
    let cur_str = ImportedMediaAsset::format_timecode(cur_secs, fps);
    let total_str = ImportedMediaAsset::format_timecode(total_secs, fps);
    let bar_blend_bg = Color32::from_rgb(0x07, 0x07, 0x09);
    let cur_w = cleartype_text.measure_width_tabular(
        ui,
        "00:00:00:00",
        11.0,
        CtWeight::Regular,
        PLAYER_TIMECODE_CURRENT_FG,
        bar_blend_bg,
    );
    let slash_w = cleartype_text.measure_width(
        ui,
        "/",
        11.0,
        CtWeight::Regular,
        FULLSCREEN_TOOLBAR_SEP_FG,
        bar_blend_bg,
    );
    let total_w = cleartype_text.measure_width_tabular(
        ui,
        &total_str,
        11.0,
        CtWeight::Regular,
        PLAYER_TIMECODE_TOTAL_FG,
        bar_blend_bg,
    );
    let layout = compute_fullscreen_toolbar_layout(full, cur_w, slash_w, total_w);

    let (pointer_pos, pointer_moved, any_pressed) = ui.input(|i| {
        (
            i.pointer.hover_pos().or_else(|| i.pointer.interact_pos()),
            i.pointer.delta().length_sq() > 0.25,
            i.pointer.any_pressed(),
        )
    });
    let pointer_in_bar = pointer_pos.is_some_and(|p| layout.bar_rect.contains(p));
    if pointer_moved || pointer_in_bar || any_pressed || ui_state.player_fullscreen_seeking {
        ui_state.player_fullscreen_last_activity = now;
    }
    let toolbar_visible = ui_state.player_fullscreen_seeking
        || pointer_in_bar
        || (now - ui_state.player_fullscreen_last_activity) <= FULLSCREEN_TOOLBAR_HIDE_TIMEOUT_SECS;

    if toolbar_visible {
        if !ui_state.player_fullscreen_seeking && !pointer_in_bar {
            ui.ctx()
                .request_repaint_after(std::time::Duration::from_millis(200));
        }

        let bar = layout.bar_rect;
        let cy = bar.center().y.round();
        let [br, bg, bb, ba] = FULLSCREEN_TOOLBAR_BG_RGBA;
        ui.painter().rect_filled(
            bar,
            CornerRadius::same(FULLSCREEN_TOOLBAR_RADIUS),
            Color32::from_rgba_unmultiplied(br, bg, bb, ba),
        );

        // Play / Pause (`FullScreenToolBar.qml:462-483`: `28×28`, `leftMargin: 8`).
        let play_resp = ui.interact(
            layout.play_rect,
            egui::Id::NULL.with("ed_fs_play"),
            Sense::click(),
        );
        if play_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let play_tex = if state.is_playing {
            &editor_icons.player_pause
        } else {
            &editor_icons.player_play
        };
        ui.painter().image(
            play_tex.id(),
            layout.play_rect,
            uv,
            if play_resp.hovered() {
                Color32::WHITE
            } else {
                Color32::from_rgb(0xE0, 0xE0, 0xE6)
            },
        );
        if play_resp.clicked() {
            if selected_asset.is_some() {
                toggle_media_preview_playback(state, ui_state, ui.ctx());
            } else if has_timeline {
                toggle_timeline_playback(state, ui_state, ui.ctx());
            }
        }

        // Timecode `00:00:00:00 / 00:00:11:00` (`FullScreenToolBar.qml:485-529`).
        cleartype_text.paint_left_center_tabular_w(
            ui,
            Pos2::new(layout.cur_tc_x.round(), cy),
            &cur_str,
            11.0,
            CtWeight::Regular,
            PLAYER_TIMECODE_CURRENT_FG,
            bar_blend_bg,
        );
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(layout.slash_x.round(), cy),
            "/",
            11.0,
            CtWeight::Regular,
            FULLSCREEN_TOOLBAR_SEP_FG,
            bar_blend_bg,
        );
        cleartype_text.paint_left_center_tabular_w(
            ui,
            Pos2::new(layout.total_tc_x.round(), cy),
            &total_str,
            11.0,
            CtWeight::Regular,
            PLAYER_TIMECODE_TOTAL_FG,
            bar_blend_bg,
        );

        // Seekbar (`FullScreenToolBar.qml:531-670`: `height: 2`, `#252528` bg, `#00C1CD` fill, `8×8` `progressbtn.svg`).
        let track = layout.track_rect;
        let track_hit = Rect::from_min_max(
            Pos2::new(track.min.x - 4.0, bar.min.y + 8.0),
            Pos2::new(track.max.x + 4.0, bar.max.y - 8.0),
        );
        let seek_resp = ui.interact(
            track_hit,
            egui::Id::NULL.with("ed_fs_seekbar"),
            Sense::click_and_drag(),
        );
        if seek_resp.hovered() || seek_resp.dragged() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let dragging_now = seek_resp.dragged();
        let clicked_now = seek_resp.clicked();
        if dragging_now || clicked_now {
            if let Some(pos) = seek_resp.interact_pointer_pos() {
                let frac = f64::from(((pos.x - track.min.x) / track.width().max(1.0)).clamp(0.0, 1.0));
                let target_t = (frac * total_secs).clamp(0.0, total_secs);
                if state.is_playing {
                    state.is_playing = false;
                    ui_state.stop_playback();
                    ui_state.scrub_cache.set_playback_active(false);
                }
                if selected_asset.is_some() {
                    state.preview_time_secs = target_t;
                    ui_state.player_still_req_key = None;
                } else if has_timeline {
                    state.timeline_playhead_secs = target_t;
                    ui_state.timeline_seek_dirty = true;
                }
                ui.ctx().request_repaint();
            }
        }
        ui_state.player_fullscreen_seeking = dragging_now;

        let cur_for_bar = if selected_asset.is_some() {
            state.preview_time_secs
        } else {
            state.timeline_playhead_secs
        };
        let progress = if total_secs > 1e-6 {
            (cur_for_bar / total_secs).clamp(0.0, 1.0) as f32
        } else {
            0.0
        };
        let fill_x = (track.min.x + progress * track.width()).round();
        ui.painter()
            .rect_filled(track, CornerRadius::same(1), FULLSCREEN_TOOLBAR_TRACK_BG);
        if fill_x > track.min.x {
            ui.painter().rect_filled(
                Rect::from_min_max(track.min, Pos2::new(fill_x, track.max.y)),
                CornerRadius::same(1),
                PLAYER_TIMECODE_CURRENT_FG,
            );
        }
        let dot_rect = Rect::from_center_size(Pos2::new(fill_x, cy), Vec2::splat(8.0));
        ui.painter()
            .image(editor_icons.player_progress_dot.id(), dot_rect, uv, Color32::WHITE);

        // Right separator `|` (`FullScreenToolBar.qml:711-720`: `#6C6C6C`).
        ui.painter().rect_filled(
            Rect::from_min_size(Pos2::new(layout.sep2_x.round(), cy - 6.0), Vec2::new(1.0, 12.0)),
            CornerRadius::ZERO,
            FULLSCREEN_TOOLBAR_SEP_FG,
        );

        // Exit Fullscreen button (`FullScreenToolBar.qml:804-827`: `28×28`, `quitfullscreen.svg`).
        let quit_resp = ui.interact(
            layout.quit_rect,
            egui::Id::NULL.with("ed_fs_quit"),
            Sense::click(),
        );
        if quit_resp.hovered() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            paint_instant_lv_tooltip(
                ui,
                Pos2::new(layout.quit_rect.center().x, bar.min.y - 35.0),
                full,
                "Exit full screen",
                cleartype_text,
            );
        }
        ui.painter().image(
            editor_icons.player_quit_fullscreen.id(),
            layout.quit_rect,
            uv,
            if quit_resp.hovered() {
                Color32::WHITE
            } else {
                Color32::from_rgb(0xE0, 0xE0, 0xE6)
            },
        );
        if quit_resp.clicked() {
            exit_player_fullscreen(ui, ui_state);
        }
    }
}

fn show_player_menu_popup(
    ui: &egui::Ui,
    anchor: Rect,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    now: f64,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let items = ["Preview quality", "Export still frame", "Show safe area"];
    let popup_size = Vec2::new(164.0, (items.len() as f32) * 28.0 + 10.0);
    let popup_pos = Pos2::new((anchor.max.x - popup_size.x).round(), anchor.max.y + 4.0);
    let popup_rect = Rect::from_min_size(popup_pos, popup_size);
    let mut close = false;

    egui::Area::new(egui::Id::NULL.with("ed_player_menu_popup"))
        .order(egui::Order::Foreground)
        .fixed_pos(popup_pos)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(popup_size, Sense::hover());
            let menu_bg = Color32::from_rgb(0x2E, 0x2E, 0x32);
            ui.painter().rect(
                rect,
                CornerRadius::same(8),
                menu_bg,
                Stroke::new(1.0, Color32::from_rgb(0x3D, 0x3D, 0x42)),
                StrokeKind::Inside,
            );
            for (idx, label) in items.iter().enumerate() {
                let row = Rect::from_min_size(
                    Pos2::new(rect.min.x + 4.0, rect.min.y + 5.0 + (idx as f32) * 28.0),
                    Vec2::new(rect.width() - 8.0, 28.0),
                );
                let resp = ui.interact(row, egui::Id::NULL.with(("ed_pm_opt", idx)), Sense::click());
                let rbg = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    let h = Color32::from_rgb(0x3E, 0x3E, 0x44);
                    ui.painter().rect_filled(row, CornerRadius::same(4), h);
                    h
                } else {
                    menu_bg
                };
                if idx == 2 && ui_state.player_operator_safe_area {
                    let chk_rect = Rect::from_min_size(
                        Pos2::new(row.min.x + 2.0, (row.center().y - 14.0).round()),
                        Vec2::splat(28.0),
                    );
                    ui.painter()
                        .image(editor_icons.menu_check_cyan.id(), chk_rect, uv, Color32::WHITE);
                }
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(row.min.x + 28.0, row.center().y.round()),
                    label,
                    11.5,
                    CtWeight::Regular,
                    rgb(EditorPalette::TEXT_PRIMARY),
                    rbg,
                );
                if resp.clicked() {
                    match idx {
                        0 => {
                            ui_state.player_bar_popup = Some(PlayerBarPopup::PlaybackQuality);
                        }
                        2 => {
                            ui_state.player_operator_safe_area = !ui_state.player_operator_safe_area;
                        }
                        _ => {
                            ui_state.show_toast(*label, now);
                        }
                    }
                    close = true;
                }
            }
        });

    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| popup_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }
    let clicked_out = ui.input(|i| {
        i.pointer.primary_pressed()
            && i.pointer
                .interact_pos()
                .is_some_and(|p| !popup_rect.contains(p) && !anchor.contains(p))
    });
    if close || clicked_out || ui.input(|i| i.key_pressed(egui::Key::Escape)) {
        ui_state.player_menu_open = false;
    }
}

/// Floating bottom-right `EditPilot` capsule (`CommonAgentCollapsedBubble.qml`: `pillHeight: 48`, `radius: 24`).
fn show_editpilot_pill(
    ui: &mut egui::Ui,
    window_rect: Rect,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let now = ui.input(|i| i.time);
    let pill_h = EditorLayoutMetrics::EDITPILOT_PILL_HEIGHT;
    let quick_half_w = 40.5_f32;
    let label = "EditPilot";
    let pill_bg = Color32::from_rgb(0x34, 0x36, 0x3A);
    let label_w = cleartype_text.measure_width(ui, label, 12.0, CtWeight::Medium, Color32::WHITE, pill_bg);
    let pill_w = (86.5 + label_w).round();

    let default_pos = Pos2::new(
        (window_rect.max.x - pill_w - 14.0).round(),
        (window_rect.max.y - pill_h - 14.0).round(),
    );
    let min_x = window_rect.min.x + 16.0;
    let max_x = (window_rect.max.x - pill_w - 14.0).max(min_x);
    let min_y = window_rect.min.y + EditorLayoutMetrics::TITLEBAR_HEIGHT + 12.0;
    let max_y = (window_rect.max.y - pill_h - 14.0).max(min_y);

    let pos = Pos2::new(
        (default_pos.x + ui_state.editpilot_offset.x).clamp(min_x, max_x).round(),
        (default_pos.y + ui_state.editpilot_offset.y).clamp(min_y, max_y).round(),
    );
    let pill_rect = Rect::from_min_size(pos, Vec2::new(pill_w, pill_h));
    if ui.input(|i| i.pointer.interact_pos().is_some_and(|p| pill_rect.contains(p))) {
        ui_state.media_click_over_popup = true;
    }

    // Soft ambient drop shadow behind the floating capsule.
    for (expand, dy, alpha) in [(6.0, 6.0, 34), (3.0, 3.0, 56), (1.0, 1.0, 72)] {
        ui.painter().rect_filled(
            pill_rect.translate(Vec2::new(0.0, dy)).expand(expand),
            CornerRadius::same(24 + expand as u8),
            Color32::from_rgba_unmultiplied(0, 0, 0, alpha),
        );
    }

    let resp = ui.interact(
        pill_rect,
        egui::Id::NULL.with("ed_editpilot_pill"),
        Sense::click_and_drag(),
    );
    if resp.dragged() {
        ui_state.editpilot_offset += resp.drag_delta();
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
    } else if resp.hovered() {
        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
    }

    // Pill base fill + soft cyan-teal inner sheen on the right EditPilot half + crisp rim stroke.
    let fill = if resp.hovered() && !resp.dragged() {
        Color32::from_rgb(0x3B, 0x3E, 0x43)
    } else {
        pill_bg
    };
    ui.painter().rect_filled(pill_rect, CornerRadius::same(24), fill);
    // Subtle cyan glow centered around the EditPilot emblem (matches CapCut's `collapsed_bubble_mask_with_quick_edit.png`).
    let glow_center = Pos2::new(pill_rect.min.x + quick_half_w + 20.0, pill_rect.center().y);
    ui.painter().circle_filled(
        glow_center,
        18.0,
        Color32::from_rgba_unmultiplied(0x00, 0xC8, 0xDC, 24),
    );
    ui.painter().circle_filled(
        glow_center,
        11.0,
        Color32::from_rgba_unmultiplied(0x00, 0xD8, 0xEC, 26),
    );
    ui.painter().rect_stroke(
        pill_rect,
        CornerRadius::same(24),
        Stroke::new(1.0, Color32::from_rgba_unmultiplied(255, 255, 255, 58)),
        StrokeKind::Inside,
    );

    // Left Quick Edit icon (`quickEditHalf`: `32×32`, `leftMargin: 6`, `20×20` icon at 0.4 opacity).
    let qe_center = Pos2::new((pill_rect.min.x + 22.0).round(), pill_rect.center().y.round());
    let pointer_in_left = ui
        .input(|i| i.pointer.hover_pos())
        .is_some_and(|p| pill_rect.contains(p) && p.x < pill_rect.min.x + quick_half_w);
    if pointer_in_left && !resp.dragged() {
        ui.painter().circle_filled(
            qe_center,
            16.0,
            Color32::from_rgba_unmultiplied(255, 255, 255, 16),
        );
    }
    ui.painter().image(
        editor_icons.quick_edit_entry.id(),
        Rect::from_center_size(qe_center, Vec2::splat(19.0)),
        uv,
        Color32::from_rgba_unmultiplied(255, 255, 255, 118),
    );

    // Subtle vertical divider (`x = pill_rect.min.x + quick_half_w`).
    let div_x = (pill_rect.min.x + quick_half_w).round();
    ui.painter().rect_filled(
        Rect::from_min_size(
            Pos2::new(div_x, (pill_rect.min.y + 8.0).round()),
            Vec2::new(1.0, pill_h - 16.0),
        ),
        CornerRadius::ZERO,
        Color32::from_rgba_unmultiplied(255, 255, 255, 34),
    );

    // Right EditPilot cyan logo (`20×20`) + `"EditPilot"` (`12px` Medium `#FFFFFF`).
    let logo_cx = (div_x + 19.0).round();
    ui.painter().image(
        editor_icons.editpilot_logo.id(),
        Rect::from_center_size(Pos2::new(logo_cx, pill_rect.center().y.round()), Vec2::splat(20.0)),
        uv,
        Color32::WHITE,
    );
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new((logo_cx + 15.0).round(), pill_rect.center().y.round()),
        label,
        12.0,
        CtWeight::Medium,
        Color32::WHITE,
        fill,
    );

    if resp.clicked() {
        if pointer_in_left {
            ui_state.show_toast("Quick Edit activates once media is added", now);
        } else {
            ui_state.show_toast("EditPilot assistant ready", now);
        }
    }
}

/// Interactive `Project settings` modal dialog (`ProjectConfigDialog.qml`).
fn show_modify_dialog(
    ui: &egui::Ui,
    window_rect: Rect,
    state: &mut EditorWorkspaceState,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let draft = ui_state.modify_draft.get_or_insert_with(|| {
        let fps = if state.details.frame_rate.ends_with("fps")
            && !state.details.frame_rate.contains(' ')
        {
            state.details.frame_rate.replace("fps", " fps")
        } else {
            state.details.frame_rate.clone()
        };
        ModifyDialogDraft {
            tab: 0,
            name: state.details.name.clone(),
            copy_media: false,
            color_space: "Rec. 709 SDR".to_owned(),
            arrange_layers: state.details.arrange_layers,
            aspect_ratio: state.details.aspect_ratio.clone(),
            resolution: state.details.resolution.clone(),
            frame_rate: fps,
            proxy_enabled: state.details.proxy_enabled,
            proxy_resolution: "720P".to_owned(),
            open_combo: None,
        }
    });

    // Modal scrim backdrop (blocks hover/clicks on underlying editor panels).
    egui::Area::new(egui::Id::NULL.with("ed_modify_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(window_rect.min)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (scrim_rect, _) = ui.allocate_exact_size(window_rect.size(), Sense::click_and_drag());
            ui.painter().rect_filled(
                scrim_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(0, 0, 0, 125),
            );
        });
    let dlg_h = if draft.tab == 0 { 616.0 } else { 252.0 };
    let dlg_size = Vec2::new(512.0, dlg_h);
    let dlg_pos = Pos2::new(
        (window_rect.center().x - dlg_size.x * 0.5).round(),
        (window_rect.center().y - dlg_size.y * 0.5).round(),
    );
    let mut close = ui.input(|i| i.key_pressed(egui::Key::Escape));
    let mut save = false;
    let mut pending_tab: Option<usize> = None;
    let mut toggle_proxy = false;
    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let mut hovered_tip: Option<(Pos2, &'static str)> = None;
    let mut active_combo_popup: Option<(&'static str, Rect, &[&'static str])> = None;

    egui::Area::new(egui::Id::NULL.with("ed_modify_dialog"))
        .order(egui::Order::Foreground)
        .fixed_pos(dlg_pos)
        .constrain(false)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (dlg_rect, _) = ui.allocate_exact_size(dlg_size, Sense::click_and_drag());
            let bg = Color32::from_rgb(0x22, 0x22, 0x24);
            let card_bg = Color32::from_rgb(0x19, 0x19, 0x1B);
            let field_bg = Color32::from_rgb(0x2B, 0x2B, 0x2E);
            let muted_fg = Color32::from_rgb(0x98, 0x98, 0x9E);
            let header_fg = Color32::from_rgb(0x7E, 0x7E, 0x84);
            let text_fg = rgb(EditorPalette::TEXT_PRIMARY);
            let cyan = rgb(EditorPalette::BRAND_CYAN);

            let shadow = egui::Shadow {
                offset: [0, 8],
                blur: 28,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 115),
            };
            ui.painter().add(shadow.as_shape(dlg_rect, CornerRadius::same(10)));
            ui.painter().rect(
                dlg_rect,
                CornerRadius::same(10),
                bg,
                Stroke::new(1.0, Color32::from_rgb(0x34, 0x34, 0x38)),
                StrokeKind::Inside,
            );

            // Title bar ("Project settings" + subtle divider).
            let title_y = (dlg_rect.min.y + 20.0).round();
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new((dlg_rect.min.x + 18.0).round(), title_y),
                "Project settings",
                12.5,
                CtWeight::SemiBold,
                text_fg,
                bg,
            );
            ui.painter().hline(
                dlg_rect.min.x..=dlg_rect.max.x,
                (dlg_rect.min.y + 38.0).round(),
                Stroke::new(1.0, Color32::from_rgb(0x2E, 0x2E, 0x30)),
            );

            // Segmented tab strip (`Details` | `Performance`).
            let tab_outer = Rect::from_min_size(
                Pos2::new(dlg_rect.min.x + 16.0, dlg_rect.min.y + 48.0),
                Vec2::new(dlg_rect.width() - 32.0, 26.0),
            );
            let tab_track_bg = Color32::from_rgb(0x18, 0x18, 0x1A);
            ui.painter().rect_filled(tab_outer, CornerRadius::same(6), tab_track_bg);
            let half_w = (tab_outer.width() - 4.0) * 0.5;
            for (t_idx, t_label) in ["Details", "Performance"].into_iter().enumerate() {
                let trect = Rect::from_min_size(
                    Pos2::new(tab_outer.min.x + 2.0 + (t_idx as f32) * half_w, tab_outer.min.y + 2.0),
                    Vec2::new(half_w, tab_outer.height() - 4.0),
                );
                let tresp = ui.interact(trect, egui::Id::NULL.with(("ed_ps_tab", t_idx)), Sense::click());
                if tresp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                if tresp.clicked() {
                    pending_tab = Some(t_idx);
                    draft.open_combo = None;
                }
                let active = draft.tab == t_idx;
                let tbg = if active {
                    let pill = Color32::from_rgb(0x38, 0x38, 0x3C);
                    ui.painter().rect_filled(trect, CornerRadius::same(4), pill);
                    pill
                } else {
                    tab_track_bg
                };
                let tfg = if active { text_fg } else { Color32::from_rgb(0xB4, 0xB4, 0xBC) };
                cleartype_text.paint_center_w(
                    ui,
                    trect.center().round(),
                    t_label,
                    11.5,
                    if active { CtWeight::Medium } else { CtWeight::Regular },
                    tfg,
                    tbg,
                );
            }

            // Inner `#19191B` content card (`radius: 8`).
            let card_rect = Rect::from_min_max(
                Pos2::new(dlg_rect.min.x + 16.0, tab_outer.max.y + 14.0),
                Pos2::new(dlg_rect.max.x - 16.0, dlg_rect.max.y - 58.0),
            );
            ui.painter().rect_filled(card_rect, CornerRadius::same(8), card_bg);

            let label_x = (card_rect.min.x + 22.0).round();
            let val_x = (card_rect.min.x + 180.0).round();
            let val_w = (card_rect.max.x - 22.0 - val_x).max(160.0);

            let paint_combo = |ui: &egui::Ui,
                               ct: &mut ClearTypeTextCache,
                               id_key: &'static str,
                               y: f32,
                               val: &str,
                               is_open: bool|
             -> (Rect, bool) {
                let r = Rect::from_min_size(Pos2::new(val_x, y), Vec2::new(val_w, 24.0));
                let resp = ui.interact(r, egui::Id::NULL.with(("ed_ps_cmb", id_key)), Sense::click());
                let bg_c = if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    Color32::from_rgb(0x33, 0x33, 0x37)
                } else {
                    field_bg
                };
                ui.painter().rect_filled(r, CornerRadius::same(4), bg_c);
                ct.paint_left_center_w(
                    ui,
                    Pos2::new(r.min.x + 10.0, r.center().y.round()),
                    val,
                    11.5,
                    CtWeight::Regular,
                    text_fg,
                    bg_c,
                );
                let arrow_tex = if is_open {
                    editor_icons.menu_arrow_up.id()
                } else {
                    editor_icons.menu_arrow_down.id()
                };
                ui.painter().image(
                    arrow_tex,
                    Rect::from_min_size(Pos2::new(r.max.x - 18.0, (r.center().y - 3.5).round()), Vec2::new(10.0, 7.0)),
                    uv,
                    Color32::from_rgb(0xC8, 0xC8, 0xCE),
                );
                (r, resp.clicked())
            };

            let paint_switch = |ui: &egui::Ui, id_key: &str, pos: Pos2, on: bool| -> bool {
                let r = Rect::from_min_size(pos, Vec2::new(36.0, 16.0));
                let resp = ui.interact(r, egui::Id::NULL.with(id_key), Sense::click());
                if resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let track = if on {
                    cyan
                } else {
                    Color32::from_rgb(0x42, 0x42, 0x46)
                };
                ui.painter().rect_filled(r, CornerRadius::same(8), track);
                let knob_x = if on { r.max.x - 8.0 } else { r.min.x + 8.0 };
                ui.painter().circle_filled(Pos2::new(knob_x, r.center().y), 5.5, Color32::WHITE);
                resp.clicked()
            };

            if draft.tab == 0 {
                let mut y = card_rect.min.y + 20.0;
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Details", 11.5, CtWeight::Regular, header_fg, card_bg);
                y += 30.0;

                // Name
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Name", 11.5, CtWeight::Regular, text_fg, card_bg);
                let name_box = Rect::from_min_size(Pos2::new(val_x, y), Vec2::new(val_w, 24.0));
                ui.painter().rect_filled(name_box, CornerRadius::same(4), field_bg);
                let mut child_ui = ui.new_child(egui::UiBuilder::new().max_rect(name_box.shrink2(Vec2::new(8.0, 3.0))));
                child_ui.add(
                    egui::TextEdit::singleline(&mut draft.name)
                        .frame(egui::Frame::NONE)
                        .font(FontId::new(11.5, FontFamily::Proportional))
                        .text_color(text_fg),
                );
                y += 38.0;

                // Save to
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 7.0), "Save to", 11.5, CtWeight::Regular, text_fg, card_bg);
                let full_path = state.details.full_path();
                let path_lines = wrap_text_lines(ui, cleartype_text, &full_path, 11.0, val_w, muted_fg, card_bg);
                for (li, line) in path_lines.iter().take(2).enumerate() {
                    cleartype_text.paint_left_center_w(ui, Pos2::new(val_x, y + 7.0 + (li as f32) * 15.0), line, 11.0, CtWeight::Regular, muted_fg, card_bg);
                }
                y += (path_lines.len().clamp(1, 2) as f32) * 15.0 + 18.0;

                // Imported media
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Imported media", 11.5, CtWeight::Regular, text_fg, card_bg);
                for (r_idx, (r_label, is_copy)) in [("Copy media to project", true), ("Stay in original location", false)].into_iter().enumerate() {
                    let ry = y + (r_idx as f32) * 24.0;
                    let rhit = Rect::from_min_size(Pos2::new(val_x, ry), Vec2::new(val_w, 18.0));
                    let rresp = ui.interact(rhit, egui::Id::NULL.with(("ed_ps_imp", r_idx)), Sense::click());
                    if rresp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    }
                    if rresp.clicked() {
                        draft.copy_media = is_copy;
                    }
                    let sel = draft.copy_media == is_copy;
                    let rc = Pos2::new(val_x + 7.0, rhit.center().y);
                    ui.painter().circle_stroke(rc, 6.0, Stroke::new(1.2, if sel { cyan } else { Color32::from_rgb(0x6C, 0x6C, 0x72) }));
                    if sel {
                        ui.painter().circle_filled(rc, 3.0, cyan);
                    }
                    cleartype_text.paint_left_center_w(ui, Pos2::new(val_x + 20.0, rhit.center().y.round()), r_label, 11.5, CtWeight::Medium, text_fg, card_bg);
                }
                y += 58.0;

                // Color space
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Color space", 11.5, CtWeight::Regular, text_fg, card_bg);
                let (cs_rect, cs_click) = paint_combo(ui, cleartype_text, "color_space", y, &draft.color_space, draft.open_combo == Some("color_space"));
                if cs_click {
                    draft.open_combo = if draft.open_combo == Some("color_space") { None } else { Some("color_space") };
                }
                if draft.open_combo == Some("color_space") {
                    active_combo_popup = Some(("color_space", cs_rect, &["Rec. 709 SDR", "Rec. 2020 SDR", "Rec. 2100 HLG", "Rec. 2100 PQ"]));
                }
                y += 38.0;

                // Arrange layers (?)
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Arrange layers", 11.5, CtWeight::Regular, text_fg, card_bg);
                let al_kw = cleartype_text.measure_width(ui, "Arrange layers", 11.5, CtWeight::Regular, text_fg, card_bg);
                let al_tip_rect = Rect::from_min_size(Pos2::new((label_x + al_kw + 5.0).round(), y + 3.0), Vec2::splat(10.0));
                ui.painter().image(editor_icons.help_tip.id(), al_tip_rect, uv, Color32::WHITE);
                if ui.interact(al_tip_rect, egui::Id::NULL.with("ed_ps_al_tip"), Sense::hover()).hovered() {
                    hovered_tip = Some((Pos2::new(al_tip_rect.center().x, al_tip_rect.max.y), "Layers can be reordered in every new project by default."));
                }
                if paint_switch(ui, "ed_ps_al_sw", Pos2::new(val_x, y), draft.arrange_layers) {
                    draft.arrange_layers = !draft.arrange_layers;
                }
                cleartype_text.paint_left_center_w(
                    ui,
                    Pos2::new(val_x, y + 26.0),
                    "*Cannot be turned off after turned on",
                    11.0,
                    CtWeight::Regular,
                    Color32::from_rgb(0xC9, 0xA8, 0x00),
                    card_bg,
                );
                y += 50.0;

                // Divider
                ui.painter().rect_filled(
                    Rect::from_min_size(Pos2::new(label_x, y), Vec2::new(card_rect.width() - 44.0, 1.0)),
                    CornerRadius::ZERO,
                    Color32::from_rgb(0x2A, 0x2A, 0x2E),
                );
                y += 18.0;

                // Timeline settings
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Timeline settings", 11.5, CtWeight::Regular, header_fg, card_bg);
                y += 30.0;

                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Apply to", 11.5, CtWeight::Regular, text_fg, card_bg);
                cleartype_text.paint_left_center_w(ui, Pos2::new(val_x, y + 8.0), "Timeline 01", 11.5, CtWeight::Regular, muted_fg, card_bg);
                y += 32.0;

                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Aspect ratio", 11.5, CtWeight::Regular, text_fg, card_bg);
                let (ar_rect, ar_click) = paint_combo(ui, cleartype_text, "aspect_ratio", y, &draft.aspect_ratio, draft.open_combo == Some("aspect_ratio"));
                if ar_click {
                    draft.open_combo = if draft.open_combo == Some("aspect_ratio") { None } else { Some("aspect_ratio") };
                }
                if draft.open_combo == Some("aspect_ratio") {
                    active_combo_popup = Some((
                        "aspect_ratio",
                        ar_rect,
                        &[
                            "Original",
                            "---",
                            "16:9",
                            "4:3",
                            "2.35:1",
                            "2:1",
                            "1.85:1",
                            "---",
                            "9:16",
                            "3:4",
                            "5.8-inch",
                            "1:1",
                        ],
                    ));
                }
                y += 36.0;

                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Resolution", 11.5, CtWeight::Regular, text_fg, card_bg);
                let (res_rect, res_click) = paint_combo(ui, cleartype_text, "resolution", y, &draft.resolution, draft.open_combo == Some("resolution"));
                if res_click {
                    draft.open_combo = if draft.open_combo == Some("resolution") { None } else { Some("resolution") };
                }
                if draft.open_combo == Some("resolution") {
                    active_combo_popup = Some(("resolution", res_rect, &["Adapted", "Custom"]));
                }
                y += 36.0;

                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Frame rate", 11.5, CtWeight::Regular, text_fg, card_bg);
                let fr_kw = cleartype_text.measure_width(ui, "Frame rate", 11.5, CtWeight::Regular, text_fg, card_bg);
                let fr_tip_rect = Rect::from_min_size(Pos2::new((label_x + fr_kw + 5.0).round(), y + 7.0), Vec2::splat(10.0));
                ui.painter().image(editor_icons.help_tip.id(), fr_tip_rect, uv, Color32::WHITE);
                if ui.interact(fr_tip_rect, egui::Id::NULL.with("ed_ps_fr_tip"), Sense::hover()).hovered() {
                    hovered_tip = Some((Pos2::new(fr_tip_rect.center().x, fr_tip_rect.max.y), "Set the frame rate for the current timeline."));
                }
                let (fr_rect, fr_click) = paint_combo(ui, cleartype_text, "frame_rate", y, &draft.frame_rate, draft.open_combo == Some("frame_rate"));
                if fr_click {
                    draft.open_combo = if draft.open_combo == Some("frame_rate") { None } else { Some("frame_rate") };
                }
                if draft.open_combo == Some("frame_rate") {
                    active_combo_popup = Some((
                        "frame_rate",
                        fr_rect,
                        &["24.00 fps", "25.00 fps", "29.97 fps", "30.00 fps", "50.00 fps", "59.94 fps", "60.00 fps"],
                    ));
                }
            } else {
                let mut y = card_rect.min.y + 24.0;
                cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 8.0), "Proxy", 11.5, CtWeight::Regular, text_fg, card_bg);
                if paint_switch(ui, "ed_ps_px_sw", Pos2::new(val_x, y), draft.proxy_enabled) {
                    toggle_proxy = true;
                }
                if !draft.proxy_enabled {
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(val_x, y + 32.0),
                        "Turn it on to edit smoothly and faster without losing",
                        11.0,
                        CtWeight::Regular,
                        muted_fg,
                        card_bg,
                    );
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(val_x, y + 47.0),
                        "video quality.",
                        11.0,
                        CtWeight::Regular,
                        muted_fg,
                        card_bg,
                    );
                } else {
                    y += 38.0;
                    cleartype_text.paint_left_center_w(ui, Pos2::new(label_x, y + 12.0), "Resolution", 11.5, CtWeight::Regular, text_fg, card_bg);
                    let (pr_rect, pr_click) = paint_combo(ui, cleartype_text, "proxy_resolution", y, &draft.proxy_resolution, draft.open_combo == Some("proxy_resolution"));
                    if pr_click {
                        draft.open_combo = if draft.open_combo == Some("proxy_resolution") { None } else { Some("proxy_resolution") };
                    }
                    if draft.open_combo == Some("proxy_resolution") {
                        active_combo_popup = Some(("proxy_resolution", pr_rect, &["720P", "540P"]));
                    }
                }
            }

            // Bottom Save & Cancel full-width 50/50 buttons (`height: 28`, `spacing: 8`).
            let btn_y = dlg_rect.max.y - 44.0;
            let btn_w = ((dlg_rect.width() - 32.0 - 8.0) * 0.5).floor();
            let save_rect = Rect::from_min_size(Pos2::new(dlg_rect.min.x + 16.0, btn_y), Vec2::new(btn_w, 28.0));
            let cancel_rect = Rect::from_min_size(Pos2::new(save_rect.max.x + 8.0, btn_y), Vec2::new(btn_w, 28.0));

            let save_resp = ui.interact(save_rect, egui::Id::NULL.with("ed_ps_save"), Sense::click());
            let sbg = if save_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x0C, 0xCB, 0xD7)
            } else {
                cyan
            };
            ui.painter().rect_filled(save_rect, CornerRadius::same(4), sbg);
            cleartype_text.paint_center_w(ui, save_rect.center().round(), "Save", 12.0, CtWeight::SemiBold, Color32::WHITE, sbg);
            if save_resp.clicked() {
                save = true;
            }

            let cancel_resp = ui.interact(cancel_rect, egui::Id::NULL.with("ed_ps_cancel"), Sense::click());
            let cbg = if cancel_resp.hovered() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x58, 0x58, 0x5C)
            } else {
                Color32::from_rgb(0x48, 0x48, 0x4C)
            };
            ui.painter().rect_filled(cancel_rect, CornerRadius::same(4), cbg);
            cleartype_text.paint_center_w(ui, cancel_rect.center().round(), "Cancel", 12.0, CtWeight::SemiBold, text_fg, cbg);
            if cancel_resp.clicked() {
                close = true;
            }
        });

    if let Some((key, anchor, opts)) = active_combo_popup {
        let current_val = match key {
            "color_space" => draft.color_space.clone(),
            "aspect_ratio" => draft.aspect_ratio.clone(),
            "resolution" => draft.resolution.clone(),
            "frame_rate" => draft.frame_rate.clone(),
            "proxy_resolution" => draft.proxy_resolution.clone(),
            _ => String::new(),
        };
        let row_h = 28.0;
        let div_h = 9.0;
        let total_rows_h: f32 = opts.iter().map(|&o| if o == "---" { div_h } else { row_h }).sum();
        let pop_w = if key == "aspect_ratio" { 216.0 } else { anchor.width() };
        let pop_h = 12.0 + total_rows_h;
        let pop_y = if key == "frame_rate" {
            (anchor.min.y - pop_h - 3.0).max(window_rect.min.y + 8.0)
        } else if key == "aspect_ratio" || anchor.max.y + 3.0 + pop_h > window_rect.max.y - 16.0 {
            (anchor.center().y - pop_h * 0.5).clamp(window_rect.min.y + 8.0, (window_rect.max.y - pop_h - 12.0).max(window_rect.min.y + 8.0))
        } else {
            anchor.max.y + 3.0
        };
        let pop_pos = Pos2::new(anchor.min.x.round(), pop_y.round());
        let pop_size = Vec2::new(pop_w, pop_h);
        let pop_rect = Rect::from_min_size(pop_pos, pop_size);
        egui::Area::new(egui::Id::NULL.with(("ed_ps_cmb_pop", key)))
            .order(egui::Order::Tooltip)
            .fixed_pos(pop_pos)
            .interactable(true)
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(pop_size, Sense::hover());
                let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                paint_lv_menu_surface(ui.painter(), rect, 6);
                let mut cy = rect.min.y + 6.0;
                for (idx, &opt) in opts.iter().enumerate() {
                    if opt == "---" {
                        let line_y = (cy + div_h * 0.5).round();
                        ui.painter().hline(
                            (rect.min.x + 4.0)..=(rect.max.x - 4.0),
                            line_y,
                            Stroke::new(1.0, Color32::from_rgb(0x3E, 0x3E, 0x42)),
                        );
                        cy += div_h;
                        continue;
                    }
                    let row = Rect::from_min_size(
                        Pos2::new(rect.min.x + 4.0, cy),
                        Vec2::new(rect.width() - 8.0, row_h),
                    );
                    cy += row_h;
                    let resp = ui.interact(row, egui::Id::NULL.with(("ed_ps_opt", key, idx)), Sense::click());
                    let rbg = if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                        ui.painter().rect_filled(row, CornerRadius::same(4), h);
                        h
                    } else {
                        menu_bg
                    };
                    if opt == current_val {
                        let chk_rect = Rect::from_min_size(
                            Pos2::new(rect.min.x + 4.0, (row.center().y - 14.0).round()),
                            Vec2::splat(28.0),
                        );
                        ui.painter().image(editor_icons.menu_check_cyan.id(), chk_rect, uv, Color32::WHITE);
                    }
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(row.min.x + 30.0, row.center().y.round()),
                        opt,
                        11.5,
                        CtWeight::Regular,
                        rgb(EditorPalette::TEXT_PRIMARY),
                        rbg,
                    );
                    if key == "aspect_ratio" {
                        let icon_sz = match opt {
                            "16:9" => Some(Vec2::new(17.0, 9.0)),
                            "4:3" => Some(Vec2::new(16.0, 12.0)),
                            "2.35:1" => Some(Vec2::new(17.0, 7.0)),
                            "2:1" => Some(Vec2::new(17.0, 8.0)),
                            "1.85:1" => Some(Vec2::new(17.0, 9.0)),
                            "9:16" => Some(Vec2::new(9.0, 17.0)),
                            "3:4" => Some(Vec2::new(12.0, 16.0)),
                            "5.8-inch" => Some(Vec2::new(8.0, 17.0)),
                            "1:1" => Some(Vec2::new(15.0, 15.0)),
                            _ => None,
                        };
                        if let Some(sz) = icon_sz {
                            let ir = Rect::from_center_size(
                                Pos2::new((row.max.x - 20.0).round(), row.center().y.round()),
                                sz,
                            );
                            ui.painter().rect(
                                ir,
                                CornerRadius::ZERO,
                                Color32::from_rgb(0x48, 0x48, 0x4C),
                                Stroke::new(1.0, Color32::from_rgb(0xB8, 0xB8, 0xC0)),
                                StrokeKind::Inside,
                            );
                        }
                    }
                    if resp.clicked() {
                        match key {
                            "color_space" => draft.color_space = opt.to_owned(),
                            "aspect_ratio" => draft.aspect_ratio = opt.to_owned(),
                            "resolution" => draft.resolution = opt.to_owned(),
                            "frame_rate" => draft.frame_rate = opt.to_owned(),
                            "proxy_resolution" => draft.proxy_resolution = opt.to_owned(),
                            _ => {}
                        }
                        draft.open_combo = None;
                    }
                }
            });
        let click_away = ui.input(|i| {
            i.pointer.primary_pressed()
                && i.pointer.interact_pos().is_some_and(|p| !pop_rect.contains(p) && !anchor.contains(p))
        });
        if click_away {
            draft.open_combo = None;
        }
    }

    if let Some(next_tab) = pending_tab {
        draft.tab = next_tab;
        ui.ctx().request_repaint();
    }
    if toggle_proxy {
        draft.proxy_enabled = !draft.proxy_enabled;
        ui.ctx().request_repaint();
    }

    if let Some((tip_pos, tip_text)) = hovered_tip {
        paint_instant_lv_tooltip(ui, tip_pos, window_rect, tip_text, cleartype_text);
    }

    if save {
        if let Some(d) = ui_state.modify_draft.take() {
            let _ = state.rename_project(&d.name);
            state.details.arrange_layers = d.arrange_layers;
            state.details.aspect_ratio = d.aspect_ratio;
            state.details.resolution = d.resolution;
            state.details.frame_rate = d.frame_rate.replace(" fps", "fps");
            state.details.proxy_enabled = d.proxy_enabled;
        }
        ui_state.modify_dialog_open = false;
    } else if close {
        ui_state.modify_draft = None;
        ui_state.modify_dialog_open = false;
    }
}

fn show_status_toast(
    ui: &egui::Ui,
    window_rect: Rect,
    ui_state: &mut EditorUiState,
    cleartype_text: &mut ClearTypeTextCache,
) {
    let now = ui.input(|i| i.time);
    let Some((ref msg, started)) = ui_state.status_toast else {
        return;
    };
    let elapsed = (now - started).max(0.0);
    if elapsed >= 2.4 {
        ui_state.status_toast = None;
        return;
    }
    ui.ctx().request_repaint();
    let toast_bg = Color32::from_rgb(0x32, 0x32, 0x37);
    let tw = cleartype_text.measure_width(ui, msg, 11.5, CtWeight::Medium, Color32::WHITE, toast_bg);
    let rect = Rect::from_center_size(
        Pos2::new(window_rect.center().x.round(), (window_rect.min.y + 56.0).round()),
        Vec2::new((tw + 26.0).round(), 28.0),
    );
    ui.painter().rect(
        rect,
        CornerRadius::same(6),
        toast_bg,
        Stroke::new(1.0, Color32::from_rgb(0x46, 0x46, 0x4E)),
        StrokeKind::Inside,
    );
    cleartype_text.paint_center_w(
        ui,
        rect.center().round(),
        msg,
        11.5,
        CtWeight::Medium,
        Color32::WHITE,
        toast_bg,
    );
}

/// Paints a crisp 7×4 upward (`expanded = true`) or downward (`expanded = false`) chevron.
fn paint_small_chevron(painter: &egui::Painter, center: Pos2, expanded: bool, color: Color32) {
    let stroke = Stroke::new(1.3, color);
    let pts = if expanded {
        vec![
            Pos2::new(center.x - 3.2, center.y + 1.5),
            Pos2::new(center.x, center.y - 1.7),
            Pos2::new(center.x + 3.2, center.y + 1.5),
        ]
    } else {
        vec![
            Pos2::new(center.x - 3.2, center.y - 1.5),
            Pos2::new(center.x, center.y + 1.7),
            Pos2::new(center.x + 3.2, center.y - 1.5),
        ]
    };
    painter.add(Shape::line(pts, stroke));
}

/// Interior geometry of the `38×38` timeline `Cover` tile (`MainTimeLineMainTrackInnerHeader.qml` L406-435):
/// `14×14` edit icon anchored at `topMargin: 5` and `"Cover"` (`OverlineRegular10`) at `bottomMargin: 5`.
#[derive(Debug, Clone, Copy)]
struct CoverInnerLayout {
    icon_rect: Rect,
    label_center: Pos2,
}

fn compute_cover_inner_layout(cover: Rect) -> CoverInnerLayout {
    let cx = cover.center().x.round();
    CoverInnerLayout {
        icon_rect: Rect::from_min_size(Pos2::new((cx - 7.0).round(), cover.min.y + 5.0), Vec2::splat(14.0)),
        // `OverlineRegular10` (`14px` line height) anchored at `bottomMargin: 5`:
        // `cover.max.y - 5.0 - 7.0 = cover.min.y + 26.0` (baseline at `cover.max.y - 9.0`).
        label_center: Pos2::new(cx, cover.max.y - 12.0),
    }
}

#[derive(Debug, Clone, Copy)]
struct MediaToolbarLayout {
    top_y: f32,
    left_x: f32,
    btn_h: f32,
    import_btn: Rect,
    record_btn: Rect,
    search_btn: Option<Rect>,
    sep_search: Option<Rect>,
    sep_ai_leading: Option<Rect>,
    view_btn: Option<Rect>,
    sep_view_sort: Option<Rect>,
    sort_btn: Option<Rect>,
    sep_sort_filter: Rect,
    filter_btn: Rect,
    blank_gap: Rect,
}

/// Computes exact CapCut 10.0 `LocalMediaImport.qml` populated toolbar rects for `content_rect`.
fn compute_media_toolbar_layout(content_rect: Rect) -> MediaToolbarLayout {
    let top_y = (content_rect.min.y + 12.0).round();
    let left_x = (content_rect.min.x + 12.0).round();
    let btn_h = 24.0;
    let sep_top = top_y + 8.0;
    let sep_rect = |slot_min_x: f32| -> Rect {
        Rect::from_min_size(Pos2::new((slot_min_x + 4.0).round(), sep_top), Vec2::new(1.0, 8.0))
    };

    let import_btn = Rect::from_min_size(Pos2::new(left_x, top_y), Vec2::new(72.0, btn_h));
    let record_btn = Rect::from_min_size(
        Pos2::new((import_btn.max.x + 8.0).round(), top_y),
        Vec2::new(64.0, btn_h),
    );

    // `rightFunctionBar` has `width: 130, rightMargin: 12` when wide enough; when `aiGroupButton` is
    // hidden its 6 visible `Row` items occupy 115px (`sep(9)+grid(24)+sep(9)+sort(32)+sep(9)+filter(32)`),
    // leaving 15px trailing space inside the 130px box. When narrower than 332px, drop the 15px pad.
    let filter_right = if content_rect.width() >= 332.0 {
        (content_rect.max.x - 12.0 - 15.0).round()
    } else {
        (content_rect.max.x - 12.0).round()
    };

    let filter_btn = Rect::from_min_size(
        Pos2::new(filter_right - 32.0, top_y),
        Vec2::new(32.0, btn_h),
    );
    let sep_sort_filter = sep_rect(filter_btn.min.x - 9.0);

    let sort_cand = Rect::from_min_size(
        Pos2::new(filter_btn.min.x - 9.0 - 32.0, top_y),
        Vec2::new(32.0, btn_h),
    );
    let sort_btn = (sort_cand.min.x >= record_btn.max.x + 2.0).then_some(sort_cand);

    let sep_vs_slot = sort_cand.min.x - 9.0;
    let sep_view_sort = sort_btn.map(|_| sep_rect(sep_vs_slot));

    let view_cand = Rect::from_min_size(
        Pos2::new(sep_vs_slot - 24.0, top_y),
        Vec2::new(24.0, btn_h),
    );
    let view_btn = (sort_btn.is_some() && view_cand.min.x >= record_btn.max.x + 2.0).then_some(view_cand);

    let right_bar_min_x = if content_rect.width() >= 332.0 {
        (view_cand.min.x - 9.0).round()
    } else {
        view_cand.min.x
    };
    let sep_ai_leading = (content_rect.width() >= 332.0 && view_btn.is_some())
        .then(|| sep_rect(right_bar_min_x));

    // `sep` (`width: 1`, `rightMargin: 2` left of `rightFunctionBar`) + `searchBtn` (`24×24`, `rightMargin: 2`).
    let sep_s_cand = Rect::from_min_size(
        Pos2::new((right_bar_min_x - 3.0).round(), sep_top),
        Vec2::new(1.0, 8.0),
    );
    let search_cand = Rect::from_min_size(
        Pos2::new((sep_s_cand.min.x - 2.0 - 24.0).round(), top_y),
        Vec2::new(24.0, btn_h),
    );
    let (search_btn, sep_search) = if view_btn.is_some() && search_cand.min.x >= record_btn.max.x + 2.0 {
        (Some(search_cand), Some(sep_s_cand))
    } else {
        (None, None)
    };

    let right_edge_x = search_btn
        .map(|r| r.min.x)
        .or_else(|| view_btn.map(|r| r.min.x))
        .or_else(|| sort_btn.map(|r| r.min.x))
        .unwrap_or(filter_btn.min.x);
    let blank_gap = if right_edge_x - 2.0 > record_btn.max.x + 2.0 {
        Rect::from_min_max(
            Pos2::new(record_btn.max.x + 2.0, content_rect.min.y),
            Pos2::new(right_edge_x - 2.0, top_y + btn_h + 4.0),
        )
    } else {
        Rect::NOTHING
    };

    MediaToolbarLayout {
        top_y,
        left_x,
        btn_h,
        import_btn,
        record_btn,
        search_btn,
        sep_search,
        sep_ai_leading,
        view_btn,
        sep_view_sort,
        sort_btn,
        sep_sort_filter,
        filter_btn,
        blank_gap,
    }
}

/// Computes unfeathered axis-aligned quads and diagonal arc segments for a dashed rounded rectangle
/// (`QUIShapeRectangle` `ShapePath.DashLine`).
fn collect_dashed_rounded_rect_primitives(
    rect: Rect,
    radius: f32,
    stroke_w: f32,
    dash_len: f32,
    gap_len: f32,
) -> (Vec<Rect>, Vec<[Pos2; 2]>) {
    let r = radius.min(rect.width() * 0.5).min(rect.height() * 0.5);
    let mut poly: Vec<Pos2> = Vec::with_capacity(48);
    let corners = [
        (Pos2::new(rect.max.x - r, rect.min.y + r), -std::f32::consts::FRAC_PI_2, 0.0),
        (Pos2::new(rect.max.x - r, rect.max.y - r), 0.0, std::f32::consts::FRAC_PI_2),
        (Pos2::new(rect.min.x + r, rect.max.y - r), std::f32::consts::FRAC_PI_2, std::f32::consts::PI),
        (Pos2::new(rect.min.x + r, rect.min.y + r), std::f32::consts::PI, 1.5 * std::f32::consts::PI),
    ];
    for (center, a0, a1) in corners {
        for s in 0..=4 {
            let a = a0 + (a1 - a0) * (s as f32 / 4.0);
            poly.push(Pos2::new(center.x + r * a.cos(), center.y + r * a.sin()));
        }
    }
    if let Some(&first) = poly.first() {
        poly.push(first);
    }

    let pattern = dash_len + gap_len;
    let half_w = stroke_w * 0.5;
    let crisp_axis_quads = stroke_w <= 1.25;
    let mut quads = Vec::new();
    let mut segments = Vec::new();
    let mut dist = 0.0_f32;
    for seg in poly.windows(2) {
        let a = seg[0];
        let b = seg[1];
        let seg_len = a.distance(b);
        if seg_len < 0.01 {
            continue;
        }
        let is_horiz = (a.y - b.y).abs() < 0.01;
        let is_vert = (a.x - b.x).abs() < 0.01;
        let dir = (b - a) / seg_len;
        let mut cursor = 0.0_f32;
        while cursor < seg_len {
            let phase = dist % pattern;
            let in_dash = phase < dash_len;
            let rem_phase = if in_dash { dash_len - phase } else { pattern - phase };
            let step = rem_phase.min(seg_len - cursor);
            if in_dash && step > 0.2 {
                let p0 = a + dir * cursor;
                let p1 = a + dir * (cursor + step);
                if crisp_axis_quads && (is_horiz || is_vert) {
                    let q = if is_horiz {
                        Rect::from_min_max(
                            Pos2::new(p0.x.min(p1.x), p0.y - half_w),
                            Pos2::new(p0.x.max(p1.x), p0.y + half_w),
                        )
                    } else {
                        Rect::from_min_max(
                            Pos2::new(p0.x - half_w, p0.y.min(p1.y)),
                            Pos2::new(p0.x + half_w, p0.y.max(p1.y)),
                        )
                    };
                    quads.push(q);
                } else {
                    segments.push([p0, p1]);
                }
            }
            cursor += step;
            dist += step;
        }
    }
    (quads, segments)
}

/// Paints a clean dashed rounded rectangle matching Qt `QUIShapeRectangle` `ShapePath.DashLine`.
fn paint_dashed_rounded_rect(
    painter: &egui::Painter,
    rect: Rect,
    radius: f32,
    stroke_w: f32,
    color: Color32,
    dash_len: f32,
    gap_len: f32,
) {
    let (quads, segments) =
        collect_dashed_rounded_rect_primitives(rect, radius, stroke_w, dash_len, gap_len);
    if !quads.is_empty() {
        let mut mesh = egui::Mesh::default();
        for q in quads {
            push_crisp_quad(&mut mesh, q, color);
        }
        painter.add(egui::Shape::mesh(mesh));
    }
    if !segments.is_empty() {
        let stroke = Stroke::new(stroke_w, color);
        for seg in segments {
            painter.line_segment(seg, stroke);
        }
    }
}

/// Greedy path/word wrapper so long Windows paths cleanly wrap across 2+ lines inside `Details`.
fn wrap_text_lines(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    text: &str,
    pixel_size: f32,
    max_width: f32,
    fg: Color32,
    bg: Color32,
) -> Vec<String> {
    if cleartype_text.measure_width(ui, text, pixel_size, CtWeight::Regular, fg, bg) <= max_width {
        return vec![text.to_owned()];
    }
    let mut lines = Vec::new();
    let mut cur = String::new();
    for ch in text.chars() {
        let mut candidate = cur.clone();
        candidate.push(ch);
        if !cur.is_empty()
            && cleartype_text.measure_width(ui, &candidate, pixel_size, CtWeight::Regular, fg, bg)
                > max_width
        {
            // Prefer breaking right after `/` when possible for clean path wrapping.
            if let Some(slash_idx) = cur.rfind('/') {
                if slash_idx > 4 && slash_idx + 1 < cur.len() {
                    let head = cur[..=slash_idx].to_owned();
                    let tail = cur[slash_idx + 1..].to_owned();
                    lines.push(head);
                    cur = tail;
                    cur.push(ch);
                    continue;
                }
            }
            lines.push(std::mem::take(&mut cur));
        }
        cur.push(ch);
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn portrait_preview_layout_matches_capcut_panel_topology() {
        let grid = Rect::from_min_size(Pos2::new(8.0, 36.0), Vec2::new(1252.0, 606.0));
        let state = EditorWorkspaceState::new_project("1211", "C:/Drafts");
        let rects = compute_panel_rects(grid, &state);

        // Player spans full grid height on the right.
        assert!((rects.player.min.y - grid.min.y).abs() < 1.0);
        assert!((rects.player.max.y - grid.max.y).abs() < 1.0);
        assert!((rects.player.max.x - grid.max.x).abs() < 1.0);

        // Media & Details sit side-by-side in the top-left row with exact 6px gap.
        assert!((rects.media.min.y - rects.details.min.y).abs() < 1.0);
        assert!((rects.media.max.y - rects.details.max.y).abs() < 1.0);
        assert!((rects.details.min.x - rects.media.max.x - EditorLayoutMetrics::PANEL_GAP).abs() < 1.0);

        // Timeline spans full width under Media + Details and stops left of Player.
        assert!((rects.timeline.min.x - rects.media.min.x).abs() < 1.0);
        assert!((rects.timeline.max.x - rects.details.max.x).abs() < 1.0);
        assert!((rects.timeline.min.y - rects.media.max.y - EditorLayoutMetrics::PANEL_GAP).abs() < 1.0);
        assert!((rects.timeline.max.y - grid.max.y).abs() < 1.0);

        // Exact CapCut 10.0 1268x650 initial proportions (`DockWidgetFrame.qml` 7px gap):
        // Media 470px (shows 9 tabs through Adjustm + >), Details 368px, Player 400px,
        // top panel row 325px, Timeline 845×274px.
        assert_eq!(EditorLayoutMetrics::PANEL_GAP, 7.0);
        assert_eq!(rects.media.width(), 470.0);
        assert_eq!(rects.details.width(), 368.0);
        assert_eq!(rects.player.width(), 400.0);
        assert_eq!(rects.media.height(), 325.0);
        assert_eq!(rects.timeline.width(), 845.0);
        assert_eq!(rects.timeline.height(), 274.0);
    }

    #[test]
    fn default_media_and_attributes_layouts_match_capcut_schematics() {
        let grid = Rect::from_min_size(Pos2::new(8.0, 36.0), Vec2::new(1252.0, 606.0));
        let mut state = EditorWorkspaceState::new_project("1211", "C:/Drafts");

        // Default (`layout_default.svg`): Media | Player | Details over full-width Timeline.
        state.layout_mode = EditorLayoutMode::Default;
        let r_def = compute_panel_rects(grid, &state);
        assert!(r_def.media.max.x < r_def.player.min.x);
        assert!(r_def.player.max.x < r_def.details.min.x);
        assert!((r_def.timeline.min.x - grid.min.x).abs() < 1.0);
        assert!((r_def.timeline.max.x - grid.max.x).abs() < 1.0);

        // Media (`layout_media.svg`): full-height Left Media; Player | Details top-right; Timeline bottom-right.
        state.layout_mode = EditorLayoutMode::Media;
        let r_med = compute_panel_rects(grid, &state);
        assert!((r_med.media.min.y - grid.min.y).abs() < 1.0);
        assert!((r_med.media.max.y - grid.max.y).abs() < 1.0);
        assert!(r_med.media.max.x < r_med.timeline.min.x);

        // Attributes (`layout_adjustment.svg`): full-height Right Details; Media | Player top-left; Timeline bottom-left.
        state.layout_mode = EditorLayoutMode::Attributes;
        let r_att = compute_panel_rects(grid, &state);
        assert!((r_att.details.min.y - grid.min.y).abs() < 1.0);
        assert!((r_att.details.max.y - grid.max.y).abs() < 1.0);
        assert!(r_att.timeline.max.x < r_att.details.min.x);

        // Reset restores defaults cleanly.
        state.left_column_ratio = 0.55;
        state.reset_current_layout();
        assert!((state.left_column_ratio - 0.6787).abs() < 1e-5);
        assert!((state.media_details_ratio - 0.5609).abs() < 1e-5);
        assert!((state.top_timeline_ratio - 0.5426).abs() < 1e-5);
    }

    #[test]
    fn timeline_right_toolbar_layout_matches_capcut_qml_metrics() {
        // Default 1268×650 Vertical layout Timeline toolbar (~848×32): slider hidden, total 330px, rightMargin 4px.
        let narrow_tb = Rect::from_min_size(Pos2::new(8.0, 380.0), Vec2::new(848.0, 32.0));
        let layout = compute_timeline_right_toolbar_layout(narrow_tb);
        assert!(layout.zoom_slider.is_none());
        assert_eq!(layout.zoom_in.max.x - layout.voiceover.min.x, 330.0);
        assert_eq!(layout.zoom_in.max.x, narrow_tb.max.x - 4.0);

        // Exact 12px uniform spacing (`MainTimeLineToolBar.qml` `toolRightButtons.spacing: 12`).
        assert_eq!(layout.sep_left.min.x - layout.voiceover.max.x, 12.0);
        assert_eq!(layout.magnet.min.x - layout.sep_left.max.x, 12.0);
        assert_eq!(layout.snapping.min.x - layout.magnet.max.x, 12.0);
        assert_eq!(layout.linkage_main.min.x - layout.snapping.max.x, 12.0);
        assert_eq!(layout.linkage_arrow.min.x - layout.linkage_main.max.x, 1.0);
        assert_eq!(layout.linkage_arrow.width(), 13.0);
        assert_eq!(layout.preview_main.min.x - layout.linkage_arrow.max.x, 12.0);
        assert_eq!(layout.preview_arrow.min.x - layout.preview_main.max.x, 1.0);
        assert_eq!(layout.sep_right.min.x - layout.preview_arrow.max.x, 12.0);
        assert_eq!(layout.zoom_fit.min.x - layout.sep_right.max.x, 12.0);
        assert_eq!(layout.zoom_out.min.x - layout.zoom_fit.max.x, 12.0);
        assert_eq!(layout.zoom_in.min.x - layout.zoom_out.max.x, 12.0);

        // Both vertical dividers are top-anchored (`y = tb.min.y`, `1×16`).
        assert_eq!(layout.sep_left.min.y, narrow_tb.min.y);
        assert_eq!(layout.sep_left.height(), 16.0);
        assert_eq!(layout.sep_right.min.y, narrow_tb.min.y);
        assert_eq!(layout.sep_right.height(), 16.0);

        // Wide Timeline toolbar (>= 944px, e.g. Default layout): 96px `VESlider` appears cleanly.
        let wide_tb = Rect::from_min_size(Pos2::new(8.0, 380.0), Vec2::new(1252.0, 32.0));
        let wide = compute_timeline_right_toolbar_layout(wide_tb);
        let slider = wide.zoom_slider.expect("zoom slider visible on wide timeline");
        assert_eq!(wide.zoom_in.max.x - wide.voiceover.min.x, 438.0);
        assert_eq!(slider.width(), 96.0);
        assert_eq!(slider.min.x - wide.zoom_out.max.x, 12.0);
        assert_eq!(wide.zoom_in.min.x - slider.max.x, 12.0);
    }

    #[test]
    fn timeline_left_toolbar_layout_and_scroll_match_capcut_qml() {
        // Default 1268×650 Vertical layout Timeline toolbar (`848×32`):
        // header spacing 4/8/44/8, scrollable 9 unselected items at 12px spacing (`312px`), `<`/`>` switch pill visible.
        let tb = Rect::from_min_size(Pos2::new(8.0, 380.0), Vec2::new(848.0, 32.0));
        let right_tb = compute_timeline_right_toolbar_layout(tb);
        let empty_items = build_timeline_left_items(None);
        assert_eq!(empty_items.len(), 9);
        let left_0 = compute_timeline_left_toolbar_layout(tb, right_tb.voiceover.min.x, &empty_items, 0.0);

        assert_eq!(left_0.content_width, 312.0);
        assert_eq!(left_0.add_btn.min.x, tb.min.x + 4.0);
        assert_eq!(left_0.sep_1.min.x - left_0.add_btn.max.x, 8.0);
        assert_eq!(left_0.select_combo.min.x - left_0.sep_1.max.x, 8.0);
        assert_eq!(left_0.select_combo.width(), 44.0);
        assert_eq!(left_0.sep_2.min.x - left_0.select_combo.max.x, 8.0);
        assert_eq!(left_0.viewport.min.x - left_0.sep_2.max.x, 8.0);
        assert_eq!(left_0.item_rects[0].min.x - left_0.viewport.min.x, 8.0);
        for i in 0..8 {
            assert_eq!(left_0.item_rects[i + 1].min.x - left_0.item_rects[i].max.x, 12.0);
        }
        let sw = left_0.switch_btn.expect("overflow switch pill visible at 848px width");
        assert_eq!(sw.width(), 32.0);
        // First 7 items (Undo..Add marker) sit inside viewport; items 8-9 (AI extend, AI edit) overflow.
        assert!(left_0.item_rects[6].max.x <= left_0.viewport.max.x);
        assert!(left_0.item_rects[8].max.x > left_0.viewport.max.x);

        // After clicking `<`, `contentX` jumps to `max_scroll` (`contentWidth - viewport.width`).
        let left_1 = compute_timeline_left_toolbar_layout(
            tb,
            right_tb.voiceover.min.x,
            &empty_items,
            left_0.max_scroll,
        );
        assert!(left_1.item_rects[0].max.x <= left_1.viewport.min.x);
        assert!(left_1.item_rects[8].min.x >= left_1.viewport.min.x);

        // Wide Timeline (`Default` layout `1252px`): all 9 unselected tools fit with no `<` switch pill needed.
        let wide_tb = Rect::from_min_size(Pos2::new(8.0, 380.0), Vec2::new(1252.0, 32.0));
        let wide_right = compute_timeline_right_toolbar_layout(wide_tb);
        let wide_left = compute_timeline_left_toolbar_layout(wide_tb, wide_right.voiceover.min.x, &empty_items, 0.0);
        assert!(wide_left.switch_btn.is_none());
        assert!(wide_left.item_rects[8].max.x <= wide_left.viewport.max.x);
    }

    #[test]
    fn timeline_left_toolbar_capcut_10_selection_modes_scroll_and_popups_match_rea() {
        use TimelineLeftItem as I;
        // Exact 4 CapCut 10.0.0.4298 `MainTimeLineToolBarViewModel::updateLeftButtonList` lists.
        let none_list = build_timeline_left_items(None);
        let video_list = build_timeline_left_items(Some(MediaAssetKind::Video));
        let photo_list = build_timeline_left_items(Some(MediaAssetKind::Photo));
        let audio_list = build_timeline_left_items(Some(MediaAssetKind::Audio));
        assert_eq!(none_list.len(), 9);
        assert_eq!(video_list.len(), 18);
        assert_eq!(photo_list.len(), 16);
        assert_eq!(audio_list.len(), 12);
        assert_eq!(video_list[7], I::Crop);
        assert_eq!(video_list[8], I::MoreActions);
        assert_eq!(video_list[9], I::Separator);
        assert_eq!(video_list[10], I::AiExtend);
        assert_eq!(video_list[17], I::EnhanceAudio);
        assert_eq!(photo_list[8], I::Mirror);
        assert_eq!(photo_list[9], I::Rotate);
        assert_eq!(photo_list[13], I::EnhanceQuality);
        assert_eq!(audio_list[7], I::AutoMarkBeats);
        assert_eq!(audio_list[11], I::VocalIsolation);

        // Exact pixel verification at 1268×650 (`tb = 848×32`, `viewport.width = 256px`) for Video selected:
        let tb = Rect::from_min_size(Pos2::new(8.0, 380.0), Vec2::new(848.0, 32.0));
        let right_tb = compute_timeline_right_toolbar_layout(tb);
        let v0 = compute_timeline_left_toolbar_layout(tb, right_tb.voiceover.min.x, &video_list, 0.0);
        assert_eq!(v0.content_width, 613.0);
        assert_eq!(v0.viewport.width(), 256.0);
        assert_eq!(v0.max_scroll, 357.0);
        // Page 1 (`scroll_x = 0`): `Undo..Marker` (`0..=6`) fully visible, `Crop` (`7`) cleanly outside viewport!
        assert!(v0.item_rects[6].max.x <= v0.viewport.max.x);
        assert!(v0.item_rects[7].min.x >= v0.viewport.max.x);

        // Page 2 (`scroll_x = 357` after clicking `<`): matches CapCut 10.0 screenshot (`shot2`):
        // `AiExtend` (`10`) partially clipped on the left, `AiEdit..ExtractAudio` (`11..=16`) fully visible,
        // and `EnhanceAudio` (`17`) right-edge clipped by exact 8px (`leftMargin` offset)!
        let v1 = compute_timeline_left_toolbar_layout(tb, right_tb.voiceover.min.x, &video_list, v0.max_scroll);
        assert!(v1.item_rects[10].min.x < v1.viewport.min.x && v1.item_rects[10].max.x > v1.viewport.min.x);
        for idx in 11..=16 {
            assert!(v1.item_rects[idx].min.x >= v1.viewport.min.x);
            assert!(v1.item_rects[idx].max.x <= v1.viewport.max.x);
        }
        assert!(v1.item_rects[17].min.x < v1.viewport.max.x);
        assert_eq!(v1.item_rects[17].max.x - v1.viewport.max.x, 8.0);

        // Rich popups match `MainTimelineToolbarPopup.qml`.
        assert!(I::MoreActions.has_rich_popup());
        assert!(I::EnhanceVisuals.has_rich_popup());
        assert!(I::ExtractAudio.has_rich_popup());
        assert!(I::EnhanceAudio.has_rich_popup());
        assert!(I::AutoMarkBeats.has_rich_popup());
        assert!(!I::Undo.has_rich_popup());
        assert!(!I::Split.has_rich_popup());
        assert!(!I::Marker.has_rich_popup());
    }

    #[test]
    fn timeline_canvas_layout_matches_capcut_qml_and_rea() {
        let panel = Rect::from_min_size(Pos2::new(8.0, 368.0), Vec2::new(848.0, 274.0));
        let tb = Rect::from_min_size(panel.min, Vec2::new(panel.width(), 32.0));
        let c = compute_timeline_canvas_layout(panel, tb, 0.0, false);

        // `timeLineHeader` (`foldWidth = 28px`) 1px divider starts below 27px ruler band and reaches panel bottom.
        assert_eq!(c.header_divider.min.x, panel.min.x + 27.0);
        assert_eq!(c.header_divider.width(), 1.0);
        assert_eq!(c.header_divider.min.y, tb.max.y + 27.0);
        assert_eq!(c.header_divider.max.y, panel.max.y);

        // Empty dropzone (`timeLinePlaceHolder`): `left = +78px`, `height = 70px`, `32×32` icon at `leftMargin: 16`.
        assert_eq!(c.drop_rect.min.x, panel.min.x + 78.0);
        assert_eq!(c.drop_rect.height(), 70.0);
        assert_eq!(c.placeholder_icon.width(), 32.0);
        assert_eq!(c.placeholder_icon.min.x, c.drop_rect.min.x + 16.0);

        // Playhead handle (`14×14`) flush under toolbar hairline; 2px stem sits on dropzone left edge and stops above scrollbar.
        assert_eq!(c.playhead_head.min.y, tb.max.y);
        assert_eq!(c.playhead_head.width(), 14.0);
        assert_eq!(c.playhead_stem.width(), 2.0);
        assert_eq!(c.playhead_stem.center().x, c.drop_rect.min.x);
        assert_eq!(c.playhead_stem.min.y, c.playhead_head.max.y);
        assert!(c.playhead_stem.max.y < c.scrollbar_rect.min.y);

        // Bottom horizontal scrollbar (`6px` tall pill) begins right after `header_divider` (`+3px`).
        assert_eq!(c.scrollbar_rect.min.x, c.header_divider.min.x + 3.0);
        assert_eq!(c.scrollbar_rect.height(), 6.0);
        assert_eq!(c.scrollbar_rect.max.y, panel.max.y - 2.0);

        // Folded `timeLineHeader` collapses to 6px slim edge and shifts dropzone & scrollbar left cleanly.
        let folded = compute_timeline_canvas_layout(panel, tb, 0.0, true);
        assert_eq!(folded.header_divider.min.x, panel.min.x + 5.0);
        assert_eq!(folded.drop_rect.min.x, panel.min.x + 56.0);
        assert_eq!(folded.scrollbar_rect.min.x, folded.header_divider.min.x + 3.0);
    }

    #[test]
    fn media_deselect_zones_match_capcut_rea_rules() {
        let state = EditorWorkspaceState::new_project("1211", "C:/Projects");
        let grid = Rect::from_min_max(Pos2::new(8.0, 36.0), Pos2::new(1260.0, 642.0));
        let rects = compute_panel_rects(grid, &state);
        let media_grid = Rect::from_min_max(
            Pos2::new(rects.media.min.x + 120.0, rects.media.min.y + 92.0),
            Pos2::new(rects.media.max.x, rects.media.max.y - 41.0),
        );
        let toolbar_gap = Rect::from_min_max(
            Pos2::new(rects.media.min.x + 278.0, rects.media.min.y + 42.0),
            Pos2::new(rects.media.min.x + 332.0, rects.media.min.y + 70.0),
        );

        // Zones that MUST deselect in CapCut 9.9 REA:
        // 1. Empty Media grid space (left or right click).
        let blank_media_pt = Pos2::new(media_grid.max.x - 40.0, media_grid.center().y);
        assert!(classify_media_deselect_click(blank_media_pt, true, false, media_grid, toolbar_gap, rects.timeline, false, false));
        assert!(classify_media_deselect_click(blank_media_pt, false, true, media_grid, toolbar_gap, rects.timeline, false, false));
        // 2. Empty Media toolbar gap between [Record] and [Search].
        assert!(classify_media_deselect_click(toolbar_gap.center(), true, false, media_grid, toolbar_gap, rects.timeline, false, false));
        // 3. Clicking Timeline panel (toolbar or canvas).
        assert!(classify_media_deselect_click(rects.timeline.center(), true, false, media_grid, toolbar_gap, rects.timeline, false, false));

        // Zones that MUST KEEP selection in CapCut 9.9 REA:
        // 1. Details panel (Project Config / Modify / blank area).
        assert!(!classify_media_deselect_click(rects.details.center(), true, false, media_grid, toolbar_gap, rects.timeline, false, false));
        // 2. Player panel (preview video / Play button / transport bar).
        assert!(!classify_media_deselect_click(rects.player.center(), true, false, media_grid, toolbar_gap, rects.timeline, false, false));
        // 3. Top Title Bar.
        assert!(!classify_media_deselect_click(Pos2::new(600.0, 18.0), true, false, media_grid, toolbar_gap, rects.timeline, false, false));
        // 4. AI clipper footer bar below Media grid.
        let clipper_pt = Pos2::new(media_grid.center().x, rects.media.max.y - 20.0);
        assert!(!classify_media_deselect_click(clipper_pt, true, false, media_grid, toolbar_gap, rects.timeline, false, false));
        // 5. Clicking on a Media card or its outside trim handles.
        assert!(!classify_media_deselect_click(blank_media_pt, true, false, media_grid, toolbar_gap, rects.timeline, true, false));
        // 6. Clicking an open floating popup overlapping the Media grid or Timeline.
        assert!(!classify_media_deselect_click(blank_media_pt, true, false, media_grid, toolbar_gap, rects.timeline, false, true));
        assert!(!classify_media_deselect_click(rects.timeline.center(), true, false, media_grid, toolbar_gap, rects.timeline, false, true));
    }

    #[test]
    fn player_frame_rect_snaps_to_exact_physical_pixels() {
        let canvas = Rect::from_min_size(Pos2::new(867.0, 79.0), Vec2::new(385.0, 520.0));
        for ppp in [1.0_f32, 1.25, 1.5, 2.0] {
            let (rect, (w_px, h_px)) = compute_player_frame_rect(canvas, 576.0, 1080.0, ppp);
            assert_eq!(w_px % 2, 0);
            assert_eq!(h_px % 2, 0);
            assert!(((rect.min.x * ppp) - (rect.min.x * ppp).round()).abs() < 1e-3);
            assert!(((rect.min.y * ppp) - (rect.min.y * ppp).round()).abs() < 1e-3);
            assert!(((rect.width() * ppp) - (w_px as f32)).abs() < 1e-3);
            assert!(((rect.height() * ppp) - (h_px as f32)).abs() < 1e-3);
        }
    }

    #[test]
    fn media_card_click_autoplay_and_seek_match_capcut_rea() {
        let thumb = Rect::from_min_size(Pos2::new(100.0, 100.0), Vec2::new(120.0, 80.0));
        let click_mid = Some(Pos2::new(160.0, 140.0)); // 50% across thumbnail

        // 1. Clicking an UNSELECTED video card anywhere (even at 50% X) MUST start from 0.0 and auto-play
        //    (`MediaInfoViewModel::checkPreviewClicked` early-returns when !isSelected; `clicked` -> `vtable[0x288]`).
        assert_eq!(
            resolve_media_card_interaction(false, false, false, 14.0, 0.0, 1.0, thumb, click_mid, true, false, false),
            Some(MediaCardClickOutcome::SelectAndAutoPlay { target_secs: 0.0, auto_play: true })
        );
        // With rough-cut trim [0.25, 0.75], clicking unselected starts from in_secs (3.5s) and auto-plays.
        assert_eq!(
            resolve_media_card_interaction(false, false, false, 14.0, 0.25, 0.75, thumb, click_mid, true, false, false),
            Some(MediaCardClickOutcome::SelectAndAutoPlay { target_secs: 3.5, auto_play: true })
        );
        // Clicking an unselected photo selects at 0.0 without auto-play.
        assert_eq!(
            resolve_media_card_interaction(false, false, true, 0.0, 0.0, 1.0, thumb, click_mid, true, false, false),
            Some(MediaCardClickOutcome::SelectAndAutoPlay { target_secs: 0.0, auto_play: false })
        );
        // Dragging an unselected card does NOT trigger seek-scrub.
        assert_eq!(
            resolve_media_card_interaction(false, false, false, 14.0, 0.0, 1.0, thumb, click_mid, false, true, false),
            None
        );

        // 2. Clicking an ALREADY-SELECTED video card inside thumbnail seeks to clicked X and preserves playing state.
        assert_eq!(
            resolve_media_card_interaction(true, true, false, 14.0, 0.0, 1.0, thumb, click_mid, true, false, false),
            Some(MediaCardClickOutcome::SeekSelected { target_secs: 7.0, reset_trim: false, keep_playing: true })
        );
        assert_eq!(
            resolve_media_card_interaction(true, false, false, 14.0, 0.0, 1.0, thumb, click_mid, true, false, false),
            Some(MediaCardClickOutcome::SeekSelected { target_secs: 7.0, reset_trim: false, keep_playing: false })
        );
        // Clicking outside rough-cut range on an already-selected card resets trim (`checkInRoughCut` `0x182040cb0`).
        let click_outside_trim = Some(Pos2::new(115.0, 140.0)); // 12.5% < 25% in_ratio -> exact 1.75s
        assert_eq!(
            resolve_media_card_interaction(true, true, false, 14.0, 0.25, 0.75, thumb, click_outside_trim, true, false, false),
            Some(MediaCardClickOutcome::SeekSelected { target_secs: 1.75, reset_trim: true, keep_playing: true })
        );
        // Clicking filename below thumbnail on already-selected card does not jump playhead.
        let click_label = Some(Pos2::new(140.0, 190.0));
        assert_eq!(
            resolve_media_card_interaction(true, true, false, 14.0, 0.0, 1.0, thumb, click_label, true, false, false),
            None
        );

        // 3. `playLine` visibility: hidden when paused at 0.0, immediately visible at left edge when auto-playing at 0.0,
        //    and hidden during rough-cut handle dragging (`ResourceInfoView.qml` L62).
        assert_eq!(compute_media_playline_x(thumb, 0.0, false, false), None);
        assert_eq!(compute_media_playline_x(thumb, 0.0, true, false), Some(thumb.min.x + 2.0));
        assert_eq!(compute_media_playline_x(thumb, 0.5, false, false), Some(thumb.min.x + 60.0));
        assert_eq!(compute_media_playline_x(thumb, 0.5, true, true), None);

        // 4. Hover `+` (`importBtn`, `ResourceInfoView.qml` L552-574): `18×18` anchored `rightMargin: 4, bottomMargin: 4`.
        let btn = compute_media_add_btn_rect(thumb, thumb, true);
        assert_eq!(btn.size(), Vec2::splat(18.0));
        assert_eq!(btn.max.x, thumb.max.x - 4.0);
        assert_eq!(btn.max.y, thumb.max.y - 4.0);
    }

    #[test]
    fn populated_timeline_drag_layout_and_transform_match_capcut_rea() {
        // 1. Default zoom (`0.35`) is exact `16.0 px/s` (`00:10` every 160px; `13.77s` clip = 220px).
        let px_per_sec = timeline_px_per_sec(0.35);
        assert!((px_per_sec - 16.0).abs() < 1e-4);
        assert_eq!((13.77_f32 * px_per_sec).round(), 220.0);

        // 2. Populated/drag-over `timeLineHeader` expands to `124px` (`header_divider` at `panel.min.x + 123`),
        //    folds cleanly to `28px` (`panel.min.x + 27`, `MainTimeLine.qml` `foldWidth`), `Cover` is `38×38`
        //    at `rightMargin: 8` left of `00:00`, and track height modes produce `50` / `74` / `102px` lanes.
        let panel = Rect::from_min_size(Pos2::new(8.0, 368.0), Vec2::new(848.0, 274.0));
        let tb = Rect::from_min_size(panel.min, Vec2::new(panel.width(), 32.0));
        let exp = compute_timeline_canvas_layout_ex(panel, tb, 0.0, false, true);
        assert_eq!(exp.header_divider.min.x, panel.min.x + 123.0);
        assert_eq!(exp.playhead_min_x, panel.min.x + 174.0);
        let folded_pop = compute_timeline_canvas_layout_ex(panel, tb, 0.0, true, true);
        assert_eq!(folded_pop.header_divider.min.x, panel.min.x + 27.0);
        assert_eq!(folded_pop.playhead_min_x, panel.min.x + 78.0);
        let main = compute_main_track_layout(panel, &exp, TrackHeightMode::Default.clip_height_px(), 0.0);
        assert_eq!(main.lane.height(), 74.0);
        assert_eq!(main.cover.size(), Vec2::splat(38.0));
        assert_eq!(main.cover.min.x - exp.header_divider.max.x, 4.0);
        assert_eq!(exp.playhead_min_x - main.cover.max.x, 8.0);
        assert_eq!(main.cover.min.y - main.lane.min.y, TIMELINE_CLIP_HEAD_H);
        assert_eq!(main.lane.max.y - main.cover.max.y, TIMELINE_CLIP_HEAD_H);
        let main_folded = compute_main_track_layout(panel, &folded_pop, TrackHeightMode::Default.clip_height_px(), 0.0);
        assert_eq!(main_folded.cover.size(), Vec2::splat(38.0));
        assert_eq!(main_folded.cover.min.x - folded_pop.header_divider.max.x, 4.0);
        assert_eq!(folded_pop.playhead_min_x - main_folded.cover.max.x, 8.0);
        assert_eq!(
            compute_main_track_layout(panel, &exp, TrackHeightMode::Short.clip_height_px(), 0.0).lane.height(),
            50.0
        );
        assert_eq!(
            compute_main_track_layout(panel, &exp, TrackHeightMode::Tall.clip_height_px(), 0.0).lane.height(),
            102.0
        );
        assert_eq!(AudioWaveformSize::Pct30.waveform_height_px(74.0, TIMELINE_CLIP_HEAD_H), 16.0);
        assert_eq!(AudioWaveformSize::Pct60.waveform_height_px(74.0, TIMELINE_CLIP_HEAD_H), 34.0);
        assert_eq!(AudioWaveformSize::Pct100.waveform_height_px(74.0, TIMELINE_CLIP_HEAD_H), 56.0);

        // 3. Drag-out threshold (`VEDataItem.qml` `LongPressMouseArea` + Qt DnD) starts after `6px`
        //    movement for both unselected and already-selected cards (even inside card bounds),
        //    and places the `70×70` floating cover so the `[+]` badge clears the bottom cyan edge by 1px.
        let candidate = MediaDragCandidate {
            media_id: 1,
            press_pos: Pos2::new(150.0, 140.0),
        };
        assert!(!should_start_media_drag(&candidate, Pos2::new(153.0, 140.0)));
        assert!(should_start_media_drag(&candidate, Pos2::new(157.0, 140.0)));
        let preview = compute_media_drag_preview_rect(Pos2::new(64.0, 119.0));
        assert_eq!(preview, Rect::from_min_size(Pos2::new(49.0, 68.0), Vec2::splat(70.0)));

        // 4. `apply_video_transform_rect` maps scale & position accurately around viewport center.
        let base = Rect::from_min_size(Pos2::new(900.0, 100.0), Vec2::new(288.0, 540.0));
        let mut tf = VideoTransform::default();
        assert_eq!(apply_video_transform_rect(base, 576.0, &tf), base);
        tf.scale_x = 50.0;
        tf.pos_x = 100.0;
        tf.pos_y = 40.0;
        let out = apply_video_transform_rect(base, 576.0, &tf);
        assert!((out.width() - 144.0).abs() < 1e-3);
        assert!((out.height() - 270.0).abs() < 1e-3);
        assert!((out.center().x - (base.center().x + 50.0)).abs() < 1e-3);
        assert!((out.center().y - (base.center().y - 20.0)).abs() < 1e-3);

        // 5. `VECTimelineCursor::paint` (`0x1829ca774–0x1829ca8cb`) stem spans exact 2 physical pixels
        //    at `alpha = 120`, and `resolve_playhead_scrub_step` toggles solid-white pressed state cleanly
        //    on cap, stem, or ruler press (both primary and secondary buttons) without dropping across clips.
        for ppp in [1.0_f32, 1.25, 1.5, 2.0] {
            let stem = compute_playhead_stem_rect(200.0, 414.0, 628.0, ppp);
            assert!(((stem.width() * ppp) - 2.0).abs() < 1e-3);
            assert!((stem.center().x - 200.0).abs() < 1e-3);
        }
        assert_eq!(PLAYHEAD_STEM_COLOR, Color32::from_rgba_unmultiplied(0xFF, 0xFF, 0xFF, 120));

        // Pressing on cap (stationary) turns solid-white immediately without jittering X.
        let s1 = resolve_playhead_scrub_step(false, None, true, true, Some(200.0), true, false, true, false);
        assert_eq!(s1, PlayheadScrubStep { scrubbing: true, last_x: Some(200.0), seek_to_x: None });
        // Dragging horizontally while held continues scrubbing even when pointer leaves cap/stem (e.g. over clip).
        let s2 = resolve_playhead_scrub_step(s1.scrubbing, s1.last_x, false, true, Some(240.0), false, false, false, false);
        assert_eq!(s2, PlayheadScrubStep { scrubbing: true, last_x: Some(240.0), seek_to_x: Some(240.0) });
        // Releasing mouse immediately returns cap to hollow white.
        let s3 = resolve_playhead_scrub_step(s2.scrubbing, s2.last_x, false, false, Some(240.0), false, false, false, false);
        assert_eq!(s3, PlayheadScrubStep { scrubbing: false, last_x: None, seek_to_x: None });
        // Pressing on ruler away from cap immediately jumps playhead AND enters solid-white pressed state.
        let s4 = resolve_playhead_scrub_step(false, None, true, true, Some(310.0), false, false, true, false);
        assert_eq!(s4, PlayheadScrubStep { scrubbing: true, last_x: Some(310.0), seek_to_x: Some(310.0) });
    }

    #[test]
    fn rapid_scrub_then_immediate_play_transitions_cleanly_without_stall() {
        let mut state = EditorWorkspaceState::new_project("Scrub Test", "");
        let mid = state.add_imported_media(
            "nonexistent_test_clip.mp4".into(),
            "test.mp4".into(),
            MediaAssetKind::Video,
            20.2,
            1080,
            1920,
            30.0,
            "12:00:00".into(),
        );
        let clip_id = state
            .add_media_to_timeline(mid, 0.0, 1.0, "12:00:01".into())
            .expect("clip added");
        state.selected_media_id = None;

        let mut ui_state = EditorUiState::default();
        ui_state.player_target_phys_size = (304, 540);
        let ctx = egui::Context::default();

        // Simulate rapid back-and-forth playhead scrubbing (like CapCut reference recording).
        let origin_x = 180.0_f32;
        let px_per_sec = 16.0_f32;
        for target_secs in [0.5_f32, 7.1, 3.7, 5.8, 6.0, 5.1, 3.8, 4.4, 4.6] {
            ui_state.playhead_scrubbing = true;
            scrub_timeline_playhead(
                &mut state,
                &mut ui_state,
                origin_x,
                px_per_sec,
                origin_x + target_secs * px_per_sec,
                &ctx,
            );
            assert!(!state.is_playing);
            assert!(ui_state.playback.is_none());
            assert!(ui_state.timeline_seek_dirty);
            assert!((state.timeline_playhead_secs - f64::from(target_secs)).abs() < 1e-3);
        }

        // Immediately pressing Play clears scrubbing, flushes seek queue, and starts multi-track playback at exact scrubbed time.
        toggle_timeline_playback(&mut state, &mut ui_state, &ctx);
        assert!(state.is_playing);
        assert!(!ui_state.playhead_scrubbing);
        assert!(!ui_state.timeline_seek_dirty);
        assert_eq!(ui_state.playback_clip_id, Some(clip_id));
        assert!(ui_state.timeline_playback.is_some());
        assert!((state.timeline_playhead_secs - 4.6).abs() < 1e-3);

        // Immediately scrubbing again mid-playback halts playback cleanly with zero stuck state.
        scrub_timeline_playhead(
            &mut state,
            &mut ui_state,
            origin_x,
            px_per_sec,
            origin_x + 2.0 * px_per_sec,
            &ctx,
        );
        assert!(!state.is_playing);
        assert!(ui_state.playback.is_none());
        assert!(ui_state.timeline_playback.is_none());
        assert_eq!(ui_state.playback_clip_id, None);
        assert!((state.timeline_playhead_secs - 2.0).abs() < 1e-3);
    }

    #[test]
    fn timeline_ruler_ticks_colors_and_accuracy_match_capcut_rea() {
        // Exact CapCut 9.9 `VECTimelineRuler::paint` (`0x18294A180`) & `MainTimeLine.qml` L1413-1432 tokens.
        assert_eq!(RULER_TOP_MARGIN, 3.0);
        assert_eq!(RULER_HEIGHT_EXPANDED, 24.0);
        assert_eq!(RULER_LONG_TICK_H, 11.0);
        assert_eq!(RULER_SHORT_TICK_H, 6.0);
        assert_eq!(RULER_TEXT_OFFSET_X, 4.0);
        assert_eq!(RULER_TEXT_SIZE, 10.0);
        assert_eq!(RULER_PIXEL_SIZE_1S, 300.0);
        assert_eq!(RULER_LONG_TICK_COLOR, Color32::from_rgb(0x6D, 0x6D, 0x6D));
        assert_eq!(RULER_SHORT_TICK_COLOR, Color32::from_rgb(0x40, 0x40, 0x40));
        assert_eq!(RULER_TEXT_COLOR, Color32::from_rgb(0x6C, 0x6C, 0x6C));

        // Exact CapCut `VECConstKeys::kRulerPixelSize*` (`VECreator.dll` `0x1811c7c90`–`0x1811c80e0`):
        assert_eq!(select_ruler_accuracy(10.8, 30.0), RulerAccuracy { major_secs: 10.0, subdivisions: 10 });
        assert_eq!(select_ruler_accuracy(16.0, 30.0), RulerAccuracy { major_secs: 10.0, subdivisions: 10 });
        assert_eq!(select_ruler_accuracy(45.0, 30.0), RulerAccuracy { major_secs: 5.0, subdivisions: 10 });
        assert_eq!(select_ruler_accuracy(80.0, 30.0), RulerAccuracy { major_secs: 3.0, subdivisions: 6 });
        assert_eq!(select_ruler_accuracy(250.0, 30.0), RulerAccuracy { major_secs: 1.0, subdivisions: 10 });
        assert_eq!(select_ruler_accuracy(450.0, 30.0), RulerAccuracy { major_secs: 0.5, subdivisions: 5 });
        assert_eq!(select_ruler_accuracy(700.0, 30.0), RulerAccuracy { major_secs: 10.0 / 30.0, subdivisions: 10 });
        // `840 px/s` (28px/frame @ 30fps, exact screenshot `media_1797070355940_5f34c175.png`): `5f`, 5 subdivisions.
        let acc_5f = select_ruler_accuracy(840.0, 30.0);
        assert!((acc_5f.major_secs - 5.0 / 30.0).abs() < 1e-6);
        assert_eq!(acc_5f.subdivisions, 5);
        assert_eq!(select_ruler_accuracy(1100.0, 30.0), RulerAccuracy { major_secs: 3.0 / 30.0, subdivisions: 3 });
        assert_eq!(select_ruler_accuracy(1448.0, 30.0), RulerAccuracy { major_secs: 2.0 / 30.0, subdivisions: 2 });

        // Label formatting matches `0x18265a820` (`MM:SS`, `H:MM:SS`, and unpadded `5f`/`10f`/`15f`/`20f`).
        assert_eq!(format_ruler_label(0.0, 10.0, 30.0), "00:00");
        assert_eq!(format_ruler_label(10.0, 10.0, 30.0), "00:10");
        assert_eq!(format_ruler_label(60.0, 10.0, 30.0), "01:00");
        assert_eq!(format_ruler_label(3665.0, 60.0, 30.0), "1:01:05");
        assert_eq!(format_ruler_label(5.0 / 30.0, 5.0 / 30.0, 30.0), "5f");
        assert_eq!(format_ruler_label(10.0 / 30.0, 5.0 / 30.0, 30.0), "10f");
        assert_eq!(format_ruler_label(15.0 / 30.0, 5.0 / 30.0, 30.0), "15f");
        assert_eq!(format_ruler_label(20.0 / 30.0, 5.0 / 30.0, 30.0), "20f");
        assert_eq!(format_ruler_label(1.0, 5.0 / 30.0, 30.0), "00:01");

        // CapCut `MainTimeLine.qml` L1788–1795 single-frame highlight box:
        // hidden at `<= 300 px/s`, `28px × 24px` right of playhead at `840 px/s @ 30fps`.
        let clip = Rect::from_min_max(Pos2::new(124.0, 30.0), Pos2::new(800.0, 54.0));
        assert_eq!(compute_playhead_frame_highlight_rect(200.0, 30.0, 300.0, 30.0, clip), None);
        let box_rect = compute_playhead_frame_highlight_rect(200.0, 30.0, 840.0, 30.0, clip)
            .expect("frame highlight visible above kRulerPixelSize1s");
        assert_eq!(box_rect, Rect::from_min_size(Pos2::new(200.0, 30.0), Vec2::new(28.0, 24.0)));

        // Frame-snapping when scrubbing above `kRulerPixelSize1s`: pointer at `2.3f` snaps cleanly to `2f`.
        let mut st = EditorWorkspaceState::new_project("Frame Snap", "");
        let mid = st.add_imported_media(
            "clip.mp4".into(),
            "clip.mp4".into(),
            MediaAssetKind::Video,
            20.0,
            1080,
            1920,
            30.0,
            "12:00:00".into(),
        );
        st.add_media_to_timeline(mid, 0.0, 1.0, "12:00:01".into());
        let mut ui_st = EditorUiState::default();
        let ctx = egui::Context::default();
        scrub_timeline_playhead(&mut st, &mut ui_st, 180.0, 840.0, 180.0 + 2.3 * 28.0, &ctx);
        assert!((st.timeline_playhead_secs - 2.0 / 30.0).abs() < 1e-6);
    }

    #[test]
    fn timeline_zoom_anchors_to_playhead_matching_capcut_rea() {
        // Exact CapCut 9.9 `MainTimeLineCanvasModelImpl::setPixelSize` (`0x182706f6f`, `[0x18a6d5048] = 0.3`)
        // + `onPixelSizeChanged` (`0x1826a7576–0x1826a761a`) scroll bounds & playhead screen-X lock.
        let viewport_w = 880.0_f32;
        let time_left_margin = 50.0_f32;
        let header_div_x = 124.0_f32;
        let playhead_min_x = header_div_x + time_left_margin;
        let duration_secs = 20.2_f64;

        // 1. Scroll bounds include `viewport_w * 0.3` trailing slack and `time_left_margin`.
        let (content_w, max_scroll) =
            compute_timeline_scroll_bounds(duration_secs, 100.0, viewport_w, time_left_margin, true);
        let expected_content_w = time_left_margin + (duration_secs as f32) * 100.0 + viewport_w * 0.3;
        assert!((content_w - expected_content_w).abs() < 1e-3);
        assert!((max_scroll - (expected_content_w - viewport_w)).abs() < 1e-3);

        // 2. Playhead at `00:07` (`media_1797072079115_d05f0d6e.png`): zooming IN from 64 -> 1448 px/s
        //    and back OUT to 64 px/s keeps the playhead locked at the exact same screen X (`0.0px` drift).
        let playhead_secs = 7.0_f64;
        let mut pps = 64.0_f32;
        let mut scroll_x = 200.0_f32;
        let initial_screen_x = playhead_min_x + (playhead_secs as f32) * pps - scroll_x;
        for &next_pps in &[96.0_f32, 160.0, 320.0, 640.0, 1200.0, 1448.0, 500.0, 128.0, 64.0] {
            scroll_x = compute_playhead_anchored_scroll_x(
                playhead_secs,
                duration_secs,
                pps,
                next_pps,
                scroll_x,
                viewport_w,
                time_left_margin,
            );
            pps = next_pps;
            let screen_x = playhead_min_x + (playhead_secs as f32) * pps - scroll_x;
            assert!(
                (screen_x - initial_screen_x).abs() < 1e-2,
                "playhead drifted at pps={next_pps}: got {screen_x}, expected {initial_screen_x}"
            );
            assert!(screen_x >= header_div_x && screen_x <= header_div_x + viewport_w);
        }

        // 3. Playhead at `00:00`: zooming IN repeatedly keeps `scroll_x == 0` and playhead glued at `playhead_min_x`.
        let mut scroll_zero = 0.0_f32;
        let mut pps_zero = 16.0_f32;
        for &next_pps in &[32.0_f32, 80.0, 300.0, 840.0, 1448.0] {
            scroll_zero = compute_playhead_anchored_scroll_x(
                0.0,
                duration_secs,
                pps_zero,
                next_pps,
                scroll_zero,
                viewport_w,
                time_left_margin,
            );
            pps_zero = next_pps;
            assert_eq!(scroll_zero, 0.0);
        }

        // 4. Playhead inside the `50px` Cover left-margin gutter (`old_screen_offset = -20px`, visible at
        //    `header_div_x + 30px`) stays locked right in place when zooming IN.
        let gutter_scroll = compute_playhead_anchored_scroll_x(
            2.0,
            duration_secs,
            50.0,
            200.0,
            120.0, // `2.0 * 50 - 120 = -20` -> `playhead_x = playhead_min_x - 20 = header_div_x + 30`
            viewport_w,
            time_left_margin,
        );
        let gutter_screen_x = playhead_min_x + 2.0 * 200.0 - gutter_scroll;
        assert!((gutter_screen_x - (header_div_x + 30.0)).abs() < 1e-2);

        // 5. Playhead near clip end (`00:19.5` of `20.2s`): stays visible inside viewport through full zoom sweep.
        let mut end_scroll = 0.0_f32;
        let mut end_pps = 16.0_f32;
        for &next_pps in &[32.0_f32, 64.0, 160.0, 480.0, 1200.0, 300.0, 40.0, 16.0] {
            end_scroll = compute_playhead_anchored_scroll_x(
                19.5,
                duration_secs,
                end_pps,
                next_pps,
                end_scroll,
                viewport_w,
                time_left_margin,
            );
            end_pps = next_pps;
            let screen_x = playhead_min_x + 19.5 * end_pps - end_scroll;
            assert!(
                screen_x >= header_div_x && screen_x <= header_div_x + viewport_w,
                "end playhead went off-screen at pps={next_pps}: screen_x={screen_x}"
            );
        }
    }

    #[test]
    fn timeline_playback_auto_pages_playhead_matching_capcut_rea() {
        // Exact CapCut 9.9 `VECreator.dll` `0x1826a73ec–0x1826a747c` + `vtable+0x170` (`0x1826ee840`,
        // `[0x18a6d53d8] = 10.0`): while zoomed in and playing, crossing the viewport edge turns the
        // page so the playhead reappears at `viewport_w / 10.0` (`10%` from the left edge).
        let viewport_w = 800.0_f32;
        let time_left_margin = 50.0_f32;
        let header_div_x = 124.0_f32;
        let playhead_min_x = header_div_x + time_left_margin;
        let duration_secs = 20.2_f64;
        let pps = 840.0_f32; // deep frame-level zoom (`media_1797073852667_2c8aec3e.png`)
        let (_, max_scroll) =
            compute_timeline_scroll_bounds(duration_secs, pps, viewport_w, time_left_margin, true);

        // 1. Continuous playback sweep from `00:00` to `00:15` at `840 px/s`: playhead NEVER leaves
        //    the viewport and every page turn lands exactly at `header_div_x + viewport_w / 10.0`.
        let mut scroll_x = 0.0_f32;
        let mut suppressed = false;
        let mut page_turns = 0usize;
        for step in 0..=450 {
            let t = f64::from(step) / 30.0;
            let prev_scroll = scroll_x;
            let (next_scroll, next_sup) = compute_playback_playhead_follow_scroll(
                true,
                false,
                t,
                pps,
                scroll_x,
                viewport_w,
                time_left_margin,
                max_scroll,
                suppressed,
            );
            scroll_x = next_scroll;
            suppressed = next_sup;
            let screen_x = playhead_min_x + (t as f32) * pps - scroll_x;
            assert!(
                screen_x >= header_div_x - 0.5 && screen_x <= header_div_x + viewport_w + 0.5,
                "playhead disappeared at t={t:.2}s: screen_x={screen_x}"
            );
            if (scroll_x - prev_scroll).abs() > 1.0 {
                page_turns += 1;
                assert!(
                    (screen_x - (header_div_x + viewport_w / 10.0)).abs() < 1e-2,
                    "page turn at t={t:.2}s landed at {screen_x}, expected {}",
                    header_div_x + viewport_w / 10.0
                );
            }
        }
        assert!(page_turns >= 10, "expected multiple CapCut page turns across 15s at 840 px/s");

        // 2. Playback looping back to `00:00` when scrolled near `00:15` immediately jumps back to `0.0`.
        let (rewound_scroll, rewound_sup) = compute_playback_playhead_follow_scroll(
            true,
            false,
            0.0,
            pps,
            scroll_x,
            viewport_w,
            time_left_margin,
            max_scroll,
            false,
        );
        assert_eq!(rewound_scroll, 0.0);
        assert!(!rewound_sup);

        // 3. Manual horizontal scroll during playback suppresses follow (`0x591 -> 0xaa3 = 0`)
        //    until playhead re-enters view (`0x1826a7461`) or playback stops (`0x1826a740d`).
        let (manual_scroll, manual_sup) = compute_playback_playhead_follow_scroll(
            true,
            true,
            10.0,
            pps,
            2000.0,
            viewport_w,
            time_left_margin,
            max_scroll,
            false,
        );
        assert_eq!(manual_scroll, 2000.0);
        assert!(manual_sup);
        // Next frame still off-screen while suppressed: does not fight the user's manual scroll.
        let (held_scroll, held_sup) = compute_playback_playhead_follow_scroll(
            true,
            false,
            10.1,
            pps,
            manual_scroll,
            viewport_w,
            time_left_margin,
            max_scroll,
            manual_sup,
        );
        assert_eq!(held_scroll, 2000.0);
        assert!(held_sup);
        // Pausing clears suppression so resuming playback immediately re-follows the playhead.
        let (_, cleared_sup) = compute_playback_playhead_follow_scroll(
            false,
            false,
            10.1,
            pps,
            held_scroll,
            viewport_w,
            time_left_margin,
            max_scroll,
            held_sup,
        );
        assert!(!cleared_sup);
    }

    #[test]
    fn timeline_volume_line_log_curve_and_tips_match_capcut_rea() {
        // Exact CapCut 9.9 `SegmentKeyFrameAudioLine::volumeToYPosition` (`0x182a0b460`) and
        // `yPositionToVolume` (`0x182a0b530`) on a `16px` waveform strip (`MainTimeLineSegmentVideo.qml:1463`).
        let h = 16.0_f32;
        assert!((volume_db_to_y(20.0, h) - 0.0).abs() < 1e-4);
        assert!((volume_db_to_y(-60.0, h) - 16.0).abs() < 1e-4);
        // `0.0dB` (`t = 0.75`): `17 - 17^0.75 ≈ 8.6256px` (just below vertical center).
        let y0 = volume_db_to_y(0.0, h);
        assert!((y0 - (17.0 - 17.0_f32.powf(0.75))).abs() < 1e-4);

        // Round-trip across CapCut recording values (`-60`, `-23.1`, `-11.2`, `-2.9`, `0.0`, `3.1`, `6.3`, `11.0`, `20.0`).
        for &db in &[-60.0_f32, -23.1, -11.2, -2.9, 0.0, 3.1, 6.3, 11.0, 20.0] {
            let y = volume_db_to_y(db, h);
            let back = y_to_volume_db(y, h);
            assert!(
                (back - db).abs() < 1e-3,
                "volume round-trip mismatch for {db}dB: y={y}, back={back}"
            );
        }

        // Exact tooltip strings (`MainTimeLineSegmentVideo.qml:1683`).
        assert_eq!(format_volume_db_tip(-60.0), "-∞dB");
        assert_eq!(format_volume_db_tip(-23.1), "-23.1dB");
        assert_eq!(format_volume_db_tip(-0.02), "0.0dB");
        assert_eq!(format_volume_db_tip(0.0), "0.0dB");
        assert_eq!(format_volume_db_tip(6.3), "6.3dB");
        assert_eq!(format_volume_db_tip(20.0), "20.0dB");

        // Linear amplitude gain sanity (`-60dB` = true silence `0.0`, `0dB` = `1.0`, `+20dB` = `10.0`).
        let mut st = EditorWorkspaceState::new_project("Vol Test", "");
        let mid = st.add_imported_media(
            "clip.mp4".into(),
            "clip.mp4".into(),
            MediaAssetKind::Video,
            20.0,
            1080,
            1920,
            30.0,
            "12:00:00".into(),
        );
        let cid = st.add_media_to_timeline(mid, 0.0, 1.0, "12:00:01".into()).unwrap();
        let clip = st.timeline_clips.iter_mut().find(|c| c.id == cid).unwrap();
        assert_eq!(clip.volume_db, 0.0);
        assert!((clip.volume_linear_gain() - 1.0).abs() < 1e-5);
        clip.volume_db = -60.0;
        assert_eq!(clip.volume_linear_gain(), 0.0);
        clip.volume_db = 20.0;
        assert!((clip.volume_linear_gain() - 10.0).abs() < 1e-4);

        // CapCut `SoundWaveRenderer` (`VECreator.dll` `0x181eba29f–0x181eba39a`, `0x18f57fde0..0x18f57fdf4`)
        // exact stacked bar colors (`#00777E` teal / `#F08A34` amber-orange / `#EA3223` red) on `16px` strip:
        assert_eq!(WAVE_STRIP_BG, Color32::from_rgb(0x00, 0x4D, 0x52));
        assert_eq!(WAVE_BAR_TEAL, Color32::from_rgb(0x00, 0x77, 0x7E));
        assert_eq!(WAVE_BAR_WARN_ORANGE, Color32::from_rgb(0xF0, 0x8A, 0x34));
        assert_eq!(WAVE_BAR_CLIP_RED, Color32::from_rgb(0xEA, 0x32, 0x23));
        // Silence -> (0, 0, 0)
        assert_eq!(compute_waveform_bar_zones(0.0, 16.0), (0.0, 0.0, 0.0));
        // `-6 dBFS` (`0.50`) -> all teal (`14px`, zero orange/red)
        assert_eq!(compute_waveform_bar_zones(0.50, 16.0), (14.0, 0.0, 0.0));
        // `-3 dBFS` (`0.71`) -> `14px` teal + `1px` orange warning tip (zero red)
        assert_eq!(compute_waveform_bar_zones(0.71, 16.0), (14.0, 1.0, 0.0));
        // Overdriven `+20 dB` (`amp >= 1.0`) -> `14px` teal + `1px` orange + `1px` red clip cap!
        assert_eq!(compute_waveform_bar_zones(2.5, 16.0), (14.0, 1.0, 1.0));
        // Taller strip (`57px`, `100%` preset) preserves exact `44 : 4 : 4` dB zone ratio:
        assert_eq!(compute_waveform_bar_zones(2.5, 57.0), (48.0, 5.0, 4.0));
        // Unfeathered crisp mesh quads preserve exact `1×1` orange/red caps with full area (never collapsed).
        let mut mesh = egui::Mesh::default();
        push_crisp_quad(&mut mesh, Rect::from_min_max(Pos2::new(10.0, 1.0), Pos2::new(11.0, 2.0)), WAVE_BAR_WARN_ORANGE);
        push_crisp_quad(&mut mesh, Rect::from_min_max(Pos2::new(10.0, 0.0), Pos2::new(11.0, 1.0)), WAVE_BAR_CLIP_RED);
        assert_eq!(mesh.vertices.len(), 8);
        assert_eq!(mesh.indices.len(), 12);
        assert_eq!(mesh.vertices[0].color, WAVE_BAR_WARN_ORANGE);
        assert_eq!(mesh.vertices[4].color, WAVE_BAR_CLIP_RED);
    }

    #[test]
    fn timeline_cover_metrics_and_spacing_match_capcut_rea() {
        // Exact CapCut 10.0/9.9 `MainTimeLine.qml` + `MainTimeLineMainTrackInnerHeader.qml` +
        // `VECContext.timelineOffset = 50.0` (`!ai_rough_cut_abtest`) geometry, even under fractional panel origins.
        for x_off in [8.0_f32, 8.4, 8.6] {
            let panel = Rect::from_min_size(Pos2::new(x_off, 368.0), Vec2::new(848.0, 274.0));
            let tb = Rect::from_min_size(panel.min, Vec2::new(panel.width(), 32.0));
            for folded in [false, true] {
                let canvas = compute_timeline_canvas_layout_ex(panel, tb, 0.0, folded, true);
                let main = compute_main_track_layout(
                    panel,
                    &canvas,
                    TrackHeightMode::Default.clip_height_px(),
                    0.0,
                );
                assert_eq!(main.cover.size(), Vec2::splat(38.0));
                assert_eq!(main.cover.min.x - canvas.header_divider.max.x, 4.0);
                assert_eq!(canvas.playhead_min_x - main.cover.max.x, 8.0);
                assert_eq!(canvas.playhead_min_x - canvas.header_divider.max.x, 50.0);
                assert_eq!(main.cover.min.y - main.lane.min.y, TIMELINE_CLIP_HEAD_H);
                assert_eq!(main.lane.max.y - main.cover.max.y, TIMELINE_CLIP_HEAD_H);
            }
        }

        // Inside `38×38` `Cover` tile (`y=37..75` matching CapCut crop `y=37..74`):
        // - `14×14` edit icon sits at `topMargin: 5` (`y=42..56`)
        // - `"Cover"` (`OverlineRegular10`) sits at `bottomMargin: 5` (`center.y = 63`, DirectWrite baseline `y=67` / ink `y=60..66`).
        let cover = Rect::from_min_size(Pos2::new(17.0, 37.0), Vec2::splat(38.0));
        let inner = compute_cover_inner_layout(cover);
        assert_eq!(inner.icon_rect, Rect::from_min_size(Pos2::new(29.0, 42.0), Vec2::splat(14.0)));
        assert_eq!(inner.label_center, Pos2::new(36.0, 63.0));

        // Border `dashPattern: [1, 3]` emits crisp `1×1` axis-aligned quads spaced at `4px` stride (`1px` dash, `3px` gap).
        let (quads, _) = collect_dashed_rounded_rect_primitives(cover.shrink(0.5), 3.5, 1.0, 1.0, 3.0);
        let top_row: Vec<Rect> = quads
            .into_iter()
            .filter(|q| (q.min.y - 37.0).abs() < 0.01 && (q.max.y - 38.0).abs() < 0.01)
            .collect();
        assert!(top_row.len() >= 6, "expected dotted [1,3] dashes on top edge, got {}", top_row.len());
        for q in &top_row {
            assert!((q.width() - 1.0).abs() < 1e-3 && (q.height() - 1.0).abs() < 1e-3);
        }
        // Adjacent dashes along top edge are spaced 4px apart (1px dash + 3px gap).
        let mut xs: Vec<f32> = top_row.iter().map(|q| q.min.x).collect();
        xs.sort_by(|a, b| a.total_cmp(b));
        for pair in xs.windows(2) {
            assert!((pair[1] - pair[0] - 4.0).abs() < 0.05, "unexpected dash spacing: {pair:?}");
        }
    }

    #[test]
    fn media_toolbar_layout_matches_capcut_rea() {
        // Default Vertical layout Media content area (`x=130..470`, `width=340px`, right below `y=44`).
        let wide_content = Rect::from_min_size(Pos2::new(130.0, 44.0), Vec2::new(340.0, 260.0));
        let l = compute_media_toolbar_layout(wide_content);

        assert_eq!(l.top_y, 56.0);
        assert_eq!(l.left_x, 142.0);
        assert_eq!(l.import_btn, Rect::from_min_size(Pos2::new(142.0, 56.0), Vec2::new(72.0, 24.0)));
        assert_eq!(l.record_btn.min.x - l.import_btn.max.x, 8.0);
        assert_eq!(l.record_btn, Rect::from_min_size(Pos2::new(222.0, 56.0), Vec2::new(64.0, 24.0)));

        // CapCut `LocalMediaImport.qml` `rightFunctionBar` (`width: 130, rightMargin: 12`) + `sep` + `searchBtn`.
        let srch = l.search_btn.expect("search icon visible at 340px content width");
        let sep_s = l.sep_search.expect("search sep visible at 340px content width");
        let sep_ai = l.sep_ai_leading.expect("leading rightFunctionBar sep visible at 340px width");
        let view = l.view_btn.expect("grid/list icon visible at 340px width");
        let sep_vs = l.sep_view_sort.expect("view/sort sep visible");
        let sort = l.sort_btn.expect("sort button visible at 340px width");

        assert_eq!(srch.size(), Vec2::new(24.0, 24.0));
        assert_eq!(view.size(), Vec2::new(24.0, 24.0));
        assert_eq!(sort.size(), Vec2::new(32.0, 24.0));
        assert_eq!(l.filter_btn.size(), Vec2::new(32.0, 24.0));
        assert_eq!(wide_content.max.x - l.filter_btn.max.x, 27.0); // 12px margin + 15px in 130px row
        assert_eq!(l.filter_btn.min.x - sort.max.x, 9.0);
        assert_eq!(sort.min.x - view.max.x, 9.0);
        assert_eq!(sep_vs.size(), Vec2::new(1.0, 8.0));
        assert_eq!(l.sep_sort_filter.size(), Vec2::new(1.0, 8.0));
        assert_eq!(sep_ai.size(), Vec2::new(1.0, 8.0));
        assert_eq!(sep_s.size(), Vec2::new(1.0, 8.0));
        assert_eq!(sep_s.min.x - srch.max.x, 2.0);
        assert!(srch.min.x > l.record_btn.max.x);
        assert!(l.blank_gap.width() >= 9.0);

        // Compact Default layout (`276px` content width): drops trailing 15px pad & search to prevent overlap.
        let narrow_content = Rect::from_min_size(Pos2::new(128.0, 44.0), Vec2::new(276.0, 260.0));
        let nl = compute_media_toolbar_layout(narrow_content);
        assert_eq!(narrow_content.max.x - nl.filter_btn.max.x, 12.0);
        let nview = nl.view_btn.expect("grid/list fits cleanly at 276px");
        assert!(nl.search_btn.is_none());
        assert!(nview.min.x >= nl.record_btn.max.x + 2.0);

        // `+ Import` dashed border `[2, 1]` emits crisp `2×1` interior quads at `3px` stride along top edge.
        let (quads, _) = collect_dashed_rounded_rect_primitives(l.import_btn.shrink(0.5), 3.5, 1.0, 2.0, 1.0);
        let top_row: Vec<Rect> = quads
            .into_iter()
            .filter(|q| (q.min.y - 56.0).abs() < 0.01 && (q.max.y - 57.0).abs() < 0.01)
            .collect();
        let mut interior_xs: Vec<f32> = top_row
            .iter()
            .filter(|q| (q.width() - 2.0).abs() < 1e-3 && (q.height() - 1.0).abs() < 1e-3)
            .map(|q| q.min.x)
            .collect();
        assert!(interior_xs.len() >= 18, "expected [2,1] dashes along +Import top edge, got {}", interior_xs.len());
        interior_xs.sort_by(|a, b| a.total_cmp(b));
        for pair in interior_xs.windows(2) {
            assert!((pair[1] - pair[0] - 3.0).abs() < 0.05, "unexpected +Import dash stride: {pair:?}");
        }
    }

    #[test]
    fn timeline_drag_placeholder_cyan_insert_line_and_overlay_stack_match_capcut_rea() {
        let mut st = EditorWorkspaceState::new_project("1212", "C:/Drafts");
        let mid = st.add_imported_media(
            "C:/Downloads/1212_jernih_hd_1080p.mp4".into(),
            "1212_jernih_hd_1080p.mp4".into(),
            MediaAssetKind::Video,
            20.2,
            1920,
            1080,
            30.0,
            "21:40:00".into(),
        );
        st.add_media_to_timeline(mid, 0.0, 1.0, "21:40:01".into());

        let panel = Rect::from_min_size(Pos2::new(0.0, 480.0), Vec2::new(980.0, 320.0));
        let tb = Rect::from_min_size(panel.min, Vec2::new(panel.width(), EditorLayoutMetrics::TIMELINE_TOOLBAR_HEIGHT));
        let canvas = compute_timeline_canvas_layout_ex(panel, tb, 0.0, false, true);
        let origin_x = canvas.playhead_min_x;
        let pps = 10.0_f32;

        // 0. Empty timeline (1st drag): `50px` main lane (`48px` gray placeholder at `00:00`).
        let empty_st = EditorWorkspaceState::new_project("empty", "C:/Drafts");
        let stack_empty = compute_timeline_track_stack(panel, &canvas, TIMELINE_EMPTY_MAIN_CLIP_H, 0, 0.0, 0.0);
        assert_eq!(stack_empty.main.lane.height(), 50.0);
        assert_eq!(stack_empty.main_clip_h, 48.0);
        assert!(stack_empty.bottom_adsorb_rect.is_none());
        match compute_timeline_drag_target(
            Pos2::new(origin_x + 40.0, stack_empty.main.lane.min.y - 30.0),
            origin_x,
            pps,
            20.2,
            &stack_empty,
            &empty_st,
        ) {
            TimelineDragTarget::ExistingTrack { track_index, start_secs, placeholder_rect, .. } => {
                assert_eq!(track_index, 0);
                assert!((start_secs - 0.0).abs() < 1e-6);
                assert_eq!(placeholder_rect.height(), 48.0);
                assert_eq!(placeholder_rect.min.x, origin_x.round());
            }
            other => panic!("expected empty main-track 48px placeholder, got {other:?}"),
        }

        // 1. Populated main track (2nd drag): full `74px` gray placeholder aligned top-to-bottom with clip 1 (`2px` seam).
        let stack0 = compute_timeline_track_stack(panel, &canvas, TrackHeightMode::Default.clip_height_px(), 0, 0.0, 0.0);
        assert_eq!(stack0.main.lane.height(), 76.0);
        assert_eq!(stack0.main_clip_h, 74.0);
        assert!(stack0.bottom_adsorb_rect.is_none());
        let main_ptr = Pos2::new(origin_x + 260.0, stack0.main.lane.center().y);
        match compute_timeline_drag_target(main_ptr, origin_x, pps, 20.2, &stack0, &st) {
            TimelineDragTarget::ExistingTrack { track_index, start_secs, placeholder_rect, .. } => {
                assert_eq!(track_index, 0);
                assert!((start_secs - 20.2).abs() < 1e-4);
                assert_eq!(placeholder_rect.height(), 74.0);
                assert_eq!(placeholder_rect.min.y, stack0.main_clip_min_y);
                assert_eq!(placeholder_rect.min.x, (origin_x + 202.0 + 2.0).round());
            }
            other => panic!("expected main-track ExistingTrack placeholder, got {other:?}"),
        }

        // 2. Dragging ABOVE main track near `00:00`: switches to `InsertOverlayTrack` cyan line (`track 1`),
        //    snapped cleanly to `0.0s`, with NO main-track placeholder.
        let above_ptr = Pos2::new(origin_x + 4.0, stack0.main.lane.min.y - 30.0);
        match compute_timeline_drag_target(above_ptr, origin_x, pps, 20.2, &stack0, &st) {
            TimelineDragTarget::InsertOverlayTrack { insert_track_index, start_secs, insert_line_y, .. } => {
                assert_eq!(insert_track_index, 1);
                assert!((start_secs - 0.0).abs() < 1e-6);
                assert_eq!(insert_line_y, (stack0.main.lane.min.y - TIMELINE_TRACK_GAP).round());
            }
            other => panic!("expected InsertOverlayTrack above main track, got {other:?}"),
        }

        // 3. After dropping above main track: overlay track 1 (`52px` lane, `50px` clip, 5 header icons)
        //    stacks `2px` above main.
        st.add_media_to_timeline_on_track(mid, 0.0, 1.0, 1, 0.0, true, "21:40:02".into());
        let stack1 = compute_timeline_track_stack(panel, &canvas, TrackHeightMode::Default.clip_height_px(), 1, 0.0, 0.0);
        assert_eq!(stack1.overlays.len(), 1);
        let ov1 = stack1.overlays[0];
        assert_eq!(ov1.lane.height(), 52.0);
        assert_eq!(ov1.clip_h, 50.0);
        assert_eq!(ov1.header_icons.len(), 5);
        assert_eq!(ov1.lane.max.y + TIMELINE_TRACK_GAP, stack1.main.lane.min.y);

        // Dragging over existing clip on overlay track 1 inserts overlay track 2 above it, while
        // dragging into free space after 20.2s on overlay track 1 targets ExistingTrack(1) (`50px`).
        let overlap_ptr = Pos2::new(origin_x + 50.0, ov1.lane.center().y);
        assert!(matches!(
            compute_timeline_drag_target(overlap_ptr, origin_x, pps, 20.2, &stack1, &st),
            TimelineDragTarget::InsertOverlayTrack { insert_track_index: 2, .. }
        ));
        let free_ov_ptr = Pos2::new(origin_x + 260.0, ov1.lane.center().y);
        match compute_timeline_drag_target(free_ov_ptr, origin_x, pps, 10.0, &stack1, &st) {
            TimelineDragTarget::ExistingTrack { track_index, placeholder_rect, .. } => {
                assert_eq!(track_index, 1);
                assert_eq!(placeholder_rect.height(), 50.0);
            }
            other => panic!("expected ExistingTrack(1) in free overlay space, got {other:?}"),
        }

        // 4. CapCut 10.0 `bottomAdsorbRect` (`MainTimeLine.qml:1172-1193`, pixel-verified `frame_038/052/058`):
        //    at CapCut's ~272px timeline height (`vp_h ≈ 205px`), adding Overlay Track 2 pushes the natural
        //    Main Track bottom past `vp_bot`, pinning Main Track to the bottom with an `8px` top apron
        //    and clipping Track 1 behind `bottomAdsorbRect`; scrolling down (`scroll_y = 55`) seamlessly
        //    releases `bottomAdsorbRect` so all 3 tracks glide up together.
        let capcut_panel = Rect::from_min_size(Pos2::new(0.0, 368.0), Vec2::new(854.0, 274.0));
        let capcut_tb = Rect::from_min_size(
            capcut_panel.min,
            Vec2::new(capcut_panel.width(), EditorLayoutMetrics::TIMELINE_TOOLBAR_HEIGHT),
        );
        let capcut_canvas = compute_timeline_canvas_layout_ex(capcut_panel, capcut_tb, 0.0, false, true);
        let adsorbed = compute_timeline_track_stack(
            capcut_panel,
            &capcut_canvas,
            TrackHeightMode::Default.clip_height_px(),
            2,
            0.0,
            0.0,
        );
        let adsorb_rect = adsorbed
            .bottom_adsorb_rect
            .expect("2 overlay tracks in ~205px viewport must activate bottomAdsorbRect");
        assert_eq!(adsorb_rect.min.y, adsorbed.main.lane.min.y - TIMELINE_BOTTOM_ADSORB_APRON);
        assert_eq!(adsorbed.overlay_clip_max_y, adsorb_rect.min.y);
        assert!(adsorbed.max_scroll_y > 60.0);
        // Track 1 peeks above `bottomAdsorbRect` while its bottom is clipped behind the dock.
        assert!(adsorbed.overlays[0].lane.min.y < adsorb_rect.min.y);
        assert!(adsorbed.overlays[0].lane.max.y > adsorb_rect.min.y);

        let scrolled = compute_timeline_track_stack(
            capcut_panel,
            &capcut_canvas,
            TrackHeightMode::Default.clip_height_px(),
            2,
            0.0,
            55.0,
        );
        assert!(
            scrolled.bottom_adsorb_rect.is_none(),
            "scrolling down past natural Main Track bottom releases bottomAdsorbRect"
        );
        assert_eq!(
            scrolled.overlays[0].lane.max.y + TIMELINE_TRACK_GAP,
            scrolled.main.lane.min.y
        );
    }

    #[test]
    fn intra_timeline_free_float_clip_drag_matches_capcut_rea() {
        let mut st = EditorWorkspaceState::new_project("1213", "C:/Drafts");
        let mid = st.add_imported_media(
            "C:/Downloads/1212_jernih_hd_1080p.mp4".into(),
            "1212_jernih_hd_1080p.mp4".into(),
            MediaAssetKind::Video,
            20.2,
            1920,
            1080,
            30.0,
            "06:02:44".into(),
        );
        let _main1 = st.add_media_to_timeline(mid, 0.0, 1.0, "06:02:44".into()).unwrap();
        let ov1_id = st
            .add_media_to_timeline_on_track(mid, 0.0, 1.0, 1, 0.0, true, "06:02:44".into())
            .unwrap();

        let capcut_panel = Rect::from_min_size(Pos2::new(0.0, 368.0), Vec2::new(854.0, 274.0));
        let capcut_tb = Rect::from_min_size(
            capcut_panel.min,
            Vec2::new(capcut_panel.width(), EditorLayoutMetrics::TIMELINE_TOOLBAR_HEIGHT),
        );
        let capcut_canvas = compute_timeline_canvas_layout_ex(capcut_panel, capcut_tb, 0.0, false, true);
        let origin_x = capcut_canvas.playhead_min_x;
        let pps = 10.0_f32;
        let stack1 = compute_timeline_track_stack(
            capcut_panel,
            &capcut_canvas,
            TrackHeightMode::Default.clip_height_px(),
            1,
            0.0,
            0.0,
        );
        let ov1_lane = stack1.overlays[0].lane;

        // 1. Dragging Track 1 clip UP above Track 1 (`frame_006`): `50px` float + horizontal cyan line.
        let (f_up, t_up) = compute_clip_drag_target_and_float(
            Pos2::new(origin_x + 120.0, ov1_lane.min.y - 12.0),
            60.0,
            25.0,
            50.0,
            ov1_id,
            20.2,
            origin_x,
            pps,
            &stack1,
            &st,
        );
        assert_eq!(f_up.height(), 50.0);
        assert!(matches!(
            t_up,
            TimelineDragTarget::InsertOverlayTrack { insert_track_index: 2, insert_line_y, .. }
                if (insert_line_y - (ov1_lane.min.y - TIMELINE_TRACK_GAP).round()).abs() < 0.5
        ));

        // 2. Dragging Track 1 clip horizontally inside Track 1 (`frame_011`): `50px` gray placeholder.
        let (_, t_ov) = compute_clip_drag_target_and_float(
            Pos2::new(origin_x + 300.0, ov1_lane.center().y),
            60.0,
            25.0,
            50.0,
            ov1_id,
            20.2,
            origin_x,
            pps,
            &stack1,
            &st,
        );
        match t_ov {
            TimelineDragTarget::ExistingTrack { track_index, placeholder_rect, .. } => {
                assert_eq!(track_index, 1);
                assert_eq!(placeholder_rect.height(), 50.0);
            }
            other => panic!("expected ExistingTrack(1) 50px placeholder, got {other:?}"),
        }

        // 3. Dragging Track 1 clip DOWN onto Main Track (`frame_012` / `frame_062`): `50px` float
        //    over full `74px` Main Track gray placeholder appended at `20.2s` (`2px` seam).
        let (f_main, t_main) = compute_clip_drag_target_and_float(
            Pos2::new(origin_x + 280.0, stack1.main.lane.center().y),
            60.0,
            25.0,
            50.0,
            ov1_id,
            20.2,
            origin_x,
            pps,
            &stack1,
            &st,
        );
        assert_eq!(f_main.height(), 50.0);
        match t_main {
            TimelineDragTarget::ExistingTrack { track_index, start_secs, placeholder_rect, .. } => {
                assert_eq!(track_index, 0);
                assert!((start_secs - 20.2).abs() < 1e-4);
                assert_eq!(placeholder_rect.height(), 74.0);
                assert_eq!(placeholder_rect.min.y, stack1.main_clip_min_y);
            }
            other => panic!("expected ExistingTrack(0) 74px placeholder, got {other:?}"),
        }

        // 4. With 2 overlays + `bottomAdsorbRect` active (`frame_054` / `frame_055`):
        //    dragging Track 2 clip to `20.2s` snaps (`snap_line_x.is_some()`), shows `50px` placeholder
        //    on Track 2 while `center.y` is in Track 2, and targets peeking Track 1 when lowered.
        let ov2_id = st
            .add_media_to_timeline_on_track(mid, 0.0, 1.0, 2, 0.0, true, "06:03:10".into())
            .unwrap();
        let stack2 = compute_timeline_track_stack(
            capcut_panel,
            &capcut_canvas,
            TrackHeightMode::Default.clip_height_px(),
            2,
            0.0,
            0.0,
        );
        assert!(stack2.bottom_adsorb_rect.is_some());
        let ov2_lane = stack2.overlays[1].lane;
        let ov1_peek_y = (stack2.overlays[0].lane.min.y + stack2.overlay_clip_max_y) * 0.5;
        let (f_snap, t_t2) = compute_clip_drag_target_and_float(
            Pos2::new(origin_x + 202.0 + 3.0 + 60.0, ov2_lane.center().y),
            60.0,
            25.0,
            50.0,
            ov2_id,
            20.2,
            origin_x,
            pps,
            &stack2,
            &st,
        );
        assert_eq!(f_snap.min.x, (origin_x + 202.0).round());
        assert!(t_t2.snap_line_x().is_some());
        assert!(matches!(t_t2, TimelineDragTarget::ExistingTrack { track_index: 2, .. }));

        let (_, t_t1_peek) = compute_clip_drag_target_and_float(
            Pos2::new(origin_x + 202.0 + 60.0, ov1_peek_y),
            60.0,
            25.0,
            50.0,
            ov2_id,
            20.2,
            origin_x,
            pps,
            &stack2,
            &st,
        );
        assert!(matches!(t_t1_peek, TimelineDragTarget::ExistingTrack { track_index: 1, .. }));
    }

    #[test]
    fn dragged_narrow_timeline_clip_clips_caption_inside_shadow_bkg_matching_capcut_10_rea() {
        let mut st = EditorWorkspaceState::new_project("1213", "C:/tmp");
        let mid = st.add_imported_media(
            "1212_jernih_hd_1080p.mp4".into(),
            "C:/tmp/1212_jernih_hd_1080p.mp4".into(),
            MediaAssetKind::Video,
            20.2,
            1080,
            1920,
            30.0,
            "13:04:00".into(),
        );
        let clip_id = st
            .add_media_to_timeline_on_track(mid, 0.0, 1.0, 0, 0.0, false, "13:04:01".into())
            .unwrap();
        let panel = Rect::from_min_size(Pos2::new(0.0, 368.0), Vec2::new(854.0, 274.0));
        let tb = Rect::from_min_size(
            panel.min,
            Vec2::new(panel.width(), EditorLayoutMetrics::TIMELINE_TOOLBAR_HEIGHT),
        );
        let canvas = compute_timeline_canvas_layout_ex(panel, tb, 0.0, false, true);
        let origin_x = canvas.playhead_min_x;
        // Zoomed out so a 20.2s clip renders at ~36px wide (far narrower than its ~140px filename pill).
        let pps = 1.8_f32;
        let stack = compute_timeline_track_stack(
            panel,
            &canvas,
            TrackHeightMode::Default.clip_height_px(),
            0,
            0.0,
            0.0,
        );
        let stationary = compute_timeline_clip_rect(
            origin_x,
            0.0,
            20.2,
            pps,
            stack.main_clip_min_y,
            stack.main_clip_h,
        );
        let (float_rect, _) = compute_clip_drag_target_and_float(
            Pos2::new(origin_x + 40.0, stack.main.lane.min.y - 30.0),
            18.0,
            25.0,
            TIMELINE_OVERLAY_CLIP_H,
            clip_id,
            20.2,
            origin_x,
            pps,
            &stack,
            &st,
        );
        // `MainTimeLineSegment.qml` L451 (`shadowBkg` `rightMargin: 1`): dragged clip width matches stationary width.
        assert_eq!(float_rect.width(), stationary.width());

        // Even when parent clip is the full timeline canvas (`canvas_clip`), `compute_timeline_clip_head_clip_rect`
        // strictly confines title pills inside `float_rect`'s `18px` header (`MainTimeLineSegmentVideo.qml` L1366).
        let canvas_clip = Rect::from_min_max(
            Pos2::new(canvas.header_divider.max.x, canvas.header_divider.min.y),
            Pos2::new(panel.max.x - 6.0, canvas.scrollbar_rect.min.y - 2.0),
        );
        let float_head = Rect::from_min_size(
            float_rect.min,
            Vec2::new(float_rect.width(), TIMELINE_CLIP_HEAD_H),
        );
        let vis_head = compute_timeline_clip_head_clip_rect(float_head, canvas_clip);
        assert_eq!(vis_head.min.x, float_rect.min.x);
        assert_eq!(vis_head.max.x, float_rect.max.x);
        assert_eq!(vis_head.height(), TIMELINE_CLIP_HEAD_H);

        // Selection handles (`rangeSliderLeft`/`Right`, `MainTimeLineSegment.qml` L1350/L1562) stay outside `float_rect`.
        let border = compute_timeline_selection_border_rects(float_rect);
        assert_eq!(border.left_handle.max.x, float_rect.min.x);
        assert_eq!(border.right_handle.min.x, float_rect.max.x);
    }

    #[test]
    fn timeline_edge_auto_scroll_matches_capcut_qml_and_vecreator_constants() {
        let vp = Rect::from_min_max(Pos2::new(135.0, 427.0), Pos2::new(848.0, 632.0));

        // Inside safe interior `[155 .. 828]`: zero auto-scroll, timer resets.
        let (sx, sy, st, moved) = step_timeline_edge_auto_scroll(
            Pos2::new(400.0, 500.0),
            vp,
            1000.0,
            5000.0,
            20.0,
            80.0,
            true,
            Some(10.0),
            10.5,
            0.020,
        );
        assert_eq!(sx, 1000.0);
        assert_eq!(sy, 20.0);
        assert!(st.is_none());
        assert!(!moved);

        // Within `20px` right margin (`x = 835`) on first tick (`elapsed = 0`): CapCut `initialHorizontalStep = 12px/20ms`.
        let (sx_r1, _, st_r1, moved_r1) = step_timeline_edge_auto_scroll(
            Pos2::new(835.0, 500.0),
            vp,
            1000.0,
            5000.0,
            0.0,
            0.0,
            false,
            None,
            10.0,
            0.020,
        );
        assert!(moved_r1);
        assert_eq!(st_r1, Some(10.0));
        assert!((sx_r1 - 1012.0).abs() < 1e-3);

        // After `4.0s` continuous hold at right margin: ramps smoothly to `scrolHorizontalStep = 60px/20ms`.
        let (sx_r_max, _, _, moved_r_max) = step_timeline_edge_auto_scroll(
            Pos2::new(835.0, 500.0),
            vp,
            1000.0,
            5000.0,
            0.0,
            0.0,
            false,
            Some(10.0),
            14.5,
            0.020,
        );
        assert!(moved_r_max);
        assert!((sx_r_max - 1060.0).abs() < 1e-3);

        // Dragging past left edge into track header (`x = 24`, overshoot `111px`): accelerates smoothly left.
        let (sx_l_over, _, _, moved_l_over) = step_timeline_edge_auto_scroll(
            Pos2::new(24.0, 500.0),
            vp,
            2000.0,
            5000.0,
            0.0,
            0.0,
            false,
            Some(10.0),
            10.1,
            0.020,
        );
        assert!(moved_l_over);
        let expected_step = 12.0 + 111.0 * TIMELINE_AUTO_SCROLL_OVERSHOOT_FACTOR;
        assert!((sx_l_over - (2000.0 - expected_step)).abs() < 1e-2);

        // At `scroll_x == 0.0` dragging left stops cleanly without going negative.
        let (sx_zero, _, st_zero, moved_zero) = step_timeline_edge_auto_scroll(
            Pos2::new(24.0, 500.0),
            vp,
            0.0,
            5000.0,
            0.0,
            0.0,
            false,
            Some(10.0),
            11.0,
            0.020,
        );
        assert_eq!(sx_zero, 0.0);
        assert!(st_zero.is_none());
        assert!(!moved_zero);
    }

    #[test]
    fn multitrack_timeline_audio_specs_and_live_gains_mix_main_and_overlay() {
        let mut state = EditorWorkspaceState::new_project("MultiTrackMix", "C:/Projects");
        let mid = state.add_imported_media(
            "C:/Downloads/1212_jernih_hd_1080p.mp4".into(),
            "1212_jernih_hd_1080p.mp4".into(),
            MediaAssetKind::Video,
            20.2,
            1080,
            1920,
            30.0,
            "06:33:18".into(),
        );
        let main_id = state
            .add_media_to_timeline(mid, 0.0, 1.0, "06:33:20".into())
            .expect("main clip added");
        let over_id = state
            .add_media_to_timeline_on_track(mid, 0.0, 1.0, 1, 1.4, true, "06:33:40".into())
            .expect("overlay clip added");

        // Both Main Track (0.0..20.2s) and Overlay Track 1 (1.4..21.6s) enter the audio mixer bus.
        let specs = build_timeline_audio_specs(&state);
        assert_eq!(specs.len(), 2);
        assert_eq!(specs[0].clip_id, main_id);
        assert!((specs[0].start_secs - 0.0).abs() < 1e-6);
        assert_eq!(specs[1].clip_id, over_id);
        assert!((specs[1].start_secs - 1.4).abs() < 1e-6);
        assert!((specs[0].gain - 1.0).abs() < 1e-4);
        assert!((specs[1].gain - 1.0).abs() < 1e-4);

        // Muting Overlay Track 1 silences ONLY Overlay Track 1 while Main Track keeps unity gain.
        state.toggle_track_muted(1);
        let gains = build_timeline_live_gains(&state);
        let main_gain = gains.iter().find(|&&(id, _)| id == main_id).unwrap().1;
        let over_gain = gains.iter().find(|&&(id, _)| id == over_id).unwrap().1;
        assert!((main_gain - 1.0).abs() < 1e-4);
        assert_eq!(over_gain, 0.0);

        // Hiding Overlay Track 1 (eye icon) silences its audio too (`videoeditor.dll` `0x181718625`),
        // while keeping Main Track audible and preserving Overlay Track 1's independent Mute flag.
        state.toggle_track_muted(1);
        state.toggle_track_hidden(1);
        assert!(!state.is_track_muted(1));
        let specs_hidden = build_timeline_audio_specs(&state);
        assert_eq!(specs_hidden.iter().find(|s| s.clip_id == over_id).unwrap().gain, 0.0);
        assert!((specs_hidden.iter().find(|s| s.clip_id == main_id).unwrap().gain - 1.0).abs() < 1e-4);
        let gains_hidden = build_timeline_live_gains(&state);
        let over_gain_hidden = gains_hidden.iter().find(|&&(id, _)| id == over_id).unwrap().1;
        let main_gain_hidden = gains_hidden.iter().find(|&&(id, _)| id == main_id).unwrap().1;
        assert_eq!(over_gain_hidden, 0.0);
        assert!((main_gain_hidden - 1.0).abs() < 1e-4);

        // Unhiding Overlay Track 1 immediately restores its audio gain to 1.0 (since Mute was off).
        state.toggle_track_hidden(1);
        let gains_restored = build_timeline_live_gains(&state);
        assert!((gains_restored.iter().find(|&&(id, _)| id == over_id).unwrap().1 - 1.0).abs() < 1e-4);

        // Hiding Main Track silences Main Track audio too (both specs and live gains = 0.0).
        state.toggle_track_hidden(0);
        assert_eq!(build_timeline_audio_specs(&state).iter().find(|s| s.clip_id == main_id).unwrap().gain, 0.0);
        assert_eq!(build_timeline_live_gains(&state).iter().find(|&&(id, _)| id == main_id).unwrap().1, 0.0);
    }

    #[test]
    fn timeline_selection_range_sliders_match_capcut_qml_and_svg_rea() {
        // Exact CapCut 10.0 `MainTimeLineSegment.qml` (L99, L1352, L1537, L1548, L1563) &
        // `VECreator.dll` `L-L.svg` (`0x958af90`), `R-L.svg` (`0x9591367`), `L-S.svg` (`0x958cd1b`).
        assert_eq!(TIMELINE_RANGE_SLIDER_W, 3.0);
        assert_eq!(TIMELINE_RANGE_SLIDER_BAR_H, 1.0);
        assert_eq!(TIMELINE_RANGE_SLIDER_RADIUS, 3);
        assert_eq!(TIMELINE_RANGE_SLIDER_DOT_COLOR, Color32::from_rgb(0xB2, 0xB2, 0xB2));

        // Main Track (`74px` height): 3px outer left/right caps + 1px top/bottom bars + 2px dot pitch.
        let main_clip = Rect::from_min_size(Pos2::new(180.0, 520.0), Vec2::new(220.0, 74.0));
        let mb = compute_timeline_selection_border_rects(main_clip);
        assert_eq!(mb.left_handle, Rect::from_min_size(Pos2::new(177.0, 520.0), Vec2::new(3.0, 74.0)));
        assert_eq!(mb.right_handle, Rect::from_min_size(Pos2::new(400.0, 520.0), Vec2::new(3.0, 74.0)));
        assert_eq!(mb.top_bar, Rect::from_min_size(Pos2::new(180.0, 520.0), Vec2::new(220.0, 1.0)));
        assert_eq!(mb.bottom_bar, Rect::from_min_size(Pos2::new(180.0, 593.0), Vec2::new(220.0, 1.0)));
        assert_eq!(mb.dot_step, 2.0);

        // Overlay Track (`50px` height): identical 3px outer left/right caps + 1px top/bottom bars + 2px dot pitch.
        let ov_clip = Rect::from_min_size(Pos2::new(210.0, 462.0), Vec2::new(220.0, 50.0));
        let ob = compute_timeline_selection_border_rects(ov_clip);
        assert_eq!(ob.left_handle, Rect::from_min_size(Pos2::new(207.0, 462.0), Vec2::new(3.0, 50.0)));
        assert_eq!(ob.right_handle, Rect::from_min_size(Pos2::new(430.0, 462.0), Vec2::new(3.0, 50.0)));
        assert_eq!(ob.top_bar.height(), 1.0);
        assert_eq!(ob.bottom_bar.height(), 1.0);
        assert_eq!(ob.dot_step, 2.0);

        // Compact track (`18px`, matching `L-XS.svg` `0x958a253`): tighter 1.5px dot pitch.
        let xs_clip = Rect::from_min_size(Pos2::new(180.0, 440.0), Vec2::new(100.0, 18.0));
        assert_eq!(compute_timeline_selection_border_rects(xs_clip).dot_step, 1.5);
    }

    #[test]
    fn timeline_clip_seam_right_margin_matches_capcut_shadow_bkg_rea() {
        // Exact CapCut 10.0 `MainTimeLineSegment.qml` L451 (`shadowBkg.anchors.rightMargin: 1`)
        // + `MainTimeLineSegmentVideo.qml` L1453-1454 (`frameContent.anchors.{left,right}Margin: 1`).
        assert_eq!(TIMELINE_CLIP_SEAM_RIGHT_MARGIN, 1.0);
        assert_eq!(TIMELINE_CLIP_FRAME_SIDE_MARGIN, 1.0);

        // Two contiguous clips at `t = 20.2s` across standard AND deep frame-zoom (`1500 px/s`):
        // must always leave an exact `1.0px` seam with zero rounding drift between Clip 1 & Clip 2.
        for pps in [10.89_f32, 48.0, 300.0, 1500.0] {
            let c1 = compute_timeline_clip_rect(180.0, 0.0, 20.2, pps, 520.0, 74.0);
            let c2 = compute_timeline_clip_rect(180.0, 20.2, 40.4, pps, 520.0, 74.0);
            assert!(
                ((c2.min.x - c1.max.x) - 1.0).abs() < 1e-4,
                "expected exact 1.0px seam at pps={pps}, got {}",
                c2.min.x - c1.max.x
            );
        }
    }

    #[test]
    fn timeline_playhead_auto_snapping_matches_capcut_adsorb_rea() {
        // Exact CapCut 10.0 `MainTimeLineCursorModelImpl::xToAdsorbedTime` (`0x182a09d40`) ->
        // `MainTimeLineAdsorbModelImpl::adsorbSegment` (`0x182b2e8e0`, `[0x18b0064f0] = 6.0` px).
        assert_eq!(TIMELINE_ADSORB_RADIUS_PX, 6.0);

        let mut st = EditorWorkspaceState::new_project("Snap Test", "C:/Drafts");
        let mid = st.add_imported_media(
            "clip.mp4".into(),
            "clip.mp4".into(),
            MediaAssetKind::Video,
            20.2,
            1080,
            1920,
            30.0,
            "07:19:00".into(),
        );
        let c1_id = st.add_media_to_timeline(mid, 0.0, 1.0, "07:19:01".into()).unwrap();
        // Move playhead to end of Clip 1 (`20.2s`) so clicking `+` appends Clip 2 at `20.2..40.4`.
        st.timeline_playhead_secs = 20.2;
        let c2_id = st.add_media_to_timeline(mid, 0.0, 1.0, "07:19:02".into()).unwrap();
        let ov_id = st
            .add_media_to_timeline_on_track(mid, 0.0, 0.5, 1, 8.0, true, "07:19:03".into())
            .unwrap();
        assert_ne!(c1_id, c2_id);
        assert_ne!(c2_id, ov_id);

        let mut ui_st = EditorUiState::default();
        let ctx = egui::Context::default();
        let origin_x = 180.0_f32;
        let pps = 38.0_f32; // Matches CapCut recording zoom (~47.6 phys px/s @ 125% DPI)
        let seam_x = origin_x + 20.2 * pps;

        // 1. Approaching seam from left: `6.5px` away does NOT snap; `6.0px..0px..+6.0px` locks
        //    dead-on `20.2s` and shows Clip 2 frame #0 (`src_time == 0.0`), then breaks at `+6.5px`.
        scrub_timeline_playhead(&mut st, &mut ui_st, origin_x, pps, seam_x - 6.5, &ctx);
        assert!((st.timeline_playhead_secs - 20.2).abs() > 0.1);
        assert_eq!(st.active_visible_video_clip_at(st.timeline_playhead_secs).unwrap().0.id, c1_id);

        for offset_px in [-6.0_f32, -3.0, -0.5, 0.0, 2.5, 6.0] {
            scrub_timeline_playhead(&mut st, &mut ui_st, origin_x, pps, seam_x + offset_px, &ctx);
            assert!(
                (st.timeline_playhead_secs - 20.2).abs() < 1e-9,
                "expected snap to 20.2 at offset {offset_px}px, got {}",
                st.timeline_playhead_secs
            );
            let (active, _) = st.active_visible_video_clip_at(st.timeline_playhead_secs).unwrap();
            assert_eq!(active.id, c2_id, "seam snap must display incoming Clip 2 frame #0");
            assert_eq!(
                timeline_clip_source_secs(
                    active.start_secs,
                    active.trim_in_secs,
                    active.trim_out_secs,
                    st.timeline_playhead_secs,
                ),
                0.0
            );
        }

        scrub_timeline_playhead(&mut st, &mut ui_st, origin_x, pps, seam_x + 6.5, &ctx);
        assert!(st.timeline_playhead_secs > 20.3);

        // 2. Also snaps to overlay clip start (`8.0s`) and end (`18.1s`) edges across tracks.
        let ov_start_x = origin_x + 8.0 * pps;
        scrub_timeline_playhead(&mut st, &mut ui_st, origin_x, pps, ov_start_x - 4.0, &ctx);
        assert!((st.timeline_playhead_secs - 8.0).abs() < 1e-9);
        let ov_end_x = origin_x + 18.1 * pps;
        scrub_timeline_playhead(&mut st, &mut ui_st, origin_x, pps, ov_end_x + 4.0, &ctx);
        assert!((st.timeline_playhead_secs - 18.1).abs() < 1e-9);

        // 3. High-zoom frame mode (`840 px/s`): seam snap still locks dead-on `20.2s` within `6px`.
        let zoom_seam_x = origin_x + 20.2 * 840.0;
        scrub_timeline_playhead(&mut st, &mut ui_st, origin_x, 840.0, zoom_seam_x - 5.0, &ctx);
        assert!((st.timeline_playhead_secs - 20.2).abs() < 1e-9);

        // 4. Turning `Auto snapping (N)` OFF disables playhead snapping completely.
        st.timeline.auto_snapping = false;
        scrub_timeline_playhead(&mut st, &mut ui_st, origin_x, pps, seam_x - 3.0, &ctx);
        let expected_free = 20.2 - f64::from(3.0 / pps);
        assert!((st.timeline_playhead_secs - expected_free).abs() < 1e-4);
    }

    #[test]
    fn timeline_playhead_hover_cursor_ignores_stationary_pass_matching_capcut_qml() {
        // Exact CapCut 10.0 `MainTimeLine.qml` (`cursorMouseArea` L1948-1972 `setHoverCursor`):
        // 1. Stationary mouse parked ahead of moving playhead during playback: stays Arrow (`false`)
        //    even while the playhead stem sweeps straight underneath it.
        let mut active = false;
        active = resolve_playhead_hover_cursor(active, false, false, true, false, false);
        assert!(!active);
        active = resolve_playhead_hover_cursor(active, true, false, true, false, false);
        assert!(!active, "stationary arrow must stay Arrow when playhead glides underneath");

        // 2. Actively moving mouse onto the playhead immediately activates `<|>`, stays active
        //    while resting on the stem, and reverts cleanly once mouse/playhead separates.
        active = resolve_playhead_hover_cursor(active, true, false, true, false, true);
        assert!(active);
        active = resolve_playhead_hover_cursor(active, true, false, true, false, false);
        assert!(active, "resting mouse on stem keeps <|> without flicker");
        active = resolve_playhead_hover_cursor(active, false, false, true, false, false);
        assert!(!active, "separating from stem reverts to Arrow");

        // 3. Pressing/dragging playhead locks `<|>` inside canvas X and retains `<|>` right after
        //    release while pointer remains on the stem, suppressed immediately by fold-line hover.
        active = resolve_playhead_hover_cursor(false, false, true, true, false, false);
        assert!(active);
        active = resolve_playhead_hover_cursor(active, true, false, true, false, false);
        assert!(active);
        assert!(!resolve_playhead_hover_cursor(active, true, true, true, true, true));
    }

    #[test]
    fn timeline_marquee_box_and_multiselect_match_capcut_qml_rea() {
        // Exact CapCut 10.0 `MainTimeLine.qml` L606 (`multiSelectMoveThreshold: 4`), `ScalableSelectBox`
        // (`Transparency_White_008` fill + `1px` `Transparency_White_012` border), and `boxSelectMouseDrag`.
        assert_eq!(TIMELINE_MARQUEE_THRESHOLD_PX, 4.0);
        assert_eq!(TIMELINE_MARQUEE_FILL_COLOR, Color32::from_rgba_unmultiplied(255, 255, 255, 21));
        assert_eq!(TIMELINE_MARQUEE_BORDER_COLOR, Color32::from_rgba_unmultiplied(255, 255, 255, 31));

        let anchor = Pos2::new(205.0, 451.0);
        // Sub-threshold drag (`< 4px` on either axis) stays inactive so a click still seeks playhead.
        assert_eq!(resolve_timeline_marquee_rect(anchor, Pos2::new(208.5, 456.0), false), None);
        assert_eq!(resolve_timeline_marquee_rect(anchor, Pos2::new(220.0, 454.5), false), None);

        // Once `>= 4px` on both axes, activates in any drag direction (top-left -> bottom-right OR bottom -> top).
        let box_dr = resolve_timeline_marquee_rect(anchor, Pos2::new(370.0, 555.0), false)
            .expect("marquee activates once |dx|>=4 && |dy|>=4");
        assert_eq!(box_dr, Rect::from_min_max(Pos2::new(205.0, 451.0), Pos2::new(370.0, 555.0)));

        let box_ul = resolve_timeline_marquee_rect(Pos2::new(350.0, 620.0), Pos2::new(260.0, 510.0), false)
            .expect("marquee supports upward/leftward drags");
        assert_eq!(box_ul, Rect::from_min_max(Pos2::new(260.0, 510.0), Pos2::new(350.0, 620.0)));

        // Hit-test selects ONLY clips whose visible clipped rect intersects the marquee box.
        let clips = [
            (1_u64, Rect::from_min_size(Pos2::new(182.0, 560.0), Vec2::new(180.0, 74.0))), // Main Track
            (2_u64, Rect::from_min_size(Pos2::new(280.0, 500.0), Vec2::new(180.0, 50.0))), // Track 1
            (3_u64, Rect::from_min_size(Pos2::new(305.0, 444.0), Vec2::new(180.0, 50.0))), // Track 2
        ];
        // Dragging over Track 2 + Track 1 selects `[2, 3]` and leaves Main Track `1` unselected.
        assert_eq!(collect_marquee_hit_clip_ids(box_dr, &clips, false, &[]), vec![2, 3]);
        // Upward drag from below Main Track across Main Track + Track 1 selects `[1, 2]`.
        assert_eq!(collect_marquee_hit_clip_ids(box_ul, &clips, false, &[]), vec![1, 2]);
        // Additive (`Ctrl`) preserves existing selection `[1]` while adding newly intersected `[2, 3]`.
        assert_eq!(collect_marquee_hit_clip_ids(box_dr, &clips, true, &[1]), vec![1, 2, 3]);
    }

    #[test]
    fn ai_clipper_footer_bar_matches_capcut_10_qml_and_rea() {
        // Exact CapCut 10.0 `LocalMediaImport2.qml:964-1054` (`roughCutEnter`) +
        // `AIClipperStatusBar.qml` + `AIClipperGradientButton.qml` + pixel verification (`336×40` bar).
        let content_rect = Rect::from_min_max(Pos2::new(7.0, 100.0), Pos2::new(344.0, 351.0));
        let layout = compute_ai_clipper_bar_layout(content_rect, 150.0, 51.0, 75.0, 29.0);

        // Starts 1px right of vertical sidebar divider (`x=8..344`, width=336), total container 41px.
        assert_eq!(layout.container_rect.min.x, 8.0);
        assert_eq!(layout.container_rect.width(), 336.0);
        assert_eq!(layout.container_rect.height(), 41.0);
        // Combined 2px `#1C1C1C` top separator (`1px` `aicutSeperator` + `1px` `AIClipperStatusBar` border).
        assert_eq!(layout.top_divider_rect.height(), 2.0);
        assert_eq!(layout.bar_rect.height(), 40.0);
        assert_eq!(layout.fill_rect.height(), 39.0);
        assert_eq!(AI_CLIPPER_DIVIDER_COLOR, Color32::from_rgb(0x1C, 0x1C, 0x1C));
        assert_eq!(AI_CLIPPER_BG, Color32::from_rgb(0x30, 0x30, 0x30));

        // Left group: `12px` leftMargin, `20×20` icon, `4px` spacing -> title at `relX = 36`.
        assert_eq!(layout.icon_rect.min.x - layout.bar_rect.min.x, 12.0);
        assert_eq!(layout.icon_rect.size(), Vec2::splat(20.0));
        assert_eq!(layout.title_pos.x - layout.bar_rect.min.x, 36.0);

        // Right CTA button (`AIClipperGradientButton`): `h=22`, `r=4`, `rightMargin=12`, `relY=9`.
        assert_eq!(layout.start_btn_rect.size(), Vec2::new(87.0, 22.0));
        assert_eq!(layout.bar_rect.max.x - layout.start_btn_rect.max.x, 12.0);
        assert_eq!(layout.start_btn_rect.min.y - layout.bar_rect.min.y, 9.0);

        // `"Try free"` pill badge: `topMargin=5`, `rightMargin=12` (flush with button right edge!), `35×11`, `r=3`.
        assert_eq!(layout.free_badge_rect.size(), Vec2::new(35.0, 11.0));
        assert_eq!(layout.free_badge_rect.max.x, layout.start_btn_rect.max.x);
        assert_eq!(layout.free_badge_rect.min.y - layout.bar_rect.min.y, 5.0);

        // Middle description box sits with exact `16px` spacing on both sides (`relX=103..221`).
        assert_eq!(layout.desc_bounds.min.x - layout.bar_rect.min.x, 103.0);
        assert_eq!(layout.start_btn_rect.min.x - layout.desc_bounds.max.x, 16.0);

        // Exact 5-stop button gradient & 2-stop `"Try free"` gradient endpoints + hover/press overlays.
        assert_eq!(sample_vertical_gradient(&AI_CLIPPER_BUTTON_GRADIENT, 0.0), Color32::from_rgb(0x57, 0xD5, 0xFF));
        assert_eq!(sample_vertical_gradient(&AI_CLIPPER_BUTTON_GRADIENT, 0.5), Color32::from_rgb(0x00, 0xE1, 0xEC));
        assert_eq!(sample_vertical_gradient(&AI_CLIPPER_BUTTON_GRADIENT, 1.0), Color32::from_rgb(0x18, 0xE9, 0xC7));
        assert_eq!(sample_vertical_gradient(&AI_CLIPPER_FREE_BADGE_GRADIENT, 0.0), Color32::from_rgb(0xA8, 0x75, 0xFF));
        assert_eq!(sample_vertical_gradient(&AI_CLIPPER_FREE_BADGE_GRADIENT, 1.0), Color32::from_rgb(0x6D, 0x8C, 0xFF));
        assert_eq!(composite_white_overlay(Color32::from_rgb(0x00, 0xE1, 0xEC), 0x33), Color32::from_rgb(0x33, 0xE7, 0xF0));
    }

    #[test]
    fn player_timecode_layout_and_colors_match_capcut_10_qml_and_rea() {
        // Exact CapCut 10.0 `Player.qml:622` + `ControlItem.qml:124-188` + `FusionUI.dll` REA:
        // - `leftMargin = 8`, `spacing = 4` on both sides of `/`, `AudioIndicatorIcon leftMargin = 8` (+4 spacing = 12)
        // - `progressText` (`11px` tabular) `#00C1CD`, `sepLine` (`12px` taller default font) `#404040` (`#1FFFFFFF` over `#262626`),
        //   `totalTextEntity` (`11px` tabular) `#E0E0E0`; disabled uses `#343435` while `/` stays `#404040`.
        let ctrl_rect = Rect::from_min_max(Pos2::new(400.0, 360.0), Pos2::new(860.0, 396.0));
        let layout = compute_player_timecode_layout(ctrl_rect, 64.7, 4.3);

        assert_eq!(layout.cur_pos, Pos2::new(408.0, 378.0));
        assert_eq!(layout.sep_pos, Pos2::new(477.0, 378.0)); // relX = 77 matching CapCut screenshot
        assert_eq!(layout.tot_pos, Pos2::new(485.0, 378.0)); // relX = 85 matching CapCut screenshot
        assert_eq!(layout.meter_x, 562.0); // tot_x(485) + slot_w(64.7) + 12.0 -> 562

        let (cur_en, sep_en, tot_en) = resolve_player_timecode_colors(true);
        assert_eq!(cur_en, Color32::from_rgb(0x00, 0xC1, 0xCD));
        assert_eq!(sep_en, Color32::from_rgb(0x40, 0x40, 0x40));
        assert_eq!(tot_en, Color32::from_rgb(0xE0, 0xE0, 0xE0));

        let (cur_dis, sep_dis, tot_dis) = resolve_player_timecode_colors(false);
        assert_eq!(cur_dis, Color32::from_rgb(0x34, 0x34, 0x35));
        assert_eq!(sep_dis, Color32::from_rgb(0x40, 0x40, 0x40));
        assert_eq!(tot_dis, Color32::from_rgb(0x34, 0x34, 0x35));

        assert_eq!(PLAYER_TIMECODE_FONT_PX, 11.0);
        assert_eq!(PLAYER_TIMECODE_SEP_FONT_PX, 12.0);
    }

    #[test]
    fn player_right_controls_layout_zoom_quality_and_ratio_match_capcut_10_rea() {
        // Exact CapCut 10.0 `Player.qml:623` + `ControlItem.qml:199-617` + screenshot pixel check:
        // Inside `174px` strip ending at `x=174`, `rightMargin=8` -> `fullscreen` `152..166`,
        // `vLine` `143..144`, `[Ratio]` `108..135` (`w=27, h=12`), `scale` `72..100` (`28×28`),
        // `[Full]` `45..64` (`w=19, h=12`), `safeArea` `13..37` (`24×24`).
        let ctrl_rect = Rect::from_min_max(Pos2::new(0.0, 0.0), Pos2::new(174.0, 36.0));
        let layout = compute_player_right_controls_layout(ctrl_rect, true, 15.0, 23.0);

        assert_eq!(layout.fullscreen_rect.min.x, 152.0);
        assert_eq!(layout.fullscreen_rect.width(), 14.0);
        assert_eq!(layout.fullscreen_rect.height(), 14.0);
        assert_eq!(layout.vline_rect.min.x, 143.0);
        assert_eq!(layout.vline_rect.size(), Vec2::new(1.0, 8.0));
        assert_eq!(PLAYER_VLINE_COLOR, Color32::from_rgb(0x29, 0x29, 0x2D));
        assert_eq!(layout.ratio_rect.min.x, 108.0);
        assert_eq!(layout.ratio_rect.size(), Vec2::new(27.0, 12.0));
        assert_eq!(layout.zoom_rect.min.x, 72.0);
        assert_eq!(layout.zoom_rect.size(), Vec2::new(28.0, 28.0));
        assert_eq!(layout.quality_rect.min.x, 45.0);
        assert_eq!(layout.quality_rect.size(), Vec2::new(19.0, 12.0));
        let safe = layout.safe_area_rect.expect("portrait timeline shows safe-area button");
        assert_eq!(safe.min.x, 13.0);
        assert_eq!(safe.size(), Vec2::new(24.0, 24.0));
        // Exact 8px spacing between every pair of right-side controls.
        assert_eq!(layout.fullscreen_rect.min.x - layout.vline_rect.max.x, 8.0);
        assert_eq!(layout.vline_rect.min.x - layout.ratio_rect.max.x, 8.0);
        assert_eq!(layout.ratio_rect.min.x - layout.zoom_rect.max.x, 8.0);
        assert_eq!(layout.zoom_rect.min.x - layout.quality_rect.max.x, 8.0);
        assert_eq!(layout.quality_rect.min.x - safe.max.x, 8.0);

        // Landscape/empty hides `safeAreaBtn` cleanly without shifting the other 4 controls.
        let landscape_layout = compute_player_right_controls_layout(ctrl_rect, false, 15.0, 23.0);
        assert!(landscape_layout.safe_area_rect.is_none());
        assert_eq!(landscape_layout.quality_rect, layout.quality_rect);
        assert_eq!(landscape_layout.leftmost_x(), 45.0);

        // `VECreator.dll` `0x22d11b5` exact `canvasInfoLabel` mapping.
        assert_eq!(player_canvas_ratio_badge_label("Original"), "Ratio");
        assert_eq!(player_canvas_ratio_badge_label("Custom"), "Custom");
        assert_eq!(player_canvas_ratio_badge_label("16:9"), "16:9");
        assert_eq!(player_canvas_ratio_badge_label("2.35:1"), "2.35");
        assert_eq!(player_canvas_ratio_badge_label("1.85:1"), "1.85");
        assert_eq!(player_canvas_ratio_badge_label("5.8-inch"), "5.8\"");
        assert_eq!(player_canvas_ratio_badge_label("9:16"), "9:16");
        assert_eq!(player_canvas_ratio_badge_label("1:1"), "1:1");

        // `ControlItem.qml:371-375, 424-427, 500-503` Player zoom bounds (`50..=400`) & `±5%` snap to `100%`.
        let mut zoom = PlayerZoomPct::default();
        assert_eq!(zoom.get(), 100.0);
        zoom.set(94.0);
        zoom.step(PlayerZoomPct::BUTTON_STEP); // 94 + 10 = 104 -> within ±5 of 100 -> snaps to 100!
        assert_eq!(zoom.get(), 100.0);
        zoom.step(PlayerZoomPct::BUTTON_STEP);
        assert_eq!(zoom.get(), 110.0);
        zoom.set(450.0);
        assert_eq!(zoom.get(), 400.0);
        zoom.set(10.0);
        assert_eq!(zoom.get(), 50.0);
        zoom.reset();
        assert_eq!(zoom.get(), 100.0);

        // Playback quality resolution scaling (`Full=100%, High=75%, Medium=50%, Low=25%`).
        assert_eq!(apply_playback_quality_dims((800, 600), PlayerPlaybackQuality::Full), (800, 600));
        assert_eq!(apply_playback_quality_dims((800, 600), PlayerPlaybackQuality::High), (600, 450));
        assert_eq!(apply_playback_quality_dims((800, 600), PlayerPlaybackQuality::Medium), (400, 300));
        assert_eq!(apply_playback_quality_dims((800, 600), PlayerPlaybackQuality::Low), (200, 150));

        // Zoomed frame rect scales around canvas center; mismatched aspect media fits without stretching.
        let canvas = Rect::from_min_size(Pos2::new(100.0, 50.0), Vec2::new(400.0, 400.0));
        let (r100, _) = compute_player_frame_rect_zoomed(canvas, 9.0, 16.0, 1.0, 1.0);
        let (r200, _) = compute_player_frame_rect_zoomed(canvas, 9.0, 16.0, 2.0, 1.0);
        assert!((r200.width() - r100.width() * 2.0).abs() <= 2.0);
        assert!((r200.center().x - canvas.center().x).abs() <= 1.0);
        let wide_canvas = Rect::from_min_size(Pos2::ZERO, Vec2::new(320.0, 180.0));
        let fit_9_16 = fit_media_rect_in_canvas(wide_canvas, 1080.0, 1920.0);
        assert!((fit_9_16.height() - 180.0).abs() < 1e-3);
        assert!((fit_9_16.width() - 101.25).abs() < 1e-2);

        // Exact CapCut 10.0 `LVMenuWithTitle` + `LVCheckMenuItem` Social Media Preview popup layout:
        // `262×201`, `titleHeight=44`, 3×`36px` platform rows (icon `+14`, text `+42`),
        // single divider at `+158` ONLY before `None` (`+161`, text `+14`), cyan `✓` on right (`+242`).
        let pop = compute_player_safe_area_popup_layout(Pos2::new(100.0, 200.0));
        assert_eq!(pop.size, Vec2::new(262.0, 201.0));
        assert_eq!(pop.title_pos, Pos2::new(114.0, 216.5));
        assert_eq!(pop.subtitle_pos, Pos2::new(114.0, 233.0));
        assert_eq!(pop.subtitle_max_w, 234.0);
        assert_eq!(pop.platform_rows[0].min.y, 248.0);
        assert_eq!(pop.platform_rows[0].height(), 36.0);
        assert_eq!(pop.platform_rows[1].min.y, 284.0);
        assert_eq!(pop.platform_rows[2].min.y, 320.0);
        assert_eq!(pop.divider_y, 358.0);
        assert_eq!(pop.none_row.min.y, 361.0);
        assert_eq!(pop.none_row.height(), 36.0);
        assert_eq!(pop.icon_x, 114.0);
        assert_eq!(pop.platform_text_x, 142.0);
        assert_eq!(pop.none_text_x, 114.0);
        assert_eq!(pop.check_center_x, 342.0);

        // Tooltip sits cleanly below in top-docked layout and cleanly above near window bottom.
        let win = Rect::from_min_size(Pos2::ZERO, Vec2::new(1280.0, 720.0));
        let top_btn = Rect::from_min_size(Pos2::new(600.0, 380.0), Vec2::splat(24.0));
        let bot_btn = Rect::from_min_size(Pos2::new(1100.0, 690.0), Vec2::splat(24.0));
        assert_eq!(player_bar_tooltip_anchor(top_btn, win).y + 11.0, top_btn.max.y + 6.0);
        assert_eq!(player_bar_tooltip_anchor(bot_btn, win).y + 11.0 + 18.0, bot_btn.min.y - 6.0);

        // Exact CapCut 10.0 `LVMenu` + `VEShortcutMenuItem` Playback quality popup (`334×192`, `row_h=46`,
        // left centered cyan check `+23`, two-line text `+42` with `14.5`/`32.0` offsets).
        let qpop = compute_player_quality_popup_layout(Pos2::new(100.0, 200.0));
        assert_eq!(qpop.size, Vec2::new(334.0, 192.0));
        assert_eq!(qpop.rows[0].min.y, 204.0);
        assert_eq!(qpop.rows[0].height(), 46.0);
        assert_eq!(qpop.rows[1].min.y, 250.0);
        assert_eq!(qpop.rows[2].min.y, 296.0);
        assert_eq!(qpop.rows[3].min.y, 342.0);
        assert_eq!(qpop.check_center_x, 123.0);
        assert_eq!(qpop.text_x, 142.0);
        assert_eq!(qpop.title_offset_y, 14.5);
        assert_eq!(qpop.subtext_offset_y, 32.0);

        // Exact CapCut 10.0 `MiniMapView` (`EditPanel.qml:115-145` + `VECreator.dll` `0x1823c0680`/
        // `0x1823c0750`): hidden at <=100%, `36×64` for `9:16` video (`64×36` for `16:9`) at
        // `rightMargin=8, bottomMargin=8`, inner teal scope matches visible viewport ratio (`26×34`
        // for a `320×420` panel viewing a `9:16` frame at `1.88x` zoom).
        let pcanvas = Rect::from_min_size(Pos2::new(100.0, 50.0), Vec2::new(320.0, 420.0));
        let (frame_1x, _) = compute_player_frame_rect_zoomed(pcanvas, 1080.0, 1920.0, 1.0, 1.0);
        assert!(compute_player_minimap_layout(pcanvas, frame_1x, 1.0, Vec2::ZERO).is_none());
        let (frame_188x, _) = compute_player_frame_rect_zoomed(pcanvas, 1080.0, 1920.0, 1.88, 1.0);
        let mm = compute_player_minimap_layout(pcanvas, frame_188x, 1.88, Vec2::ZERO)
            .expect("minimap must be visible when zoom > 100%");
        assert_eq!(mm.global_rect.size(), Vec2::new(36.0, 64.0));
        assert_eq!(mm.global_rect.max.x, pcanvas.max.x - 8.0);
        assert_eq!(mm.global_rect.max.y, pcanvas.max.y - 8.0);
        assert_eq!(mm.scope_rect.size(), Vec2::new(26.0, 34.0));
        assert!((mm.scope_rect.center().x - mm.global_rect.center().x).abs() <= 1.0);
        let mm_br =
            compute_player_minimap_layout(pcanvas, frame_188x, 1.88, Vec2::new(1.0, 1.0)).unwrap();
        assert_eq!(mm_br.scope_rect.max, mm_br.global_rect.max);
        let (land_frame, _) = compute_player_frame_rect_zoomed(pcanvas, 1920.0, 1080.0, 2.0, 1.0);
        let mm_land = compute_player_minimap_layout(pcanvas, land_frame, 2.0, Vec2::ZERO).unwrap();
        assert_eq!(mm_land.global_rect.size(), Vec2::new(64.0, 36.0));

        // Zoom popup opens BELOW button by default (`ControlItem.qml:343-349`) and flips ABOVE near bottom.
        let z_top = compute_player_zoom_popup_pos(top_btn, win);
        assert_eq!(z_top.y, top_btn.max.y);
        let z_bot = compute_player_zoom_popup_pos(bot_btn, win);
        assert_eq!(z_bot.y, bot_btn.min.y - 37.0);

        // Exact CapCut 10.0 `RatioSelectMenu.qml` + `PopupItem.qml` + `LVMenu.qml` (`180×320`,
        // `11 × 28px` rows, `1px` dividers at `+61` & `+202`, `check_x=+12`, `text_x=+34`, `preview_cx=-26`).
        let rpop = compute_player_ratio_popup_layout(bot_btn, win);
        assert_eq!(rpop.popup_rect.size(), Vec2::new(180.0, 320.0));
        assert_eq!(rpop.divider_ys[0] - rpop.popup_rect.min.y, 61.0);
        assert_eq!(rpop.divider_ys[1] - rpop.popup_rect.min.y, 202.0);
        assert_eq!(rpop.check_x - rpop.popup_rect.min.x, 12.0);
        assert_eq!(rpop.text_x - rpop.popup_rect.min.x, 34.0);
        assert_eq!(rpop.popup_rect.max.x - rpop.preview_cx, 26.0);
        assert_eq!(rpop.row_rects[0].height(), 28.0);
        assert_eq!(rpop.row_rects[10].max.y, rpop.popup_rect.max.y - 5.0);
        assert_eq!(PLAYER_RATIO_MENU_ITEMS.len(), 11);
        assert_eq!(PLAYER_RATIO_MENU_ITEMS[10], ("1:1", Some((16.0, 16.0))));

        // Exact CapCut 10.0 `FullScreenToolBar.qml` + `VECreator.dll` (`0x1823ce924`: `66px`
        // bottom margin, `577×44` centered floating bar, `28×28` play & quit buttons, `#E6070709`).
        let screen = Rect::from_min_size(Pos2::ZERO, Vec2::new(1920.0, 1080.0));
        let fs = compute_fullscreen_toolbar_layout(screen, 62.0, 5.0, 62.0);
        assert_eq!(fs.bar_rect.size(), Vec2::new(577.0, 44.0));
        assert_eq!(screen.max.y - fs.bar_rect.max.y, 66.0);
        assert!((fs.bar_rect.center().x - screen.center().x).abs() <= 0.5);
        assert_eq!(fs.play_rect.min.x - fs.bar_rect.min.x, 8.0);
        assert_eq!(fs.play_rect.size(), Vec2::splat(28.0));
        assert_eq!(fs.bar_rect.max.x - fs.quit_rect.max.x, 8.0);
        assert_eq!(fs.quit_rect.size(), Vec2::splat(28.0));
        assert_eq!(fs.quit_rect.min.x - (fs.sep2_x + 1.0), 8.0);
        assert_eq!(fs.track_rect.height(), 2.0);
        assert!(fs.track_rect.width() > 250.0);
        assert_eq!(FULLSCREEN_TOOLBAR_BG_RGBA, [0x07, 0x07, 0x09, 0xE6]);
        assert_eq!(FULLSCREEN_TOOLBAR_HIDE_TIMEOUT_SECS, 1.0);
    }

    #[test]
    fn empty_media_import_and_genai_cards_match_capcut_10_qml_and_rea() {
        // Exact CapCut 10.0 `LocalMediaImport2.qml:2933-3453` + `SubtitlesImportItem.qml` + `GenAiButton.qml`
        // inside `470×325` Media panel (`body 283px`, `12px` inset -> `inner 325×259px`).
        let inner = Rect::from_min_size(Pos2::new(133.0, 62.0), Vec2::new(325.0, 259.0));
        let layout = compute_empty_media_import_layout(inner);

        // `barImportViewBtn2`: `325×138px`, `41px` divider band (`12 + 14 + 15`), `80px` 3 bottom cards.
        assert_eq!(layout.import_rect.width(), 325.0);
        assert_eq!(layout.import_rect.height(), 138.0);
        assert_eq!(layout.card_rects[0].min.y - layout.import_rect.max.y, 41.0);
        assert_eq!(layout.card_rects[0].height(), 80.0);
        assert_eq!(layout.divider_cy - layout.import_rect.max.y, 19.0);
        assert_eq!(layout.card_rects[0].min.y - layout.divider_cy, 22.0);

        // 3 equal-width cards flush with `import_rect` left & right edges, exact `7px` gaps.
        assert_eq!(layout.card_rects[0].min.x, inner.min.x);
        assert_eq!(layout.card_rects[1].min.x - layout.card_rects[0].max.x, 7.0);
        assert_eq!(layout.card_rects[2].min.x - layout.card_rects[1].max.x, 7.0);
        assert_eq!(layout.card_rects[2].max.x, inner.max.x);

        // Exact QML & `FusionUI.dll` tokens (`CutLine height: 2`, `Record buttonTextTopMargin: 3` vs `6`).
        assert_eq!(EMPTY_MEDIA_CUTLINE_HEIGHT, 2.0);
        assert_eq!(EMPTY_MEDIA_CUTLINE_COLOR, Color32::from_rgb(0x37, 0x37, 0x37));
        assert_eq!(EMPTY_MEDIA_IMPORT_TITLE_FG, Color32::from_rgb(0xE0, 0xE0, 0xE0));
        assert_eq!(EMPTY_MEDIA_IMPORT_SUB_FG, Color32::from_rgb(0x94, 0x94, 0x94));
        assert_eq!(EMPTY_MEDIA_DIVIDER_TEXT_FG, Color32::from_rgb(0x7A, 0x7A, 0x7A));
        assert_eq!(GENAI_CARD_HOVER_BG, Color32::from_rgb(0x33, 0x33, 0x37));
        assert_eq!(GENAI_CARD_LABEL_FG, Color32::from_rgb(0xCC, 0xCC, 0xCC));
        assert_eq!(GENAI_CARD_TEXT_TOP_MARGIN_DEFAULT, 6.0);
        assert_eq!(GENAI_CARD_TEXT_TOP_MARGIN_RECORD, 3.0);
    }

    #[test]
    fn media_import_popup_matches_capcut_10_add_asset_source_menu_rea() {
        // Exact CapCut 10.0 `AddAssetSourceMenu.qml` + `LVPopupMenu.qml` + `LVMenu.qml`
        // + `LVMenuItem.qml` + `VEShortcutMenuItem.qml` + `LocalMediaImport2.qml`.
        let dropzone = Rect::from_min_size(Pos2::new(133.0, 62.0), Vec2::new(325.0, 138.0));
        let pop_pos = compute_media_import_popup_pos_for_dropzone(dropzone);
        // `point = (width/2, height/2)`, `x = point.x - 182/2`, `y = point.y + 5`.
        assert_eq!(pop_pos, Pos2::new(205.0, 136.0));

        let layout = compute_media_import_popup_layout(pop_pos);
        assert_eq!(layout.pop_rect.width(), 182.0);
        assert_eq!(layout.pop_rect.height(), 64.0);
        assert_eq!(MEDIA_IMPORT_POPUP_RADIUS, 8);

        // 2 rows: `6px` side padding (`170px` wide), `4px` top/bottom padding (`28px` each),
        // `24px` hover pills with `4px` vertical spacing (`menuSpacing: 4`).
        assert_eq!(layout.rows[0].hit_rect.width(), 170.0);
        assert_eq!(layout.rows[0].hit_rect.height(), 28.0);
        assert_eq!(layout.rows[0].hit_rect.min.y - layout.pop_rect.min.y, 4.0);
        assert_eq!(layout.rows[1].hit_rect.min.y - layout.rows[0].hit_rect.max.y, 0.0);
        assert_eq!(layout.rows[0].hover_rect.height(), 24.0);
        assert_eq!(layout.rows[1].hover_rect.min.y - layout.rows[0].hover_rect.max.y, 4.0);

        // `18×18` icon at `contentPadding (6) + itemPadding (8) = +14px`, text at `+14 + 18 + 8 = +40px`.
        assert_eq!(layout.rows[0].icon_rect.width(), 18.0);
        assert_eq!(layout.rows[0].icon_rect.height(), 18.0);
        assert_eq!(layout.rows[0].icon_rect.min.x - layout.pop_rect.min.x, 14.0);
        assert_eq!(layout.rows[0].text_pos.x - layout.pop_rect.min.x, 40.0);
        assert_eq!(layout.rows[1].icon_rect.min.x - layout.pop_rect.min.x, 14.0);
        assert_eq!(layout.rows[1].text_pos.x - layout.pop_rect.min.x, 40.0);

        // Compact toolbar `+ Import` anchor (`LocalMediaImport2.qml:2603-2605`: `point.x, point.y + 10`).
        let tb_btn = Rect::from_min_size(Pos2::new(133.0, 56.0), Vec2::new(66.0, 24.0));
        assert_eq!(
            compute_media_import_popup_pos_for_toolbar(tb_btn),
            Pos2::new(133.0, 90.0)
        );
    }

    #[test]
    fn media_marquee_and_multi_drag_badge_and_ghosts_match_capcut_10_rea() {
        // 1. Marquee box selection (`VECollectionView` `selectedBox`: `4px` move threshold,
        //    `LVColor.White0A` fill / `LVColor.White1A` border, visible-order intersection, `Ctrl` additive).
        let card1 = Rect::from_min_size(Pos2::new(133.0, 146.0), Vec2::new(120.0, 98.0));
        let card2 = Rect::from_min_size(Pos2::new(269.0, 146.0), Vec2::new(120.0, 98.0));
        let entries = [(1_u64, card1), (2_u64, card2)];
        let box_one = Rect::from_min_max(Pos2::new(191.0, 220.0), Pos2::new(255.0, 280.0));
        assert_eq!(
            compute_media_marquee_selected_ids(box_one, &entries, false, &[]),
            vec![1]
        );
        let box_two = Rect::from_min_max(Pos2::new(191.0, 181.0), Pos2::new(374.0, 280.0));
        assert_eq!(
            compute_media_marquee_selected_ids(box_two, &entries, false, &[]),
            vec![1, 2]
        );
        assert_eq!(
            compute_media_marquee_selected_ids(box_one, &entries, true, &[2]),
            vec![2, 1]
        );

        // 2. Floating multi-drag cover count badge (`DragEffect.qml:83-99`: `20×20` `#00C1CD` circle
        //    overlapping cover top-right corner at `(cover.max.x - 2, cover.min.y + 2)`).
        let cover = compute_media_drag_preview_rect(Pos2::new(180.0, 312.0));
        let badge = compute_media_drag_badge_rect(cover);
        assert_eq!(badge.width(), 20.0);
        assert_eq!(badge.height(), 20.0);
        assert_eq!(badge.center(), Pos2::new(cover.max.x - 2.0, cover.min.y + 2.0));

        // 3. Side-by-side Timeline multi-drag ghost bars (`1px` gap) & main-track placeholders (`0px` seam).
        let ghosts = compute_multi_drag_segment_rects(147.0, 428.0, 50.0, &[20.2, 20.2], 6.188, 1.0);
        assert_eq!(ghosts.len(), 2);
        assert_eq!(ghosts[0].height(), 50.0);
        assert_eq!(ghosts[1].min.x - ghosts[0].max.x, 1.0);
        let slots = compute_multi_drag_segment_rects(184.0, 492.0, 48.0, &[20.2, 20.2], 6.188, 0.0);
        assert_eq!(slots.len(), 2);
        assert_eq!(slots[0].height(), 48.0);
        assert_eq!(slots[1].min.x, slots[0].max.x);
    }

    #[test]
    fn track_lock_hide_mute_overlays_hover_and_tooltips_match_capcut_10_rea() {
        let canvas_clip = Rect::from_min_max(Pos2::new(124.0, 420.0), Pos2::new(920.0, 680.0));
        let lane = Rect::from_min_size(Pos2::new(124.0, 500.0), Vec2::new(796.0, 76.0));
        let origin_x = 184.0; // `Cover` ends at `176.0` (`rightMargin: 8`)

        // 1. Hide overlay (`MainTimeLineTrack.qml` L50-60): `LVColor.Black1` `#1B1B1C @ 0.8`,
        //    `anchors.leftMargin: -4` -> starts at `180.0` (leaving `Cover` untouched!) across full lane.
        let hide_rect = compute_track_hide_overlay_rect(lane, origin_x, canvas_clip).expect("hide rect");
        assert_eq!(hide_rect.min.x, 180.0);
        assert_eq!(hide_rect.max.x, canvas_clip.max.x);
        assert_eq!(hide_rect.min.y, lane.min.y);
        assert_eq!(hide_rect.max.y, lane.max.y);
        assert_eq!(track_hide_overlay_color().a(), 204);

        // 2. Lock diagonal stripe overlay (`MainTimeLineTrack.qml` L62-78): starts at `origin_x` (`00:00`),
        //    stops `12px` inside right edge, `height = lane.height() - 4` (`72px`) centered in lane.
        let lock_rect = compute_track_lock_stripe_rect(lane, origin_x, canvas_clip).expect("lock rect");
        assert_eq!(lock_rect.min.x, origin_x);
        assert_eq!(lock_rect.max.x, canvas_clip.max.x - 12.0);
        assert_eq!(lock_rect.height(), 72.0);
        assert_eq!(lock_rect.center().y, lane.center().y);

        // 3. Track Header `QUIButton` circular hover mask (`radius: 8` = `16×16`) & exact tooltips
        //    (`TimeLineTrackHeader.qml` L155-338: Mute tooltip suppressed when Hidden).
        assert_eq!(TRACK_HEADER_HOVER_CIRCLE_RADIUS, 8.0);
        assert_eq!(TRACK_HEADER_TIP_ANCHOR_Y_OFFSET + 11.0, 14.0);
        assert_eq!(track_header_hover_mask_color().a(), 0x14);
        assert_eq!(resolve_track_header_button_tooltip(1, false, false, false, false), Some("Lock track"));
        assert_eq!(resolve_track_header_button_tooltip(1, true, false, false, false), Some("Unlock track"));
        assert_eq!(resolve_track_header_button_tooltip(2, false, false, false, false), Some("Hide track"));
        assert_eq!(resolve_track_header_button_tooltip(2, false, true, false, false), Some("Show track"));
        assert_eq!(resolve_track_header_button_tooltip(3, false, false, false, false), Some("Mute track"));
        assert_eq!(resolve_track_header_button_tooltip(3, false, false, true, false), Some("Unmute track"));
        assert_eq!(resolve_track_header_button_tooltip(3, false, true, false, false), None);
        assert_eq!(resolve_track_header_button_tooltip(4, false, false, false, false), Some("Track settings"));
        assert_eq!(resolve_track_header_button_tooltip(4, false, false, false, true), None);

        // 4. Dragging media over a locked Main Track refuses `ExistingTrack(0)` and inserts overlay track 1.
        let mut st = EditorWorkspaceState::new_project("1213", "C:/Drafts");
        let m1 = st.add_imported_media(
            "C:/Videos/a.mp4".to_owned(),
            "a.mp4".to_owned(),
            MediaAssetKind::Video,
            10.0,
            1080,
            1920,
            30.0,
            "12:00:00".to_owned(),
        );
        st.add_media_to_timeline_on_track(m1, 0.0, 1.0, 0, 0.0, false, "12:00:01".to_owned());
        st.toggle_track_locked(0);
        let panel_rect = Rect::from_min_size(Pos2::new(0.0, 400.0), Vec2::new(926.0, 300.0));
        let tb_rect = Rect::from_min_size(Pos2::new(0.0, 400.0), Vec2::new(926.0, 34.0));
        let canvas = compute_timeline_canvas_layout(panel_rect, tb_rect, 0.0, false);
        let stack = compute_timeline_track_stack(panel_rect, &canvas, 74.0, 0, 0.0, 0.0);
        let target = compute_timeline_drag_target(
            Pos2::new(260.0, stack.main.lane.center().y),
            origin_x,
            10.0,
            5.0,
            &stack,
            &st,
        );
        assert!(
            matches!(target, TimelineDragTarget::InsertOverlayTrack { insert_track_index: 1, .. }),
            "locked main track must not accept drops: got {target:?}"
        );
    }

    #[test]
    fn live_editor_shortcuts_dispatch_and_respect_custom_rebindings() {
        let mut state = EditorWorkspaceState::new_project("1213", "C:/Drafts");
        let mid = state.add_imported_media(
            "C:/Videos/test.mp4".to_owned(),
            "test.mp4".to_owned(),
            MediaAssetKind::Video,
            20.0,
            1080,
            1920,
            30.0,
            "13:30:00".to_owned(),
        );
        let clip_id = state
            .add_media_to_timeline(mid, 0.0, 1.0, "13:30:01".to_owned())
            .unwrap();
        state.timeline_playhead_secs = 8.0;

        let mut ui_state = EditorUiState::default();
        let ctx = egui::Context::default();

        // 1. Default `C` triggers `Split` at 8.0s -> 2 clips.
        let press_c = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::C,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let mut o1 = ctx.run_ui(press_c.clone(), |ui| {
            dispatch_editor_shortcuts(ui, &mut state, &mut ui_state);
        });
        o1.textures_delta.clear();
        assert_eq!(state.timeline_clips.len(), 2);

        // 2. Rebind `tl_split` to `Ctrl+K` in active preset: plain `C` no longer splits, `Ctrl+K` does!
        ui_state.shortcuts_state.saved_presets[0]
            .set("tl_split", vec!["Ctrl".to_owned(), "K".to_owned()]);
        state.timeline_playhead_secs = 14.0;
        let mut o2 = ctx.run_ui(press_c, |ui| {
            dispatch_editor_shortcuts(ui, &mut state, &mut ui_state);
        });
        o2.textures_delta.clear();
        assert_eq!(state.timeline_clips.len(), 2);

        let press_ctrl_k = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::K,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::CTRL,
            }],
            ..Default::default()
        };
        let mut o3 = ctx.run_ui(press_ctrl_k, |ui| {
            dispatch_editor_shortcuts(ui, &mut state, &mut ui_state);
        });
        o3.textures_delta.clear();
        assert_eq!(state.timeline_clips.len(), 3);

        // 3. `V` toggles clip deactivation and sets audio spec gain to 0.0 cleanly.
        state.select_single_timeline_clip(clip_id);
        let press_v = egui::RawInput {
            events: vec![egui::Event::Key {
                key: egui::Key::V,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: egui::Modifiers::NONE,
            }],
            ..Default::default()
        };
        let mut o4 = ctx.run_ui(press_v, |ui| {
            dispatch_editor_shortcuts(ui, &mut state, &mut ui_state);
        });
        o4.textures_delta.clear();
        assert!(state.timeline_clips.iter().find(|c| c.id == clip_id).unwrap().disabled);
        let spec_gain = build_timeline_audio_specs(&state)
            .into_iter()
            .find(|s| s.clip_id == clip_id)
            .unwrap()
            .gain;
        assert_eq!(spec_gain, 0.0);
    }

    #[test]
    fn player_edit_control_geometry_and_snapping_match_capcut_rea() {
        let base_rect = Rect::from_min_size(Pos2::new(100.0, 40.0), Vec2::new(288.0, 512.0));

        // 1. Exact `EditControl.qml` handle geometry (unrotated & rotated -15.76°).
        let g0 = compute_player_edit_geometry(base_rect, 0.0);
        assert_eq!(g0.lt, base_rect.left_top());
        assert_eq!(g0.rt, base_rect.right_top());
        assert_eq!(g0.rb, base_rect.right_bottom());
        assert_eq!(g0.lb, base_rect.left_bottom());
        // `rotationBtn` center sits `dotWidth/2 (4.5) + rotationTopMargin (11) + 8 = 23.5px` below bottom edge.
        assert!((g0.rot_btn_center.x - base_rect.center().x).abs() < 1e-4);
        assert!((g0.rot_btn_center.y - (base_rect.max.y + 23.5)).abs() < 1e-4);
        assert!(g0.dots_visible);
        assert!(point_in_rotated_box(base_rect.center(), g0.center, g0.size, 0.0));
        assert!(!point_in_rotated_box(
            Pos2::new(base_rect.min.x - 5.0, base_rect.center().y),
            g0.center,
            g0.size,
            0.0,
        ));

        // Negative rotation (`-15.76°`, matching CapCut recording frame `p_16`) tilts CCW:
        // top-right rises (smaller Y), top-left drops (larger Y), bottom rotate handle swings right (+X).
        let g_ccw = compute_player_edit_geometry(base_rect, -15.76);
        assert!(g_ccw.rt.y < base_rect.min.y);
        assert!(g_ccw.lt.y > base_rect.min.y);
        assert!(g_ccw.rot_btn_center.x > base_rect.center().x);
        assert!(point_in_rotated_box(g_ccw.center, g_ccw.center, g_ccw.size, -15.76));

        // Tiny clips (`< 20px`) hide corner scale dots (`EditControl.qml:147`).
        let tiny = compute_player_edit_geometry(
            Rect::from_center_size(base_rect.center(), Vec2::new(18.0, 18.0)),
            0.0,
        );
        assert!(!tiny.dots_visible);

        // 2. Move snapping (`absorDistance: 5px`, center `lineV`/`lineH`, edges `lineL`/`lineR`/`lineT`/`lineB`, `Ctrl` bypass).
        let small_size = Vec2::new(144.0, 256.0);
        let near_center = base_rect.center() + Vec2::new(3.5, -4.0);
        let (snapped_c, guides_c) =
            apply_player_edit_move_snap(near_center, small_size, 0.0, base_rect, false, false);
        assert!((snapped_c.x - base_rect.center().x).abs() < 1e-4);
        assert!((snapped_c.y - base_rect.center().y).abs() < 1e-4);
        assert!(guides_c.line_v && guides_c.line_h);

        let (free_c, guides_free) =
            apply_player_edit_move_snap(near_center, small_size, 0.0, base_rect, false, true);
        assert_eq!(free_c, near_center);
        assert_eq!(guides_free, PlayerEditSnapGuides::default());

        let near_left_top = Pos2::new(
            base_rect.min.x + small_size.x * 0.5 + 3.0,
            base_rect.min.y + small_size.y * 0.5 + 4.0,
        );
        let (snapped_lt, guides_lt) =
            apply_player_edit_move_snap(near_left_top, small_size, 0.0, base_rect, false, false);
        assert!((snapped_lt.x - (base_rect.min.x + small_size.x * 0.5)).abs() < 1e-4);
        assert!((snapped_lt.y - (base_rect.min.y + small_size.y * 0.5)).abs() < 1e-4);
        assert!(guides_lt.line_l && guides_lt.line_t);

        // 3. Scale snapping (`99..101 -> 100`, canvas edge snap + `lineL`/`lineR`/`lineT`/`lineB`, `Ctrl` bypass).
        let (sx_100, sy_100, guides_100) = apply_player_edit_scale_snap(
            100.6,
            100.6,
            true,
            base_rect.center(),
            base_rect.size(),
            0.0,
            base_rect,
            false,
            false,
        );
        assert_eq!(sx_100, 100.0);
        assert_eq!(sy_100, 100.0);
        assert!(guides_100.line_l && guides_100.line_r && guides_100.line_t && guides_100.line_b);

        let (sx_ctrl, sy_ctrl, guides_ctrl) = apply_player_edit_scale_snap(
            100.6,
            100.6,
            true,
            base_rect.center(),
            base_rect.size(),
            0.0,
            base_rect,
            false,
            true,
        );
        assert!((sx_ctrl - 100.6).abs() < 1e-4);
        assert!((sy_ctrl - 100.6).abs() < 1e-4);
        assert_eq!(guides_ctrl, PlayerEditSnapGuides::default());

        // 4. Rotation snapping (`absorAngle: 4°` to multiples of `90°`, `Ctrl` bypass) & pill label formatting.
        assert_eq!(apply_player_edit_rotate_snap(-3.2, false), 0.0);
        assert_eq!(apply_player_edit_rotate_snap(87.0, false), 90.0);
        assert_eq!(apply_player_edit_rotate_snap(-92.8, false), -90.0);
        assert!((apply_player_edit_rotate_snap(-15.76, false) - (-15.76)).abs() < 1e-4);
        assert!((apply_player_edit_rotate_snap(-2.5, true) - (-2.5)).abs() < 1e-4);

        assert_eq!(format_capcut_player_rotation(0.0), "0.00°");
        assert_eq!(format_capcut_player_rotation(-0.001), "0.00°");
        assert_eq!(format_capcut_player_rotation(-15.76), "-15.76°");
        assert_eq!(format_capcut_player_rotation(-6.16), "-6.16°");
        assert_eq!(format_capcut_player_rotation(372.5), "1 | 12.50°");
        assert_eq!(format_capcut_player_rotation(-372.5), "-1 | 12.50°");
    }

    #[test]
    fn right_toolbar_audit_preview_axis_split_guard_trim_and_marker_snap_match_capcut_10_rea() {
        let mut st = EditorWorkspaceState::new_project("RightTbUiAudit", "C:/Projects");
        let mut ui_st = EditorUiState::default();
        let mid = st.add_imported_media(
            "C:/Videos/clip.mp4".into(),
            "clip.mp4".into(),
            MediaAssetKind::Video,
            10.0,
            1920,
            1080,
            30.0,
            "18:15:00".into(),
        );
        let c1 = st.add_media_to_timeline(mid, 0.0, 1.0, "18:15:01".into()).unwrap();
        let c2 = st.add_media_to_timeline(mid, 0.0, 1.0, "18:15:02".into()).unwrap();

        // 1. Entering Split mode (`B`) forces Preview axis ON; trying to turn it off keeps it ON
        //    and emits CapCut's exact `pc_in_mouse_split_mode` toast.
        assert!(!st.timeline.preview_axis);
        set_timeline_select_tool(&mut st, TimelineSelectTool::Split);
        assert!(st.timeline.preview_axis);
        handle_toggle_preview_axis(&mut st, &mut ui_st, 1.0);
        assert!(st.timeline.preview_axis);
        assert_eq!(
            ui_st.status_toast.as_ref().map(|(m, _)| m.as_str()),
            Some("Couldn't turn off preview axis in mouse split mode")
        );
        // Switching back to Select (`A`) allows turning Preview axis OFF cleanly.
        set_timeline_select_tool(&mut st, TimelineSelectTool::Select);
        ui_st.preview_axis_hover_secs = Some(4.2);
        handle_toggle_preview_axis(&mut st, &mut ui_st, 2.0);
        assert!(!st.timeline.preview_axis);
        assert!(ui_st.preview_axis_hover_secs.is_none());

        // 2. Main track magnet locked-track guard emits exact CapCut 10.0 toast.
        st.toggle_track_locked(0);
        handle_toggle_main_track_magnet(&mut st, &mut ui_st, 3.0);
        assert!(st.timeline.main_track_magnet);
        assert_eq!(
            ui_st.status_toast.as_ref().map(|(m, _)| m.as_str()),
            Some("Main track is locked. Couldn't turn off main track magnet.")
        );
        st.toggle_track_locked(0);

        // 3. Auto snapping includes timeline markers in playhead snap, clip drag snap, AND clip trim snap!
        st.timeline_playhead_secs = 6.0;
        st.add_timeline_marker(false);
        let pps = 16.0_f32;
        let origin_x = 150.0_f32;
        assert_eq!(snap_playhead_secs(6.2, pps, &st), Some(6.0));
        let (drag_s, drag_line) = snap_drag_start_secs(origin_x + 6.2 * pps, origin_x, pps, 2.0, Some(c2), &st);
        assert!((drag_s - 6.0).abs() < 1e-4);
        assert!(drag_line.is_some());

        // Trimming c1's right edge near marker `6.0s` (within 6px = 0.375s) snaps exactly to `6.0s`!
        let (trim_s, trim_line) = snap_trim_edge_secs(c1, 6.25, origin_x, pps, &st);
        assert!((trim_s - 6.0).abs() < 1e-4);
        assert_eq!(trim_line, Some((origin_x + 6.0 * pps).round()));

        // Turning Auto snapping OFF disables trim snap cleanly.
        st.timeline.auto_snapping = false;
        let (free_s, free_line) = snap_trim_edge_secs(c1, 6.25, origin_x, pps, &st);
        assert!((free_s - 6.25).abs() < 1e-4);
        assert!(free_line.is_none());
    }
}
