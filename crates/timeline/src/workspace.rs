use capcut_core::editor::{
    normalize_media_path_key, AudioInspectorTab, EditorLayoutMode, ImportedMediaAsset,
    MediaAssetKind, MediaMainTab, MediaTreeChild, MediaTreeGroup, ProjectDetails,
    ProjectInspectorTab, TextTreeChild, TextTreeGroup, TextTreeSelection, VideoBasicSubTab,
    VideoInspectorTab,
};

use crate::clip::TimelineClip;
use crate::track::{
    audio_track_index, is_overlay_track_index, AudioTrackHeaderState, MainTrackHeaderState,
    OverlayTrackHeaderState, TimelineToolState,
};

/// Complete domain state for an active Editor session.
#[derive(Debug, Clone, PartialEq)]
pub struct EditorWorkspaceState {
    pub layout_mode: EditorLayoutMode,
    pub active_media_tab: MediaMainTab,
    pub selected_tree_child: MediaTreeChild,
    pub expanded_groups: [bool; 6],
    pub selected_text_nav: TextTreeSelection,
    pub expanded_text_groups: [bool; 6],
    pub details: ProjectDetails,
    pub timeline: TimelineToolState,
    pub imported_media: Vec<ImportedMediaAsset>,
    /// Single active Media bin asset shown in the Player preview (`None` while marquee/multi-selected
    /// so the Player remains on `"Player-Timeline 01"`, matching CapCut 10.0).
    pub selected_media_id: Option<u64>,
    /// All currently selected Media bin asset IDs (single-click, `Ctrl+Click`, `Shift+Click`, or marquee box select).
    pub selected_media_ids: Vec<u64>,
    pub timeline_clips: Vec<TimelineClip>,
    pub next_timeline_clip_id: u64,
    pub selected_timeline_clip_id: Option<u64>,
    /// All currently selected Timeline clip IDs (single-click, `Ctrl+Click`, or marquee box select).
    pub selected_timeline_clip_ids: Vec<u64>,
    pub timeline_playhead_secs: f64,
    pub main_track: MainTrackHeaderState,
    /// Header toggle states for overlay video tracks (`index 0` = `track_index 1`, stacked upward).
    pub overlay_tracks: Vec<OverlayTrackHeaderState>,
    /// Header toggle states for dedicated Audio tracks (`index 0` = `AUDIO_TRACK_INDEX_BASE`, stacked downward below Main Track).
    pub audio_tracks: Vec<AudioTrackHeaderState>,
    pub video_inspector_tab: VideoInspectorTab,
    pub video_sub_tab: VideoBasicSubTab,
    pub audio_inspector_tab: AudioInspectorTab,
    pub project_inspector_tab: ProjectInspectorTab,
    pub global_edits: [bool; 6],
    pub transform_expanded: bool,
    pub blend_expanded: bool,
    pub stabilize_expanded: bool,
    pub enhance_quality_expanded: bool,
    pub reduce_image_noise_expanded: bool,
    pub optical_flow_expanded: bool,
    pub ai_remove_enabled: bool,
    pub ai_remove_expanded: bool,
    pub ai_remove_tool: u8,
    pub ai_remove_size: f32,
    pub ai_remove_prompt: String,
    pub ai_expand_enabled: bool,
    pub ai_expand_expanded: bool,
    pub ai_expand_aspect_idx: usize,
    pub ai_remix_enabled: bool,
    pub ai_remix_expanded: bool,
    pub ai_remix_prompt: String,
    pub lip_sync_enabled: bool,
    pub lip_sync_expanded: bool,
    pub lip_sync_tab: u8,
    pub lip_sync_text: String,
    pub lip_sync_voice_idx: usize,
    pub lip_sync_keep_bg_sound: bool,
    pub relight_enabled: bool,
    pub relight_expanded: bool,
    pub relight_tab: u8,
    pub relight_preset_idx: usize,
    pub relight_light_idx: usize,
    pub relight_light_count: usize,
    pub relight_type_idx: usize,
    pub relight_object_idx: usize,
    pub relight_color_rgb: [u8; 3],
    pub relight_intensity: f32,
    pub relight_radius: f32,
    pub relight_distance: f32,
    pub relight_pos_x: f32,
    pub relight_pos_y: f32,
    pub relight_highlights: f32,
    pub relight_brightness: f32,
    pub auto_reframe_enabled: bool,
    pub auto_reframe_expanded: bool,
    pub auto_reframe_ratio_idx: usize,
    pub auto_reframe_stab_idx: usize,
    pub auto_reframe_speed_idx: usize,
    pub remove_flickers_enabled: bool,
    pub remove_flickers_expanded: bool,
    pub remove_flickers_mode_idx: usize,
    pub remove_flickers_level_idx: usize,
    pub ai_movement_enabled: bool,
    pub ai_movement_expanded: bool,
    pub ai_movement_preset_idx: usize,
    pub ai_movement_scale: f32,
    pub ai_movement_rotation: f32,
    pub ai_movement_distance: f32,
    pub camera_tracking_enabled: bool,
    pub camera_tracking_expanded: bool,
    pub camera_tracking_target_idx: usize,
    pub motion_blur_enabled: bool,
    pub motion_blur_expanded: bool,
    pub motion_blur_blur: f32,
    pub motion_blur_blend: f32,
    pub motion_blur_dir_idx: usize,
    pub motion_blur_speed_idx: usize,
    pub canvas_enabled: bool,
    pub canvas_expanded: bool,
    pub canvas_mode_idx: usize,
    pub remove_bg_stroke_enabled: bool,
    pub remove_bg_stroke_expanded: bool,
    pub remove_bg_stroke_idx: usize,
    pub remove_bg_stroke_size: f32,
    pub remove_bg_stroke_spacing: f32,
    pub remove_bg_stroke_texture: f32,
    pub custom_removal_enabled: bool,
    pub custom_removal_expanded: bool,
    pub custom_removal_tool: u8,
    pub custom_removal_size: f32,
    pub chroma_key_enabled: bool,
    pub chroma_key_expanded: bool,
    pub chroma_key_color_picked: bool,
    pub chroma_key_intensity: f32,
    pub chroma_key_shadow: f32,
    pub chroma_key_feather: f32,
    pub chroma_key_cleanup: f32,
    pub mask_settings_expanded: bool,
    pub mask_track_expanded: bool,
    pub mask_inverted: bool,
    pub mask_pos_x: f32,
    pub mask_pos_y: f32,
    pub mask_rot: f32,
    pub mask_size_w: f32,
    pub mask_size_h: f32,
    pub mask_size_linked: bool,
    pub mask_feather: f32,
    pub mask_round_corners: f32,
    pub mask_track_dir_idx: usize,
    pub timeline_undo_stack: Vec<Vec<TimelineClip>>,
    pub timeline_redo_stack: Vec<Vec<TimelineClip>>,
    /// Timeline ruler markers `(time_secs, color_idx)` placed via `M` / `Alt+M`.
    pub timeline_markers: Vec<(f64, u8)>,
    /// Rotating marker color palette index (`0..6`) advanced by `Alt+M` (`Add marker with new color`).
    pub next_marker_color_idx: u8,
    pub auto_saved_time: Option<String>,
    pub preview_time_secs: f64,
    pub next_media_id: u64,
    pub credits_balance: u32,
    pub player_title: String,
    pub is_playing: bool,
    /// Horizontal split ratio of left-column (Media+Details+Timeline) vs full-height right Player.
    pub left_column_ratio: f32,
    /// Horizontal split ratio between Media and Details inside the top-left row.
    pub media_details_ratio: f32,
    /// Vertical split ratio between Top (Media+Details) and Bottom (Timeline).
    pub top_timeline_ratio: f32,
}

impl EditorWorkspaceState {
    /// Creates a new empty project workspace matching CapCut 9.9's initial post-`Create project` view.
    #[must_use]
    pub fn new_project(draft_name: impl Into<String>, projects_root: impl Into<String>) -> Self {
        Self {
            layout_mode: EditorLayoutMode::Vertical,
            active_media_tab: MediaMainTab::Media,
            selected_tree_child: MediaTreeChild::Media,
            // Only `Import` expanded on launch, matching CapCut 9.9 (`Yours`, `Generate`, `Spaces`, `Library`, `Dreamina` collapsed).
            expanded_groups: [true, false, false, false, false, false],
            // CapCut 10.0 `NewTextInspector.qml` L351: `Add text` selected by default; all expandable groups collapsed.
            selected_text_nav: TextTreeSelection::AddText,
            expanded_text_groups: [false; 6],
            details: ProjectDetails::new_draft(draft_name, projects_root),
            timeline: TimelineToolState::default(),
            imported_media: Vec::new(),
            selected_media_id: None,
            selected_media_ids: Vec::new(),
            timeline_clips: Vec::new(),
            next_timeline_clip_id: 1,
            selected_timeline_clip_id: None,
            selected_timeline_clip_ids: Vec::new(),
            timeline_playhead_secs: 0.0,
            main_track: MainTrackHeaderState::default(),
            overlay_tracks: Vec::new(),
            audio_tracks: Vec::new(),
            video_inspector_tab: VideoInspectorTab::Video,
            video_sub_tab: VideoBasicSubTab::Basic,
            audio_inspector_tab: AudioInspectorTab::Basic,
            project_inspector_tab: ProjectInspectorTab::Project,
            global_edits: [false; 6],
            transform_expanded: true,
            blend_expanded: true,
            stabilize_expanded: false,
            enhance_quality_expanded: false,
            reduce_image_noise_expanded: false,
            optical_flow_expanded: false,
            ai_remove_enabled: false,
            ai_remove_expanded: false,
            ai_remove_tool: 0,
            ai_remove_size: 20.0,
            ai_remove_prompt: String::new(),
            ai_expand_enabled: false,
            ai_expand_expanded: false,
            ai_expand_aspect_idx: 0,
            ai_remix_enabled: false,
            ai_remix_expanded: false,
            ai_remix_prompt: String::new(),
            lip_sync_enabled: false,
            lip_sync_expanded: false,
            lip_sync_tab: 0,
            lip_sync_text: String::new(),
            lip_sync_voice_idx: 0,
            lip_sync_keep_bg_sound: false,
            relight_enabled: false,
            relight_expanded: false,
            relight_tab: 0,
            relight_preset_idx: 4,
            relight_light_idx: 0,
            relight_light_count: 2,
            relight_type_idx: 1,
            relight_object_idx: 2,
            relight_color_rgb: [0xC6, 0xE0, 0xF2],
            relight_intensity: 35.0,
            relight_radius: 60.0,
            relight_distance: 60.0,
            relight_pos_x: -605.0,
            relight_pos_y: -672.0,
            relight_highlights: 20.0,
            relight_brightness: 80.0,
            auto_reframe_enabled: false,
            auto_reframe_expanded: false,
            auto_reframe_ratio_idx: 0,
            auto_reframe_stab_idx: 0,
            auto_reframe_speed_idx: 0,
            remove_flickers_enabled: false,
            remove_flickers_expanded: false,
            remove_flickers_mode_idx: 0,
            remove_flickers_level_idx: 1,
            ai_movement_enabled: false,
            ai_movement_expanded: false,
            ai_movement_preset_idx: 1,
            ai_movement_scale: 50.0,
            ai_movement_rotation: 50.0,
            ai_movement_distance: 50.0,
            camera_tracking_enabled: false,
            camera_tracking_expanded: false,
            camera_tracking_target_idx: 0,
            motion_blur_enabled: false,
            motion_blur_expanded: false,
            motion_blur_blur: 100.0,
            motion_blur_blend: 0.0,
            motion_blur_dir_idx: 0,
            motion_blur_speed_idx: 0,
            canvas_enabled: true,
            canvas_expanded: false,
            canvas_mode_idx: 0,
            remove_bg_stroke_enabled: false,
            remove_bg_stroke_expanded: false,
            remove_bg_stroke_idx: 0,
            remove_bg_stroke_size: 35.0,
            remove_bg_stroke_spacing: 25.0,
            remove_bg_stroke_texture: 60.0,
            custom_removal_enabled: false,
            custom_removal_expanded: false,
            custom_removal_tool: 0,
            custom_removal_size: 20.0,
            chroma_key_enabled: false,
            chroma_key_expanded: false,
            chroma_key_color_picked: false,
            chroma_key_intensity: 20.0,
            chroma_key_shadow: 0.0,
            chroma_key_feather: 0.0,
            chroma_key_cleanup: 0.0,
            mask_settings_expanded: true,
            mask_track_expanded: true,
            mask_inverted: false,
            mask_pos_x: 0.0,
            mask_pos_y: 0.0,
            mask_rot: 0.0,
            mask_size_w: 540.0,
            mask_size_h: 538.0,
            mask_size_linked: false,
            mask_feather: 0.0,
            mask_round_corners: 0.0,
            mask_track_dir_idx: 0,
            timeline_undo_stack: Vec::new(),
            timeline_redo_stack: Vec::new(),
            timeline_markers: Vec::new(),
            next_marker_color_idx: 0,
            auto_saved_time: None,
            preview_time_secs: 0.0,
            next_media_id: 1,
            credits_balance: 500,
            player_title: "Player-Timeline 01".to_owned(),
            is_playing: false,
            left_column_ratio: 0.6787,
            media_details_ratio: 0.5609,
            top_timeline_ratio: 0.5426,
        }
    }
}

/// Registers or resolves an imported media asset cleanly without creating duplicates.
impl EditorWorkspaceState {
    /// Finds an already-imported media asset matching `path` (normalized slash/case equality).
    #[must_use]
    pub fn find_imported_media_by_path(&self, path: &str) -> Option<u64> {
        let key = normalize_media_path_key(path);
        if key.is_empty() {
            return None;
        }
        self.imported_media
            .iter()
            .find(|m| normalize_media_path_key(&m.path) == key)
            .map(|m| m.id)
    }

    /// Returns normalized path keys for all currently imported media assets (used to skip duplicate
    /// background decode work when the user re-imports an already-present file).
    #[must_use]
    pub fn imported_media_path_keys(&self) -> Vec<String> {
        self.imported_media
            .iter()
            .map(|m| normalize_media_path_key(&m.path))
            .filter(|k| !k.is_empty())
            .collect()
    }

    /// Registers a newly imported media file OR reuses the existing asset when the same normalized
    /// path is already present (`LocalMediaInfoGridViewModel::onSigImportFinished` `VECreator.dll`
    /// `0x182d80ae0..0x182d80e6e` + `DraftStore::importMaterial` `videoeditor.dll` `0x181331670`).
    /// Returns `(asset_id, is_new)`.
    #[allow(clippy::too_many_arguments)]
    pub fn upsert_imported_media(
        &mut self,
        path: String,
        file_name: String,
        kind: MediaAssetKind,
        duration_secs: f64,
        width: u32,
        height: u32,
        fps: f32,
        saved_hms: String,
    ) -> (u64, bool) {
        if let Some(existing_id) = self.find_imported_media_by_path(&path) {
            let already_single_selected = self.selected_media_id == Some(existing_id)
                && self.selected_media_ids.len() <= 1;
            self.clear_timeline_selection();
            if !already_single_selected {
                self.select_single_media(existing_id);
                self.preview_time_secs = 0.0;
                self.is_playing = false;
            }
            self.auto_saved_time = Some(saved_hms);
            return (existing_id, false);
        }

        let id = self.next_media_id;
        self.next_media_id += 1;
        let created_at_unix_ms = read_file_created_unix_ms(&path);
        self.imported_media.push(ImportedMediaAsset {
            id,
            path,
            file_name,
            kind,
            duration_secs,
            width,
            height,
            fps,
            created_at_unix_ms,
        });
        self.select_single_media(id);
        self.clear_timeline_selection();
        self.preview_time_secs = 0.0;
        self.is_playing = false;
        self.auto_saved_time = Some(saved_hms);
        (id, true)
    }

    /// Applies CapCut 10.0's post-import Media bin selection (`VECreator.dll` `0x182d890db`):
    /// single-item imports select and preview that item without disturbing an already-selected
    /// preview; multi-item batch imports select all imported/matched items in the batch.
    pub fn select_imported_media_batch(&mut self, ids: Vec<u64>, saved_hms: String) {
        let mut unique: Vec<u64> = Vec::with_capacity(ids.len());
        for id in ids {
            if self.imported_media.iter().any(|m| m.id == id) && !unique.contains(&id) {
                unique.push(id);
            }
        }
        if unique.is_empty() {
            return;
        }
        self.clear_timeline_selection();
        if unique.len() == 1 {
            let id = unique[0];
            let already_single_selected =
                self.selected_media_id == Some(id) && self.selected_media_ids.len() <= 1;
            if !already_single_selected {
                self.select_single_media(id);
                self.preview_time_secs = 0.0;
                self.is_playing = false;
            }
        } else {
            self.set_media_box_selection(unique);
        }
        self.auto_saved_time = Some(saved_hms);
    }
}

impl EditorWorkspaceState {
    /// Registers a newly imported media file (or returns the existing asset ID if the same file
    /// path is already imported), selects it for preview, and updates the auto-saved clock.
    #[allow(clippy::too_many_arguments)]
    pub fn add_imported_media(
        &mut self,
        path: String,
        file_name: String,
        kind: MediaAssetKind,
        duration_secs: f64,
        width: u32,
        height: u32,
        fps: f32,
        saved_hms: String,
    ) -> u64 {
        self.upsert_imported_media(
            path,
            file_name,
            kind,
            duration_secs,
            width,
            height,
            fps,
            saved_hms,
        )
        .0
    }

    /// Refines an already-imported media asset's metadata in-place once background probing completes.
    pub fn update_imported_media_metadata(
        &mut self,
        id: u64,
        duration_secs: f64,
        width: u32,
        height: u32,
        fps: f32,
    ) {
        if let Some(asset) = self.imported_media.iter_mut().find(|m| m.id == id) {
            if duration_secs.is_finite() && duration_secs > 0.0 {
                asset.duration_secs = duration_secs;
            }
            if width > 0 && height > 0 {
                asset.width = width;
                asset.height = height;
            }
            if fps.is_finite() && fps >= 1.0 {
                asset.fps = fps;
            }
        }
    }

    /// Returns the currently selected imported media item for single-card preview (if any).
    #[must_use]
    pub fn selected_media(&self) -> Option<&ImportedMediaAsset> {
        let id = self.selected_media_id?;
        self.imported_media.iter().find(|m| m.id == id)
    }

    /// Returns `true` when `media_id` belongs to the active single or multi-item Media bin selection.
    #[must_use]
    pub fn is_media_selected(&self, media_id: u64) -> bool {
        self.selected_media_id == Some(media_id) || self.selected_media_ids.contains(&media_id)
    }

    /// Returns `true` when at least one Media bin item is selected (single preview or marquee/multi-select).
    #[must_use]
    pub fn has_media_selection(&self) -> bool {
        self.selected_media_id.is_some() || !self.selected_media_ids.is_empty()
    }

    /// Returns all currently selected Media bin asset IDs (deduped and restricted to live assets).
    #[must_use]
    pub fn selected_media_ids_effective(&self) -> Vec<u64> {
        let mut ids: Vec<u64> = self
            .selected_media_ids
            .iter()
            .copied()
            .filter(|id| self.imported_media.iter().any(|m| m.id == *id))
            .collect();
        if let Some(id) = self.selected_media_id {
            if self.imported_media.iter().any(|m| m.id == id) && !ids.contains(&id) {
                ids.push(id);
            }
        }
        ids
    }

    /// Returns the count of selected Media bin items (shown in CapCut's `AI clipper` footer `"N items selected"`).
    #[must_use]
    pub fn selected_media_count(&self) -> usize {
        self.selected_media_ids_effective().len()
    }

    /// Selects a single Media bin item and activates single-card Player preview.
    pub fn select_single_media(&mut self, media_id: u64) {
        self.selected_media_id = Some(media_id);
        self.selected_media_ids.clear();
        self.selected_media_ids.push(media_id);
    }

    /// Replaces the Media bin selection from a marquee rubber-band box or `Shift+Click` range.
    /// Keeps `selected_media_id = None` so the Player stays on `"Player-Timeline 01"` (CapCut 10.0 REA).
    pub fn set_media_box_selection(&mut self, media_ids: Vec<u64>) {
        self.selected_media_ids.clear();
        for id in media_ids {
            if self.imported_media.iter().any(|m| m.id == id) && !self.selected_media_ids.contains(&id) {
                self.selected_media_ids.push(id);
            }
        }
        self.selected_media_id = None;
    }

    /// Toggles a Media bin item inside the multi-selection (`Ctrl+Click`).
    pub fn toggle_media_selected(&mut self, media_id: u64) {
        let mut ids = self.selected_media_ids_effective();
        if let Some(pos) = ids.iter().position(|&id| id == media_id) {
            ids.remove(pos);
        } else if self.imported_media.iter().any(|m| m.id == media_id) {
            ids.push(media_id);
        }
        self.selected_media_ids = ids;
        self.selected_media_id = if self.selected_media_ids.len() == 1 {
            Some(self.selected_media_ids[0])
        } else {
            None
        };
    }

    /// Clears all selected Media bin items (both preview selection and multi-selection).
    pub fn clear_media_selection(&mut self) {
        self.selected_media_id = None;
        self.selected_media_ids.clear();
    }

    /// Prunes the active Media bin selection to items matching `kind` (`None` = `All`),
    /// matching CapCut `LocalMediaGridViewModel::setCurrentResourceFilterMode`:
    /// - Hidden items are removed from `selected_media_ids`.
    /// - If the single-previewed `selected_media_id` is hidden, it is cleared and this returns `true`
    ///   so callers can stop media preview playback and reset the player cache.
    /// - A box/batch selection narrowed down to 1 matching item keeps `selected_media_id = None`
    ///   so the Player remains on `"Player-Timeline 01"` while `"1 items selected"` stays active.
    pub fn prune_media_selection_by_kind(&mut self, kind: Option<MediaAssetKind>) -> bool {
        let Some(target) = kind else {
            return false;
        };
        let matches_kind = |id: u64| {
            self.imported_media
                .iter()
                .find(|m| m.id == id)
                .is_some_and(|m| m.kind == target)
        };
        self.selected_media_ids.retain(|&id| matches_kind(id));
        if let Some(prev_id) = self.selected_media_id {
            if !matches_kind(prev_id) {
                self.selected_media_id = None;
                self.is_playing = false;
                self.preview_time_secs = 0.0;
                return true;
            }
        }
        false
    }

    /// Finds an imported media asset by id.
    #[must_use]
    pub fn media_by_id(&self, id: u64) -> Option<&ImportedMediaAsset> {
        self.imported_media.iter().find(|m| m.id == id)
    }

    /// Returns true if the given media asset has at least one clip placed on the Timeline.
    #[must_use]
    pub fn is_media_added_to_timeline(&self, media_id: u64) -> bool {
        self.timeline_clips.iter().any(|c| c.media_id == media_id)
    }

    /// Resets the panel split ratios for the active layout mode back to CapCut 10.0 defaults
    /// (`1268×650`: `Media 470px`, `Details 368px`, `Player 400px`, `Top 325px`, `Timeline 274px`).
    pub fn reset_current_layout(&mut self) {
        self.left_column_ratio = 0.6787;
        self.media_details_ratio = 0.5609;
        self.top_timeline_ratio = 0.5426;
    }

    /// Returns whether the given left-tree group is currently expanded.
    #[must_use]
    pub const fn is_group_expanded(&self, group: MediaTreeGroup) -> bool {
        self.expanded_groups[group as usize]
    }

    /// Toggles expansion for a left-tree accordion group.
    pub fn toggle_group(&mut self, group: MediaTreeGroup) {
        let idx = group as usize;
        self.expanded_groups[idx] = !self.expanded_groups[idx];
    }

    /// Returns whether the given `Text` tab left-tree group is currently expanded.
    #[must_use]
    pub const fn is_text_group_expanded(&self, group: TextTreeGroup) -> bool {
        group.has_children() && self.expanded_text_groups[group as usize]
    }

    /// Returns whether the given `Text` tab top-level group is currently active.
    #[must_use]
    pub fn is_text_group_active(&self, group: TextTreeGroup) -> bool {
        self.selected_text_nav.group() == group
    }

    /// Handles clicking a top-level item in the `Text` tab left navigation tree
    /// (`NewTextInspector.qml` `tabControl`): leaf items (`Add text`, `Auto captions`,
    /// `Local captions`) activate directly; expandable groups (`Yours`, `Text effects`,
    /// `Text template`) toggle expansion and select their first child when opened.
    pub fn click_text_group(&mut self, group: TextTreeGroup) {
        match group {
            TextTreeGroup::AddText => {
                self.selected_text_nav = TextTreeSelection::AddText;
            }
            TextTreeGroup::AutoCaptions => {
                self.selected_text_nav = TextTreeSelection::AutoCaptions;
            }
            TextTreeGroup::LocalCaptions => {
                self.selected_text_nav = TextTreeSelection::LocalCaptions;
            }
            TextTreeGroup::Yours | TextTreeGroup::TextEffects | TextTreeGroup::TextTemplate => {
                let idx = group as usize;
                self.expanded_text_groups[idx] = !self.expanded_text_groups[idx];
                if self.expanded_text_groups[idx] && self.selected_text_nav.group() != group {
                    if let Some(&first) = group.children().first() {
                        self.selected_text_nav = TextTreeSelection::GroupChild(group, first);
                    }
                }
            }
        }
    }

    /// Selects a sub-category child under an expandable `Text` tab group.
    pub fn select_text_child(&mut self, group: TextTreeGroup, child: TextTreeChild) {
        if group.children().contains(&child) {
            self.expanded_text_groups[group as usize] = true;
            self.selected_text_nav = TextTreeSelection::GroupChild(group, child);
        }
    }

    /// Sanitizes and applies a renamed project title matching `MainWindowStyleTitleBar.qml`.
    pub fn rename_project(&mut self, raw: &str) -> bool {
        let filtered: String = raw
            .chars()
            .filter(|c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\n' | '\r'))
            .collect();
        let cleaned: String = filtered
            .trim()
            .trim_start_matches('.')
            .trim()
            .chars()
            .take(64)
            .collect();
        if cleaned.is_empty() {
            return false;
        }
        self.details.name = cleaned;
        true
    }

    /// Renames an imported Media bin asset matching CapCut 10.0 `NameDialogViewModel`
    /// (`media_rename_8c1ccc9.qml`), stripping forbidden filename characters (`\ / : * ? " < > |`)
    /// and preserving the original file extension (e.g. `.mp4`).
    pub fn rename_imported_media(
        &mut self,
        media_id: u64,
        raw_stem: &str,
        saved_hms: String,
    ) -> Option<String> {
        let cleaned = sanitize_media_rename_input(raw_stem).trim().to_owned();
        if cleaned.is_empty() {
            return None;
        }
        let asset = self.imported_media.iter_mut().find(|m| m.id == media_id)?;
        let (_, orig_ext) = split_media_file_stem_and_ext(&asset.file_name);
        let new_name = if !orig_ext.is_empty()
            && !cleaned
                .to_ascii_lowercase()
                .ends_with(&orig_ext.to_ascii_lowercase())
        {
            format!("{cleaned}{orig_ext}")
        } else {
            cleaned
        };
        asset.file_name = new_name.clone();
        self.auto_saved_time = Some(saved_hms);
        Some(new_name)
    }

    /// Deletes imported Media bin asset(s) (`MediaInfoViewModel::remove("menu")`).
    /// When `remove_timeline_clips` is true, also removes any Timeline clips referencing the deleted
    /// assets (recording an Undo snapshot first). Returns the number of media assets deleted.
    pub fn remove_imported_media(
        &mut self,
        media_ids: &[u64],
        remove_timeline_clips: bool,
        saved_hms: String,
    ) -> usize {
        if media_ids.is_empty() {
            return 0;
        }
        let before = self.imported_media.len();
        self.imported_media.retain(|m| !media_ids.contains(&m.id));
        let removed = before.saturating_sub(self.imported_media.len());
        if removed == 0 {
            return 0;
        }

        if self
            .selected_media_id
            .is_some_and(|id| media_ids.contains(&id))
        {
            self.selected_media_id = None;
            self.preview_time_secs = 0.0;
            self.is_playing = false;
        }
        self.selected_media_ids.retain(|id| !media_ids.contains(id));

        if remove_timeline_clips
            && self
                .timeline_clips
                .iter()
                .any(|c| media_ids.contains(&c.media_id))
        {
            self.timeline_undo_stack.push(self.timeline_clips.clone());
            self.timeline_redo_stack.clear();
            self.timeline_clips
                .retain(|c| !media_ids.contains(&c.media_id));
            self.selected_timeline_clip_ids
                .retain(|cid| self.timeline_clips.iter().any(|c| c.id == *cid));
            if self
                .selected_timeline_clip_id
                .is_some_and(|cid| !self.timeline_clips.iter().any(|c| c.id == cid))
            {
                self.selected_timeline_clip_id = self.selected_timeline_clip_ids.first().copied();
            }
            self.compact_empty_overlay_tracks();
            if self.timeline_clips.is_empty() {
                self.timeline_playhead_secs = 0.0;
                self.is_playing = false;
            }
        }
        self.auto_saved_time = Some(saved_hms);
        removed
    }

    /// Relinks a missing/offline Media bin asset to a replacement source path (`pc_link_media`).
    pub fn relink_imported_media(
        &mut self,
        media_id: u64,
        new_path: String,
        new_file_name: String,
        saved_hms: String,
    ) -> bool {
        let Some(asset) = self.imported_media.iter_mut().find(|m| m.id == media_id) else {
            return false;
        };
        asset.created_at_unix_ms = read_file_created_unix_ms(&new_path);
        asset.path = new_path;
        if !new_file_name.trim().is_empty() {
            asset.file_name = new_file_name;
        }
        self.auto_saved_time = Some(saved_hms);
        true
    }

    /// Replaces the active Timeline with a fresh sequential timeline built from `media_ids`
    /// (`pc_material_create_new_timeline` / `createMultiTimelineClicked`), pushing an Undo snapshot
    /// first so `Ctrl+Z` restores the previous Timeline.
    pub fn create_new_timeline_with_media(
        &mut self,
        media_ids: &[u64],
        trim_ranges: &[(u64, f32, f32)],
        saved_hms: String,
    ) -> usize {
        let valid: Vec<u64> = media_ids
            .iter()
            .copied()
            .filter(|id| self.media_by_id(*id).is_some())
            .collect();
        if valid.is_empty() {
            return 0;
        }
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();
        self.timeline_clips.clear();
        self.main_track = MainTrackHeaderState::default();
        self.overlay_tracks.clear();
        self.audio_tracks.clear();
        self.selected_timeline_clip_id = None;
        self.selected_timeline_clip_ids.clear();
        self.timeline_playhead_secs = 0.0;
        self.clear_media_selection();
        self.is_playing = false;

        let mut visual_cursor = 0.0_f64;
        let mut audio_cursor = 0.0_f64;
        let mut added = 0_usize;
        for id in valid {
            let Some(asset) = self.media_by_id(id).cloned() else {
                continue;
            };
            let dur = asset.duration_secs.max(0.1);
            let (in_r, out_r) = trim_ranges
                .iter()
                .find(|&&(mid, _, _)| mid == id)
                .map(|&(_, a, b)| (a.clamp(0.0, 0.99) as f64, b.clamp(0.01, 1.0) as f64))
                .unwrap_or((0.0, 1.0));
            let trim_in = in_r * dur;
            let trim_out = (out_r * dur).max(trim_in + 0.1);
            let clip_id = self.next_timeline_clip_id;
            self.next_timeline_clip_id += 1;
            let (track_index, start_secs) = if asset.kind == MediaAssetKind::Audio {
                let s = audio_cursor;
                audio_cursor += (trim_out - trim_in).max(0.1);
                if self.audio_tracks.is_empty() {
                    self.audio_tracks.push(AudioTrackHeaderState::default());
                }
                (audio_track_index(0), s)
            } else {
                let s = visual_cursor;
                visual_cursor += (trim_out - trim_in).max(0.1);
                (0, s)
            };
            self.timeline_clips.push(TimelineClip {
                id: clip_id,
                media_id: id,
                track_index,
                start_secs,
                trim_in_secs: trim_in,
                trim_out_secs: trim_out,
                transform: capcut_core::editor::VideoTransform::default(),
                transform_keyframes: capcut_core::editor::TransformKeyframes::default(),
                blend: capcut_core::editor::VideoBlendSettings::default(),
                volume_db: 0.0,
                disabled: false,
                quick_tools: crate::clip::ClipQuickTools::default(),
            });
            added += 1;
        }
        if let Some(first_id) = self.timeline_clips.first().map(|c| c.id) {
            self.selected_timeline_clip_id = Some(first_id);
            self.selected_timeline_clip_ids = vec![first_id];
        }
        self.auto_saved_time = Some(saved_hms);
        added
    }

    /// Stacks 2+ selected Media bin assets onto synchronized stacked video tracks starting at `0.0s`
    /// (`pc_multi_camera_create_compound` / `createMultiCamera`).
    pub fn create_multicam_on_timeline(&mut self, media_ids: &[u64], saved_hms: String) -> usize {
        let valid: Vec<u64> = media_ids
            .iter()
            .copied()
            .filter(|id| self.media_by_id(*id).is_some())
            .collect();
        if valid.len() < 2 {
            return 0;
        }
        self.timeline_undo_stack.push(self.timeline_clips.clone());
        self.timeline_redo_stack.clear();
        self.clear_media_selection();
        self.is_playing = false;

        let base_track = if !self.timeline_clips.iter().any(|c| !crate::track::is_audio_track_index(c.track_index)) {
            0
        } else {
            self.timeline_clips
                .iter()
                .filter(|c| !crate::track::is_audio_track_index(c.track_index))
                .map(|c| c.track_index)
                .max()
                .unwrap_or(0)
                + 1
        };
        let mut created_ids = Vec::with_capacity(valid.len());
        for (idx, id) in valid.into_iter().enumerate() {
            let Some(asset) = self.media_by_id(id).cloned() else {
                continue;
            };
            let track_index = base_track + idx;
            let clip_id = self.next_timeline_clip_id;
            self.next_timeline_clip_id += 1;
            self.timeline_clips.push(TimelineClip {
                id: clip_id,
                media_id: id,
                track_index,
                start_secs: 0.0,
                trim_in_secs: 0.0,
                trim_out_secs: asset.duration_secs.max(0.1),
                transform: capcut_core::editor::VideoTransform::default(),
                transform_keyframes: capcut_core::editor::TransformKeyframes::default(),
                blend: capcut_core::editor::VideoBlendSettings::default(),
                volume_db: 0.0,
                disabled: false,
                quick_tools: crate::clip::ClipQuickTools::default(),
            });
            created_ids.push(clip_id);
        }
        let max_track = self
            .timeline_clips
            .iter()
            .filter(|c| is_overlay_track_index(c.track_index))
            .map(|c| c.track_index)
            .max()
            .unwrap_or(0);
        if self.overlay_tracks.len() < max_track {
            self.overlay_tracks
                .resize(max_track, OverlayTrackHeaderState::default());
        }
        self.selected_timeline_clip_id = created_ids.first().copied();
        self.selected_timeline_clip_ids = created_ids.clone();
        self.timeline_playhead_secs = 0.0;
        self.auto_saved_time = Some(saved_hms);
        created_ids.len()
    }
}

/// Splits a media filename into `(stem, dot_extension)` so CapCut's Rename dialog edits only the
/// stem (`1212_jernih_hd_1080p`) while preserving `.mp4` on save (`frame_004.png`).
#[must_use]
pub fn split_media_file_stem_and_ext(file_name: &str) -> (&str, &str) {
    if let Some(dot) = file_name.rfind('.') {
        if dot > 0 && dot + 1 < file_name.len() {
            return (&file_name[..dot], &file_name[dot..]);
        }
    }
    (file_name, "")
}

/// Strips CapCut 10.0's forbidden filename characters (`\ / : * ? " < > | \n \r`,
/// `NameDialogViewModel` `media_rename_8c1ccc9.qml:185`) and caps length at 100 chars.
#[must_use]
pub fn sanitize_media_rename_input(raw: &str) -> String {
    raw.chars()
        .filter(|c| !matches!(c, '\\' | '/' | ':' | '*' | '?' | '"' | '<' | '>' | '|' | '\n' | '\r'))
        .take(100)
        .collect()
}

/// Reads the OS file creation timestamp (falling back to modified time, or `0` if unavailable)
/// in Unix milliseconds for CapCut 10.0 `Time created` Media bin sorting (`VECreator.dll` `0x18206f6b5`).
fn read_file_created_unix_ms(path: &str) -> i64 {
    let Ok(meta) = std::fs::metadata(path) else {
        return 0;
    };
    let Ok(ts) = meta.created().or_else(|_| meta.modified()) else {
        return 0;
    };
    match ts.duration_since(std::time::UNIX_EPOCH) {
        Ok(d) => i64::try_from(d.as_millis()).unwrap_or(i64::MAX),
        Err(e) => -i64::try_from(e.duration().as_millis()).unwrap_or(i64::MAX),
    }
}
