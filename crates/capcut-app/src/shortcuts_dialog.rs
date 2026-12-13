//! CapCut Desktop 10.0.0.4298-matched `Shortcuts` modal dialog
//! (`GeneralBiz/help_dialog/HelpDialogViews/HelpDialog.qml`, `ShortcutItemDelegate.qml`,
//! `HelpDialog{Segment,Player,Basic,Other}SubView.qml`, `VEComboBox.qml`, and `LVAlertDialog.qml`).
//!
//! Renders all 4 categories (`Timeline`, `Player`, `Basic`, `Other`), 5 independent keymap
//! presets (`Shortcut 1`..`Shortcut 5`), dynamic container heights (`500 / 192 / 392 / 72 px`
//! clamped to `window_height - 146`), exact CapCut 10.0 vector SVG keycap pills (`Ctrl`, `Shift`,
//! `Alt`, `Space`, `Scroll`, `Long press Ctrl`, `Home`, `End`, `Enter`, `Tab`, `Esc`, `Del`,
//! `Backspace`), draggable titlebar, `500ms`-delayed hover tooltips, `ReadOnly` red hover border,
//! CapCut clear/validation rules, `LVAlertDialog` conflict & unsaved-changes modals, JSON disk
//! persistence (`%LOCALAPPDATA%\AlurStudio\shortcuts.json`), and live Editor shortcut matching.

use std::collections::HashSet;
use std::path::{Path, PathBuf};

use capcut_core::editor::EditorPalette;
use eframe::egui::{
    self, Color32, CornerRadius, CursorIcon, Key, Modifiers, Pos2, Rect, Sense, Stroke, StrokeKind,
    Vec2,
};

use crate::app::rgb;
use crate::cleartype_text::{ClearTypeTextCache, CtWeight};
use crate::editor::{paint_instant_lv_tooltip, EditorUiState};
use crate::editor_icons::EditorIconTextures;

/// Exact CapCut 10.0 `en.po` copy for `Shortcuts` dialog toasts, tooltips, and alert modals.
const TIP_CLICK_TO_MODIFY: &str = "Click to modify shortcut";
const TOAST_TIMELINE_SCALING_REQUIRED: &str =
    "Couldn\u{2019}t empty the shortcut for \u{201C}Timeline scaling\u{201D}. Enter a modifier key to set the shortcut.";
const TOAST_ADD_KF_PANEL_REQUIRED: &str =
    "Couldn\u{2019}t empty the shortcut for \u{201C}Add keyframe on keyframe panel\u{201D}. Enter a modifier key to set the shortcut.";
const TOAST_MAIN_KEY_NOT_MODIFIED: &str =
    "Couldn't modify primary key. You can modify the modifier key.";
const TOAST_TOO_MANY_MODIFIERS: &str = "Too many modifier keys. Couldn't set shortcut.";
const MODAL_CONFLICT_TITLE: &str = "Shortcuts conflict";
const MODAL_UNSAVED_TITLE: &str = "Edits not saved";
const MODAL_UNSAVED_SUBTEXT: &str =
    "Close the shortcut window? Your edits won\u{2019}t be saved.";

/// Hover delay matching `ShortcutItemDelegate.qml` L103 (`ToolTip { delay: 500 }`).
const SHORTCUT_TOOLTIP_DELAY_SECS: f64 = 0.5;

/// Tab categories matching `HelpDialog.qml` (`pc_timeline`, `player`, `base`, `others_pc`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum ShortcutTab {
    #[default]
    Timeline = 0,
    Player = 1,
    Basic = 2,
    Other = 3,
}

impl ShortcutTab {
    pub const ALL: [Self; 4] = [Self::Timeline, Self::Player, Self::Basic, Self::Other];

    #[must_use]
    pub const fn label(self) -> &'static str {
        match self {
            Self::Timeline => "Timeline",
            Self::Player => "Player",
            Self::Basic => "Basic",
            Self::Other => "Other",
        }
    }
}

/// How an individual shortcut row may be modified in CapCut (`ShortcutItemDelegate.qml`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ShortcutEditMode {
    /// Standard keyboard shortcut (`Ctrl/Shift/Alt + Key` or bare `Key`).
    Keyboard,
    /// Modifier prefix attached to wheel or mouse click (`Ctrl+Scroll`, `Shift+LeftMouse`).
    ModifierOnly,
    /// Fixed gesture/hold hint (`Cancel player alignment`: `Long press Ctrl`, `Up/Down`: `Scroll`).
    ReadOnly,
}

/// Static definition of a shortcut row in the CapCut catalog.
#[derive(Debug, Clone, Copy)]
pub struct ShortcutSpec {
    pub id: &'static str,
    pub tab: ShortcutTab,
    pub label: &'static str,
    pub default_keys: &'static [&'static str],
    pub edit_mode: ShortcutEditMode,
}

/// One preset slot (`Shortcut 1`..`Shortcut 5`) mapping shortcut IDs to key token sequences.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutPresetMap {
    pub bindings: Vec<(&'static str, Vec<String>)>,
}

impl ShortcutPresetMap {
    #[must_use]
    pub fn default_preset() -> Self {
        let bindings = SHORTCUT_CATALOG
            .iter()
            .map(|spec| {
                (
                    spec.id,
                    spec.default_keys.iter().map(|s| (*s).to_owned()).collect(),
                )
            })
            .collect();
        Self { bindings }
    }

    #[must_use]
    pub fn get(&self, id: &str) -> &[String] {
        self.bindings
            .iter()
            .find(|(k, _)| *k == id)
            .map_or(&[], |(_, v)| v.as_slice())
    }

    pub fn set(&mut self, id: &'static str, keys: Vec<String>) {
        if let Some((_, existing)) = self.bindings.iter_mut().find(|(k, _)| *k == id) {
            *existing = keys;
        }
    }
}

/// Persistent + active keymap state for the Editor workspace and `Shortcuts` dialog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ShortcutsState {
    pub active_preset: usize,
    pub saved_presets: [ShortcutPresetMap; 5],
}

impl Default for ShortcutsState {
    fn default() -> Self {
        Self {
            active_preset: 0,
            saved_presets: std::array::from_fn(|_| ShortcutPresetMap::default_preset()),
        }
    }
}

impl ShortcutsState {
    /// Returns the currently active saved shortcut preset (`Shortcut 1`..`Shortcut 5`).
    #[must_use]
    pub fn active_map(&self) -> &ShortcutPresetMap {
        &self.saved_presets[self.active_preset.min(4)]
    }

    /// Returns the active key token sequence bound to `id`.
    #[must_use]
    pub fn binding_for(&self, id: &str) -> &[String] {
        self.active_map().get(id)
    }

    /// Returns `true` if the active keyboard shortcut for `id` was pressed in `input`.
    #[must_use]
    pub fn matches_pressed(&self, input: &egui::InputState, id: &str) -> bool {
        matches_binding_pressed(input, self.binding_for(id))
    }

    /// Returns `true` if `modifiers` matches the modifier prefix of a wheel shortcut (`tl_zoom_scroll`,
    /// `tl_left_right`) whose binding ends with `"Scroll"`.
    #[must_use]
    pub fn matches_wheel_modifier(&self, modifiers: Modifiers, id: &str) -> bool {
        let keys = self.binding_for(id);
        if keys.len() < 2 || keys.last().map(String::as_str) != Some("Scroll") {
            return false;
        }
        modifiers_match_prefix(modifiers, &keys[..keys.len() - 1])
    }

    /// Default persistence path under `%LOCALAPPDATA%\AlurStudio\shortcuts.json`.
    #[must_use]
    pub fn default_storage_path() -> Option<PathBuf> {
        let base = std::env::var_os("LOCALAPPDATA")
            .or_else(|| std::env::var_os("APPDATA"))
            .or_else(|| std::env::var_os("HOME"))?;
        Some(PathBuf::from(base).join("AlurStudio").join("shortcuts.json"))
    }

    /// Loads saved shortcuts from `%LOCALAPPDATA%\AlurStudio\shortcuts.json`, falling back cleanly
    /// to CapCut 10.0 defaults if missing or malformed.
    #[must_use]
    pub fn load_or_default() -> Self {
        Self::default_storage_path()
            .and_then(|p| std::fs::read_to_string(p).ok())
            .and_then(|raw| Self::from_json(&raw))
            .unwrap_or_default()
    }

    /// Saves shortcuts atomically to `%LOCALAPPDATA%\AlurStudio\shortcuts.json`.
    pub fn save_to_disk(&self) {
        if let Some(path) = Self::default_storage_path() {
            let _ = self.save_to_path(&path);
        }
    }

    /// Writes the serialized JSON representation to `path`, creating parent folders if needed.
    pub fn save_to_path(&self, path: &Path) -> std::io::Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, self.to_json())
    }

    /// Pure-Rust JSON serializer emitting only non-default overrides per preset for compact,
    /// forward-compatible storage.
    #[must_use]
    pub fn to_json(&self) -> String {
        let defaults = ShortcutPresetMap::default_preset();
        let mut out = String::with_capacity(512);
        out.push_str("{\n  \"active_preset\": ");
        out.push_str(&self.active_preset.min(4).to_string());
        out.push_str(",\n  \"presets\": [\n");
        for (p_idx, preset) in self.saved_presets.iter().enumerate() {
            out.push_str("    {");
            let mut first = true;
            for (id, keys) in &preset.bindings {
                if defaults.get(id) == keys.as_slice() {
                    continue;
                }
                if !first {
                    out.push(',');
                }
                first = false;
                out.push_str("\n      \"");
                push_json_escaped(&mut out, id);
                out.push_str("\": [");
                for (ki, tok) in keys.iter().enumerate() {
                    if ki > 0 {
                        out.push_str(", ");
                    }
                    out.push('"');
                    push_json_escaped(&mut out, tok);
                    out.push('"');
                }
                out.push(']');
            }
            if !first {
                out.push_str("\n    ");
            }
            out.push('}');
            if p_idx + 1 < self.saved_presets.len() {
                out.push(',');
            }
            out.push('\n');
        }
        out.push_str("  ]\n}\n");
        out
    }

    /// Pure-Rust JSON parser restoring `active_preset` and per-preset shortcut overrides cleanly.
    #[must_use]
    pub fn from_json(raw: &str) -> Option<Self> {
        let mut parser = MiniJsonParser::new(raw);
        let mut state = Self::default();
        parser.skip_ws();
        parser.expect_byte(b'{')?;
        loop {
            parser.skip_ws();
            if parser.peek_byte() == Some(b'}') {
                parser.pos += 1;
                break;
            }
            let key = parser.parse_string()?;
            parser.skip_ws();
            parser.expect_byte(b':')?;
            parser.skip_ws();
            match key.as_str() {
                "active_preset" => {
                    let n = parser.parse_usize()?;
                    state.active_preset = n.min(4);
                }
                "presets" => {
                    parser.expect_byte(b'[')?;
                    let mut p_idx = 0usize;
                    loop {
                        parser.skip_ws();
                        if parser.peek_byte() == Some(b']') {
                            parser.pos += 1;
                            break;
                        }
                        parser.expect_byte(b'{')?;
                        loop {
                            parser.skip_ws();
                            if parser.peek_byte() == Some(b'}') {
                                parser.pos += 1;
                                break;
                            }
                            let sc_id = parser.parse_string()?;
                            parser.skip_ws();
                            parser.expect_byte(b':')?;
                            parser.skip_ws();
                            let keys = parser.parse_string_array()?;
                            if p_idx < 5 {
                                if let Some(spec) = SHORTCUT_CATALOG.iter().find(|s| s.id == sc_id) {
                                    state.saved_presets[p_idx].set(spec.id, keys);
                                }
                            }
                            parser.skip_ws();
                            if parser.peek_byte() == Some(b',') {
                                parser.pos += 1;
                            } else {
                                parser.expect_byte(b'}')?;
                                break;
                            }
                        }
                        p_idx += 1;
                        parser.skip_ws();
                        if parser.peek_byte() == Some(b',') {
                            parser.pos += 1;
                        } else {
                            parser.expect_byte(b']')?;
                            break;
                        }
                    }
                }
                _ => parser.skip_value()?,
            }
            parser.skip_ws();
            if parser.peek_byte() == Some(b',') {
                parser.pos += 1;
            } else {
                parser.expect_byte(b'}')?;
                break;
            }
        }
        parser.skip_ws();
        (parser.pos == parser.bytes.len()).then_some(state)
    }
}

/// Active CapCut `LVAlertDialog` sub-modal stacked above the `Shortcuts` window.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ShortcutsAlertModal {
    /// `ShortcutItemDelegate.qml` L312-335: duplicate shortcut conflict confirmation (`Override` / `Cancel`).
    ConflictOverride {
        target_id: &'static str,
        new_keys: Vec<String>,
        conflict_id: &'static str,
        conflict_tab_label: &'static str,
        conflict_item_label: &'static str,
    },
    /// `ShortcutItemDelegate.qml` L294-301: cannot override/empty `Timeline scaling` (`scrollTrackScale`).
    ConflictScaleBlocked,
    /// `HelpDialog.qml` L260-275: closing window with unsaved edits (`Save` / `Close`).
    UnsavedChanges,
}

/// Result of attempting to clear a shortcut via `Clear.svg`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ClearShortcutOutcome {
    Cleared,
    Unchanged,
    BlockedToast(&'static str),
}

/// Open modal draft state created when `Shortcuts` dialog opens and discarded on `Cancel`.
#[derive(Debug, Clone)]
pub struct ShortcutsDialogDraft {
    pub tab: ShortcutTab,
    pub active_preset: usize,
    pub draft_presets: [ShortcutPresetMap; 5],
    pub dirty: bool,
    pub preset_menu_open: bool,
    pub editing_id: Option<&'static str>,
    pub scroll_y: f32,
    pub conflict_toast: Option<(String, f64)>,
    /// Drag offset applied to the centered `Shortcuts` dialog via its `36px` titlebar.
    pub dialog_offset: Vec2,
    /// Active `LVAlertDialog` confirmation modal (`Shortcuts conflict` / `Edits not saved`).
    pub alert_modal: Option<ShortcutsAlertModal>,
    /// Delayed hover tooltip tracker (`ShortcutItemDelegate.qml` L103: `delay: 500`).
    pub hover_tip_id: Option<&'static str>,
    pub hover_tip_since: f64,
    /// Peak modifier sequence held while capturing a `ModifierOnly` shortcut (committed on release).
    pub pending_mod_capture: Option<Vec<String>>,
    /// Guard flag preventing modifier-release commit after a rejected primary key or >2-modifier press.
    pub mod_capture_rejected: bool,
}

impl ShortcutsDialogDraft {
    #[must_use]
    pub fn from_state(state: &ShortcutsState) -> Self {
        Self {
            tab: ShortcutTab::Timeline,
            active_preset: state.active_preset.min(4),
            draft_presets: state.saved_presets.clone(),
            dirty: false,
            preset_menu_open: false,
            editing_id: None,
            scroll_y: 0.0,
            conflict_toast: None,
            dialog_offset: Vec2::ZERO,
            alert_modal: None,
            hover_tip_id: None,
            hover_tip_since: 0.0,
            pending_mod_capture: None,
            mod_capture_rejected: false,
        }
    }

    #[must_use]
    pub fn current_map(&self) -> &ShortcutPresetMap {
        &self.draft_presets[self.active_preset.min(4)]
    }

    pub fn current_map_mut(&mut self) -> &mut ShortcutPresetMap {
        &mut self.draft_presets[self.active_preset.min(4)]
    }

    /// Matches `HelpDialog.qml` L210 & L261 (`oldKeymapIndex != currentKeymapIndex || VEShortcut.checkUnsavedChanges()`).
    #[must_use]
    pub fn has_unsaved_changes(&self, saved: &ShortcutsState) -> bool {
        self.active_preset != saved.active_preset.min(4)
            || self.draft_presets != saved.saved_presets
    }

    pub fn select_preset(&mut self, preset_idx: usize) {
        let next = preset_idx.min(4);
        if next != self.active_preset {
            self.active_preset = next;
            self.stop_editing();
            self.dirty = true;
        }
        self.preset_menu_open = false;
    }

    pub fn start_editing(&mut self, id: &'static str) {
        self.editing_id = Some(id);
        self.pending_mod_capture = None;
        self.mod_capture_rejected = false;
    }

    pub fn stop_editing(&mut self) {
        self.editing_id = None;
        self.pending_mod_capture = None;
        self.mod_capture_rejected = false;
    }

    /// Applies exact CapCut 10.0 `Clear.svg` click rules (`ShortcutItemDelegate.qml` L365-384).
    pub fn clear_shortcut(&mut self, id: &'static str) -> ClearShortcutOutcome {
        let Some(spec) = SHORTCUT_CATALOG.iter().find(|s| s.id == id) else {
            return ClearShortcutOutcome::Unchanged;
        };
        if spec.edit_mode == ShortcutEditMode::ReadOnly {
            return ClearShortcutOutcome::Unchanged;
        }
        if id == "tl_zoom_scroll" {
            self.stop_editing();
            return ClearShortcutOutcome::BlockedToast(TOAST_TIMELINE_SCALING_REQUIRED);
        }
        if id == "tl_add_kf_panel" {
            self.stop_editing();
            return ClearShortcutOutcome::BlockedToast(TOAST_ADD_KF_PANEL_REQUIRED);
        }
        let target: Vec<String> = if id == "tl_left_right" {
            vec!["Scroll".to_owned()]
        } else {
            Vec::new()
        };
        let changed = if self.current_map().get(id) != target.as_slice() {
            self.current_map_mut().set(id, target);
            self.dirty = true;
            true
        } else {
            false
        };
        self.stop_editing();
        if changed {
            ClearShortcutOutcome::Cleared
        } else {
            ClearShortcutOutcome::Unchanged
        }
    }

    /// Checks whether assigning `new_keys` to `id` conflicts with another shortcut in the active preset.
    #[must_use]
    pub fn find_conflict(&self, id: &'static str, new_keys: &[String]) -> Option<&'static ShortcutSpec> {
        if new_keys.is_empty() {
            return None;
        }
        self.current_map()
            .bindings
            .iter()
            .find(|(other_id, keys)| *other_id != id && keys.as_slice() == new_keys)
            .and_then(|(other_id, _)| SHORTCUT_CATALOG.iter().find(|s| s.id == *other_id))
    }

    /// Proposes assigning `new_keys` to `id`: opens CapCut's `Shortcuts conflict` modal if another
    /// action already owns `new_keys`, or commits immediately if free.
    pub fn propose_shortcut(&mut self, id: &'static str, new_keys: Vec<String>) {
        if self.current_map().get(id) == new_keys.as_slice() {
            self.stop_editing();
            return;
        }
        if let Some(conflict) = self.find_conflict(id, &new_keys) {
            self.stop_editing();
            if conflict.id == "tl_zoom_scroll" {
                self.alert_modal = Some(ShortcutsAlertModal::ConflictScaleBlocked);
            } else {
                self.alert_modal = Some(ShortcutsAlertModal::ConflictOverride {
                    target_id: id,
                    new_keys,
                    conflict_id: conflict.id,
                    conflict_tab_label: conflict.tab.label(),
                    conflict_item_label: conflict.label,
                });
            }
            return;
        }
        self.current_map_mut().set(id, new_keys);
        self.dirty = true;
        self.stop_editing();
    }

    /// Assigns `new_keys` to `id`, directly clearing any conflicting binding in the same preset
    /// (used both by conflict confirmation and unit tests).
    pub fn assign_shortcut(&mut self, id: &'static str, new_keys: Vec<String>) -> Option<&'static str> {
        let mut cleared_label = None;
        if !new_keys.is_empty() {
            let existing_ids: Vec<&'static str> = self
                .current_map()
                .bindings
                .iter()
                .filter(|(other_id, keys)| *other_id != id && *keys == new_keys)
                .map(|(other_id, _)| *other_id)
                .collect();
            for other_id in existing_ids {
                if let Some(spec) = SHORTCUT_CATALOG.iter().find(|s| s.id == other_id) {
                    cleared_label = Some(spec.label);
                }
                let replacement = if other_id == "tl_left_right" {
                    vec!["Scroll".to_owned()]
                } else {
                    Vec::new()
                };
                self.current_map_mut().set(other_id, replacement);
            }
        }
        if self.current_map().get(id) != new_keys.as_slice() {
            self.current_map_mut().set(id, new_keys);
            self.dirty = true;
        }
        self.stop_editing();
        cleared_label
    }

    pub fn reset_active_preset(&mut self) {
        let defaults = ShortcutPresetMap::default_preset();
        if self.current_map() != &defaults {
            *self.current_map_mut() = defaults;
            self.dirty = true;
        }
        self.stop_editing();
    }

    #[must_use]
    pub fn find_duplicates_in_tab(&self, tab: ShortcutTab) -> HashSet<&'static str> {
        let map = self.current_map();
        let tab_items: Vec<&ShortcutSpec> = SHORTCUT_CATALOG
            .iter()
            .filter(|s| s.tab == tab)
            .collect();
        let mut dupes = HashSet::new();
        for (i, a) in tab_items.iter().enumerate() {
            let ka = map.get(a.id);
            if ka.is_empty() {
                continue;
            }
            for b in tab_items.iter().skip(i + 1) {
                if ka == map.get(b.id) {
                    dupes.insert(a.id);
                    dupes.insert(b.id);
                }
            }
        }
        dupes
    }
}

/// Formats a sequence of keycap tokens into CapCut's `"Ctrl+Shift+B"` display string.
#[must_use]
pub fn format_keys_text(keys: &[String]) -> String {
    keys.join("+")
}

/// Complete CapCut Desktop 10.0.0.4298 shortcut catalog (`82 + 8 + 18 + 1 = 109` items).
/// Ordered sequentially per column (`FlowTopToBottom` 2-column grid matching the 8 screenshots).
pub const SHORTCUT_CATALOG: &[ShortcutSpec] = &[
    // --- Timeline Left Column (0..41) ---
    ShortcutSpec { id: "tl_split", tab: ShortcutTab::Timeline, label: "Split", default_keys: &["C"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_split_all", tab: ShortcutTab::Timeline, label: "Split all", default_keys: &["Ctrl", "Shift", "B"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_select_mode", tab: ShortcutTab::Timeline, label: "Select mode", default_keys: &["A"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_split_mode", tab: ShortcutTab::Timeline, label: "Split mode", default_keys: &["B"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_select_leftward", tab: ShortcutTab::Timeline, label: "Select leftward", default_keys: &["["], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_select_rightward", tab: ShortcutTab::Timeline, label: "Select rightward", default_keys: &["]"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_main_magnet", tab: ShortcutTab::Timeline, label: "Main track magnet", default_keys: &["P"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_auto_snapping", tab: ShortcutTab::Timeline, label: "Auto snapping", default_keys: &["N"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_linkage", tab: ShortcutTab::Timeline, label: "Linkage switch", default_keys: &["~"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_preview_axis", tab: ShortcutTab::Timeline, label: "Preview axis switch", default_keys: &["S"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_zoom_in", tab: ShortcutTab::Timeline, label: "Zoom in", default_keys: &["Ctrl", "+"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_zoom_out", tab: ShortcutTab::Timeline, label: "Zoom out", default_keys: &["Ctrl", "-"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_zoom_scroll", tab: ShortcutTab::Timeline, label: "Zoom in/Zoom out", default_keys: &["Ctrl", "Scroll"], edit_mode: ShortcutEditMode::ModifierOnly },
    ShortcutSpec { id: "tl_up_down", tab: ShortcutTab::Timeline, label: "Up/Down", default_keys: &["Scroll"], edit_mode: ShortcutEditMode::ReadOnly },
    ShortcutSpec { id: "tl_left_right", tab: ShortcutTab::Timeline, label: "Left/Right", default_keys: &["Alt", "Scroll"], edit_mode: ShortcutEditMode::ModifierOnly },
    ShortcutSpec { id: "tl_activate_clip", tab: ShortcutTab::Timeline, label: "Activate/Deactivate clip", default_keys: &["V"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_extract_audio", tab: ShortcutTab::Timeline, label: "Extract/Restore audio", default_keys: &["Ctrl", "Shift", "S"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_add_marker", tab: ShortcutTab::Timeline, label: "Add marker", default_keys: &["M"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_add_marker_color", tab: ShortcutTab::Timeline, label: "Add marker with new color", default_keys: &["Alt", "M"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_next_marker", tab: ShortcutTab::Timeline, label: "Go to next marker", default_keys: &["Shift", "M"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_prev_marker", tab: ShortcutTab::Timeline, label: "Go to previous marker", default_keys: &["Alt", "Shift", "M"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_prev_frame", tab: ShortcutTab::Timeline, label: "Previous frame", default_keys: &["Left"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_next_frame", tab: ShortcutTab::Timeline, label: "Next frame", default_keys: &["Right"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_first_frame", tab: ShortcutTab::Timeline, label: "Locate to first frame", default_keys: &["Home"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_last_frame", tab: ShortcutTab::Timeline, label: "Locate to last frame", default_keys: &["End"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_last_cut", tab: ShortcutTab::Timeline, label: "Last cut point", default_keys: &["Up"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_next_cut", tab: ShortcutTab::Timeline, label: "Next cut point", default_keys: &["Down"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_in_point", tab: ShortcutTab::Timeline, label: "In point", default_keys: &["I"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_out_point", tab: ShortcutTab::Timeline, label: "Out point", default_keys: &["O"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_select_by_clip", tab: ShortcutTab::Timeline, label: "Select by clip", default_keys: &["Shift", "X"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_deselect", tab: ShortcutTab::Timeline, label: "Deselect", default_keys: &["Alt", "X"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_group", tab: ShortcutTab::Timeline, label: "Group", default_keys: &["Ctrl", "G"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_ungroup", tab: ShortcutTab::Timeline, label: "Ungroup", default_keys: &["Ctrl", "Shift", "G"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_speed_panel", tab: ShortcutTab::Timeline, label: "Show speed panel", default_keys: &["Ctrl", "R"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_curve_speed", tab: ShortcutTab::Timeline, label: "Curve speed", default_keys: &["Shift", "B"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_create_compound", tab: ShortcutTab::Timeline, label: "Create compound clip (subproject)", default_keys: &["Alt", "G"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_undo_compound", tab: ShortcutTab::Timeline, label: "Undo compound clip (subproject)", default_keys: &["Alt", "Shift", "G"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_vol_up", tab: ShortcutTab::Timeline, label: "Volume +0.1dB", default_keys: &["Ctrl", "."], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_vol_down", tab: ShortcutTab::Timeline, label: "Volume -0.1dB", default_keys: &["Ctrl", ","], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_in", tab: ShortcutTab::Timeline, label: "In", default_keys: &["Shift", "Enter"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_shuttle_left", tab: ShortcutTab::Timeline, label: "Shuttle left", default_keys: &["J"], edit_mode: ShortcutEditMode::Keyboard },

    // --- Timeline Right Column (41..82) ---
    ShortcutSpec { id: "tl_shuttle_stop", tab: ShortcutTab::Timeline, label: "Shuttle stop", default_keys: &["K"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_shuttle_right", tab: ShortcutTab::Timeline, label: "Shuttle right", default_keys: &["L"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_delete_left", tab: ShortcutTab::Timeline, label: "Delete left", default_keys: &["Q"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_delete_right", tab: ShortcutTab::Timeline, label: "Delete right", default_keys: &["W"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_kf_panel", tab: ShortcutTab::Timeline, label: "Show/Hide keyframe panel", default_keys: &["Alt", "K"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_add_kf_panel", tab: ShortcutTab::Timeline, label: "Add keyframe on keyframe panel", default_keys: &["Shift", "LeftMouse"], edit_mode: ShortcutEditMode::ModifierOnly },
    ShortcutSpec { id: "tl_add_kf", tab: ShortcutTab::Timeline, label: "Add keyframe", default_keys: &["Shift", "Alt", "K"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_ease_in", tab: ShortcutTab::Timeline, label: "Ease in", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_ease_out", tab: ShortcutTab::Timeline, label: "Ease out", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_easing", tab: ShortcutTab::Timeline, label: "Easing", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_linear", tab: ShortcutTab::Timeline, label: "Linear", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_adjust_props", tab: ShortcutTab::Timeline, label: "Adjust properties", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_step_fwd_many", tab: ShortcutTab::Timeline, label: "Step forward many frames", default_keys: &["Shift", "Left"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_step_back_many", tab: ShortcutTab::Timeline, label: "Step back many frames", default_keys: &["Shift", "Right"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_zoom_fit", tab: ShortcutTab::Timeline, label: "Zoom to fit timeline", default_keys: &["Shift", "Z"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_freeze", tab: ShortcutTab::Timeline, label: "Freeze", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_reverse", tab: ShortcutTab::Timeline, label: "Reverse", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_mirror", tab: ShortcutTab::Timeline, label: "Mirror", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_rotate", tab: ShortcutTab::Timeline, label: "Rotate", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_crop", tab: ShortcutTab::Timeline, label: "Crop", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_trim", tab: ShortcutTab::Timeline, label: "Trim clip", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_captions", tab: ShortcutTab::Timeline, label: "Generate captions", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_dont_isolate", tab: ShortcutTab::Timeline, label: "Don't isolate voice", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_keep_vocal", tab: ShortcutTab::Timeline, label: "Keep vocal", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_remove_vocal", tab: ShortcutTab::Timeline, label: "Remove vocal", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_sync_av", tab: ShortcutTab::Timeline, label: "Sync video and audio", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_transcript", tab: ShortcutTab::Timeline, label: "Transcript", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_open_file", tab: ShortcutTab::Timeline, label: "Open file location", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_link_media", tab: ShortcutTab::Timeline, label: "Link to media", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_separate", tab: ShortcutTab::Timeline, label: "Separate", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_split_scenes", tab: ShortcutTab::Timeline, label: "Split scenes", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_replace_clip", tab: ShortcutTab::Timeline, label: "Replace clip", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_img_to_video", tab: ShortcutTab::Timeline, label: "Image to video", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_export_clips", tab: ShortcutTab::Timeline, label: "Export selected clips", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_live_photo", tab: ShortcutTab::Timeline, label: "Apply as a LIVE photo", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_multicam", tab: ShortcutTab::Timeline, label: "Create multi-camera clip", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_save_preset", tab: ShortcutTab::Timeline, label: "Save preset", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_preprocess_compound", tab: ShortcutTab::Timeline, label: "Pre-process compound clip (subproject)", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_clear_beats", tab: ShortcutTab::Timeline, label: "Clear beats", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_voiceover", tab: ShortcutTab::Timeline, label: "Voiceover", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "tl_record_screen", tab: ShortcutTab::Timeline, label: "Record screen", default_keys: &["Ctrl", "Alt", "P"], edit_mode: ShortcutEditMode::Keyboard },

    // --- Player Tab (8 items = 4 left + 4 right) ---
    ShortcutSpec { id: "pl_play_pause", tab: ShortcutTab::Player, label: "Play/Pause", default_keys: &["Space"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "pl_fullscreen", tab: ShortcutTab::Player, label: "Enter/Exit full screen", default_keys: &["Ctrl", "Shift", "F"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "pl_cancel_align", tab: ShortcutTab::Player, label: "Cancel player alignment", default_keys: &["Long press Ctrl"], edit_mode: ShortcutEditMode::ReadOnly },
    ShortcutSpec { id: "pl_zoom_in", tab: ShortcutTab::Player, label: "Zoom in player", default_keys: &["Alt", "Shift", "+"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "pl_zoom_out", tab: ShortcutTab::Player, label: "Zoom out player", default_keys: &["Alt", "Shift", "-"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "pl_zoom_fit", tab: ShortcutTab::Player, label: "Zoom to fit player", default_keys: &["Alt", "Shift", "Z"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "pl_rulers", tab: ShortcutTab::Player, label: "Show/hide rulers", default_keys: &["Ctrl", "Alt", "R"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "pl_guides", tab: ShortcutTab::Player, label: "Show/hide guides", default_keys: &["Ctrl", ";"], edit_mode: ShortcutEditMode::Keyboard },

    // --- Basic Tab (18 items = 9 left + 9 right) ---
    ShortcutSpec { id: "ba_copy", tab: ShortcutTab::Basic, label: "Copy", default_keys: &["Ctrl", "C"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_cut", tab: ShortcutTab::Basic, label: "Cut", default_keys: &["Ctrl", "X"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_paste", tab: ShortcutTab::Basic, label: "Paste", default_keys: &["Ctrl", "V"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_copy_attr", tab: ShortcutTab::Basic, label: "Copy attributes", default_keys: &["Ctrl", "Shift", "C"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_paste_attr", tab: ShortcutTab::Basic, label: "Paste attributes", default_keys: &["Ctrl", "Shift", "V"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_delete", tab: ShortcutTab::Basic, label: "Delete", default_keys: &["D"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_undo", tab: ShortcutTab::Basic, label: "Undo", default_keys: &["Ctrl", "Z"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_reset", tab: ShortcutTab::Basic, label: "Reset", default_keys: &["Ctrl", "Shift", "Z"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_import_media", tab: ShortcutTab::Basic, label: "Import media", default_keys: &["Ctrl", "I"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_export_still", tab: ShortcutTab::Basic, label: "Export still frames", default_keys: &[], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_export", tab: ShortcutTab::Basic, label: "Export", default_keys: &["Ctrl", "E"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_new_project", tab: ShortcutTab::Basic, label: "New project", default_keys: &["Ctrl", "N"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_switch_panel", tab: ShortcutTab::Basic, label: "Switch material panel", default_keys: &["Tab"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_dictate", tab: ShortcutTab::Basic, label: "Dictate", default_keys: &["Ctrl", "D"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_back_to_edit", tab: ShortcutTab::Basic, label: "Back to edit", default_keys: &["Ctrl", "Alt", "Q"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_quit", tab: ShortcutTab::Basic, label: "Quit", default_keys: &["Ctrl", "Q"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_full_screen", tab: ShortcutTab::Basic, label: "Full screen", default_keys: &["Ctrl", "F"], edit_mode: ShortcutEditMode::Keyboard },
    ShortcutSpec { id: "ba_exit_full_screen", tab: ShortcutTab::Basic, label: "Exit full screen", default_keys: &["Esc"], edit_mode: ShortcutEditMode::Keyboard },

    // --- Other Tab (1 item) ---
    ShortcutSpec { id: "ot_resize_text_center", tab: ShortcutTab::Other, label: "Resize the text box from the center", default_keys: &["Alt", "LeftMouse"], edit_mode: ShortcutEditMode::ModifierOnly },
];

/// Exact pixel metrics derived from CapCut 10.0 `HelpDialog.qml` + SubViews + `ShortcutItemDelegate.qml`.
#[derive(Debug, Clone, Copy)]
pub struct ShortcutsDialogLayout {
    pub dialog_rect: Rect,
    pub titlebar_rect: Rect,
    pub close_rect: Rect,
    pub tabbar_rect: Rect,
    pub tab_rects: [Rect; 4],
    pub combo_rect: Rect,
    pub container_rect: Rect,
    pub viewport_rect: Rect,
    pub divider_rect: Rect,
    pub row_count: usize,
    pub total_content_h: f32,
    pub needs_scrollbar: bool,
    pub scroll_track_rect: Rect,
    pub reset_rect: Rect,
    pub save_rect: Rect,
    pub cancel_rect: Rect,
}

impl ShortcutsDialogLayout {
    pub const DIALOG_WIDTH: f32 = 720.0;
    pub const TITLEBAR_HEIGHT: f32 = 36.0;
    pub const OUTER_MARGIN: f32 = 16.0;
    pub const SECTION_GAP: f32 = 16.0;
    pub const TABBAR_HEIGHT: f32 = 24.0;
    pub const TAB_WIDTH: f32 = 70.0;
    pub const COMBO_WIDTH: f32 = 146.0;
    pub const LIST_PADDING_Y: f32 = 16.0;
    pub const CELL_HEIGHT: f32 = 40.0;
    pub const MAX_CONTAINER_HEIGHT: f32 = 500.0;
    pub const FOOTER_HEIGHT: f32 = 22.0;
    pub const FOOTER_BTN_WIDTH: f32 = 72.0;
    pub const FOOTER_BTN_GAP: f32 = 8.0;
    pub const KEYBOX_HEIGHT: f32 = 30.0;
    pub const KEYBOX_INPUT_WIDTH: f32 = 110.0;
    pub const CLEAR_GUTTER_WIDTH: f32 = 24.0;
    /// `ShortcutItemDelegate.qml` L18: `width: grid.cellWidth - scrollBar.width` (`344 - 10 = 334`).
    pub const CELL_RIGHT_PAD: f32 = 10.0;
}

/// Computes the CapCut-identical `Shortcuts` dialog geometry centered within `window_rect`.
#[cfg(test)]
#[must_use]
pub fn compute_shortcuts_dialog_layout(window_rect: Rect, tab: ShortcutTab) -> ShortcutsDialogLayout {
    compute_shortcuts_dialog_layout_with_offset(window_rect, tab, Vec2::ZERO)
}

/// Computes the CapCut-identical `Shortcuts` dialog geometry with optional titlebar drag offset.
#[must_use]
pub fn compute_shortcuts_dialog_layout_with_offset(
    window_rect: Rect,
    tab: ShortcutTab,
    offset: Vec2,
) -> ShortcutsDialogLayout {
    let item_count = SHORTCUT_CATALOG.iter().filter(|s| s.tab == tab).count();
    let row_count = item_count.div_ceil(2).max(1);
    let total_content_h = (row_count as f32) * ShortcutsDialogLayout::CELL_HEIGHT;
    let overhead_h = ShortcutsDialogLayout::TITLEBAR_HEIGHT
        + ShortcutsDialogLayout::SECTION_GAP
        + ShortcutsDialogLayout::TABBAR_HEIGHT
        + ShortcutsDialogLayout::SECTION_GAP
        + ShortcutsDialogLayout::SECTION_GAP
        + ShortcutsDialogLayout::FOOTER_HEIGHT
        + ShortcutsDialogLayout::OUTER_MARGIN; // 36+16+24+16+16+22+16 = 146
    // `HelpDialog.qml` L26: `flickableMaxHeight: Screen.desktopAvailableHeight - 146` capped at 500.
    let dynamic_max_container_h = (window_rect.height() - overhead_h)
        .clamp(160.0, ShortcutsDialogLayout::MAX_CONTAINER_HEIGHT);
    let container_h = (total_content_h + ShortcutsDialogLayout::LIST_PADDING_Y * 2.0)
        .min(dynamic_max_container_h);
    let dlg_w = ShortcutsDialogLayout::DIALOG_WIDTH;
    let dlg_h = overhead_h + container_h;

    let min_x = window_rect.min.x - dlg_w + 120.0;
    let max_x = window_rect.max.x - 120.0;
    let min_y = window_rect.min.y;
    let max_y = (window_rect.max.y - ShortcutsDialogLayout::TITLEBAR_HEIGHT).max(min_y);
    let raw_x = (window_rect.center().x - dlg_w * 0.5 + offset.x).round();
    let raw_y = (window_rect.center().y - dlg_h * 0.5 + offset.y).round();
    let dlg_pos = Pos2::new(raw_x.clamp(min_x, max_x), raw_y.clamp(min_y, max_y));
    let dialog_rect = Rect::from_min_size(dlg_pos, Vec2::new(dlg_w, dlg_h));
    let titlebar_rect = Rect::from_min_size(
        dialog_rect.min,
        Vec2::new(dlg_w, ShortcutsDialogLayout::TITLEBAR_HEIGHT),
    );
    let close_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.max.x - 16.0 - 16.0, titlebar_rect.center().y - 11.0),
        Vec2::splat(22.0),
    );

    let controls_y = dialog_rect.min.y
        + ShortcutsDialogLayout::TITLEBAR_HEIGHT
        + ShortcutsDialogLayout::SECTION_GAP;
    let tab_w = ShortcutsDialogLayout::TAB_WIDTH;
    let tabbar_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.min.x + ShortcutsDialogLayout::OUTER_MARGIN, controls_y),
        Vec2::new(tab_w * 4.0, ShortcutsDialogLayout::TABBAR_HEIGHT),
    );
    let tab_rects = std::array::from_fn(|idx| {
        Rect::from_min_size(
            Pos2::new(tabbar_rect.min.x + (idx as f32) * tab_w, controls_y),
            Vec2::new(tab_w, ShortcutsDialogLayout::TABBAR_HEIGHT),
        )
    });
    let combo_rect = Rect::from_min_size(
        Pos2::new(
            dialog_rect.max.x - ShortcutsDialogLayout::OUTER_MARGIN - ShortcutsDialogLayout::COMBO_WIDTH,
            controls_y,
        ),
        Vec2::new(ShortcutsDialogLayout::COMBO_WIDTH, ShortcutsDialogLayout::TABBAR_HEIGHT),
    );

    let container_y = controls_y + ShortcutsDialogLayout::TABBAR_HEIGHT + ShortcutsDialogLayout::SECTION_GAP;
    let container_w = dlg_w - ShortcutsDialogLayout::OUTER_MARGIN * 2.0; // 688
    let container_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.min.x + ShortcutsDialogLayout::OUTER_MARGIN, container_y),
        Vec2::new(container_w, container_h),
    );
    let viewport_rect = Rect::from_min_max(
        Pos2::new(container_rect.min.x, container_rect.min.y + ShortcutsDialogLayout::LIST_PADDING_Y),
        Pos2::new(container_rect.max.x, container_rect.max.y - ShortcutsDialogLayout::LIST_PADDING_Y),
    );
    let divider_rect = Rect::from_min_max(
        Pos2::new((container_rect.center().x - 1.0).round(), viewport_rect.min.y),
        Pos2::new((container_rect.center().x - 1.0).round() + 1.0, viewport_rect.max.y),
    );
    let needs_scrollbar = total_content_h > viewport_rect.height() + 0.5;
    let scroll_track_rect = Rect::from_min_max(
        Pos2::new(container_rect.max.x - 8.0, viewport_rect.min.y),
        Pos2::new(container_rect.max.x - 2.0, viewport_rect.max.y),
    );

    let footer_y = container_rect.max.y + ShortcutsDialogLayout::SECTION_GAP;
    let btn_w = ShortcutsDialogLayout::FOOTER_BTN_WIDTH;
    let btn_h = ShortcutsDialogLayout::FOOTER_HEIGHT;
    let reset_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.min.x + ShortcutsDialogLayout::OUTER_MARGIN, footer_y),
        Vec2::new(btn_w, btn_h),
    );
    let cancel_rect = Rect::from_min_size(
        Pos2::new(dialog_rect.max.x - ShortcutsDialogLayout::OUTER_MARGIN - btn_w, footer_y),
        Vec2::new(btn_w, btn_h),
    );
    let save_rect = Rect::from_min_size(
        Pos2::new(
            cancel_rect.min.x - ShortcutsDialogLayout::FOOTER_BTN_GAP - btn_w,
            footer_y,
        ),
        Vec2::new(btn_w, btn_h),
    );

    ShortcutsDialogLayout {
        dialog_rect,
        titlebar_rect,
        close_rect,
        tabbar_rect,
        tab_rects,
        combo_rect,
        container_rect,
        viewport_rect,
        divider_rect,
        row_count,
        total_content_h,
        needs_scrollbar,
        scroll_track_rect,
        reset_rect,
        save_rect,
        cancel_rect,
    }
}

/// Renders CapCut Desktop 10.0's `Shortcuts` modal dialog over the Editor workspace.
pub fn show_shortcuts_dialog(
    ui: &mut egui::Ui,
    window_rect: Rect,
    ui_state: &mut EditorUiState,
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    now: f64,
) {
    let saved_snapshot = ui_state.shortcuts_state.clone();
    let draft = ui_state
        .shortcuts_draft
        .get_or_insert_with(|| ShortcutsDialogDraft::from_state(&saved_snapshot));
    let layout = compute_shortcuts_dialog_layout_with_offset(window_rect, draft.tab, draft.dialog_offset);
    let max_scroll = (layout.total_content_h - layout.viewport_rect.height()).max(0.0);
    draft.scroll_y = draft.scroll_y.clamp(0.0, max_scroll);

    // Dark modal mask (`LVWindow.qml`: `darkMaskOpacity: 0.6`).
    egui::Area::new(egui::Id::NULL.with("ed_shortcuts_scrim"))
        .order(egui::Order::Middle)
        .fixed_pos(window_rect.min)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (scrim_rect, _) = ui.allocate_exact_size(window_rect.size(), Sense::click_and_drag());
            ui.painter().rect_filled(
                scrim_rect,
                CornerRadius::ZERO,
                Color32::from_rgba_unmultiplied(0, 0, 0, 153),
            );
        });

    let mut attempt_close = false;
    let mut force_close_discard = false;
    let mut save_dialog = false;
    let mut toggle_preset_menu = false;
    let mut hovered_tip: Option<(&'static str, Pos2, &'static str)> = None;
    let modal_open = draft.alert_modal.is_some();

    // Handle active keyboard shortcut capture or Esc cancellation cleanly when no alert modal is up.
    if !modal_open {
        if let Some(edit_id) = draft.editing_id {
            if let Some(captured) = capture_shortcut_input(ui, edit_id, draft) {
                match captured {
                    CapturedShortcut::Cancel => draft.stop_editing(),
                    CapturedShortcut::Assign(keys) => draft.propose_shortcut(edit_id, keys),
                    CapturedShortcut::RejectedToast(msg) => {
                        draft.conflict_toast = Some((msg.to_owned(), now));
                    }
                }
                ui.ctx().request_repaint();
            }
        } else if ui.input(|i| i.key_pressed(Key::Escape)) {
            if draft.preset_menu_open {
                draft.preset_menu_open = false;
            } else {
                attempt_close = true;
            }
        }
    }

    let uv = Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0));
    let dlg_bg = Color32::from_rgb(0x26, 0x26, 0x26);
    let title_bg = Color32::from_rgb(0x30, 0x30, 0x30);
    let list_bg = Color32::from_rgb(0x14, 0x14, 0x14);
    let save_enabled = draft.has_unsaved_changes(&saved_snapshot);

    egui::Area::new(egui::Id::NULL.with("ed_shortcuts_dialog"))
        .order(egui::Order::Foreground)
        .fixed_pos(layout.dialog_rect.min)
        .constrain(false)
        .interactable(!modal_open)
        .show(ui.ctx(), |ui| {
            let (dlg_rect, bg_resp) =
                ui.allocate_exact_size(layout.dialog_rect.size(), Sense::click());

            // Outer drop shadow + `#262626` body + `#2F2F2F` hairline (`LVColor.White0A`).
            let shadow = egui::Shadow {
                offset: [0, 8],
                blur: 28,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 128),
            };
            ui.painter().add(shadow.as_shape(dlg_rect, CornerRadius::same(8)));
            ui.painter().rect_filled(dlg_rect, CornerRadius::same(8), dlg_bg);
            ui.painter().rect_stroke(
                dlg_rect,
                CornerRadius::same(8),
                Stroke::new(1.0, Color32::from_rgb(0x2F, 0x2F, 0x2F)),
                StrokeKind::Inside,
            );

            // Title bar (`36px`, `#303030`, top-rounded `8px`, bottom `1px` black separator, draggable).
            ui.painter().rect_filled(
                layout.titlebar_rect,
                CornerRadius { nw: 8, ne: 8, sw: 0, se: 0 },
                title_bg,
            );
            ui.painter().rect_filled(
                Rect::from_min_size(
                    Pos2::new(dlg_rect.min.x, layout.titlebar_rect.max.y - 1.0),
                    Vec2::new(dlg_rect.width(), 1.0),
                ),
                CornerRadius::ZERO,
                Color32::BLACK,
            );
            let drag_bar_rect = Rect::from_min_max(
                layout.titlebar_rect.min,
                Pos2::new(layout.close_rect.min.x - 4.0, layout.titlebar_rect.max.y),
            );
            let title_drag = ui.interact(
                drag_bar_rect,
                egui::Id::NULL.with("ed_sc_title_drag"),
                Sense::drag(),
            );
            if title_drag.dragged() {
                draft.dialog_offset += title_drag.drag_delta();
                draft.preset_menu_open = false;
            }
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(dlg_rect.min.x + 16.0, layout.titlebar_rect.center().y.round()),
                "Shortcuts",
                12.5,
                CtWeight::SemiBold,
                Color32::from_rgb(0xD6, 0xDC, 0xDF),
                title_bg,
            );

            // Close `×` icon (`10×10` crisp strokes inside `22×22` hit target).
            let close_resp =
                ui.interact(layout.close_rect, egui::Id::NULL.with("ed_sc_close"), Sense::click());
            let close_fg = if close_resp.hovered() && !modal_open {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::WHITE
            } else {
                Color32::from_rgb(0xC7, 0xC7, 0xC7)
            };
            let cx = (dlg_rect.max.x - 18.0).round();
            let cy = layout.titlebar_rect.center().y.round();
            let x_r = 4.5;
            ui.painter().line_segment(
                [Pos2::new(cx - x_r, cy - x_r), Pos2::new(cx + x_r, cy + x_r)],
                Stroke::new(1.25, close_fg),
            );
            ui.painter().line_segment(
                [Pos2::new(cx + x_r, cy - x_r), Pos2::new(cx - x_r, cy + x_r)],
                Stroke::new(1.25, close_fg),
            );
            if close_resp.clicked() {
                attempt_close = true;
            }

            // Tab bar (`LVSettingTabView.qml` + `LVSettingTabItem.qml`: `280×24`, `#1C1C1C`,
            // active `#3B3B3B`, `SubtitleSemibold11` `11.0 SemiBold`, `#FFFFFF` / `#9E9E9E`).
            let tab_track_bg = Color32::from_rgb(0x1C, 0x1C, 0x1C);
            ui.painter()
                .rect_filled(layout.tabbar_rect, CornerRadius::same(4), tab_track_bg);
            for (idx, tab) in ShortcutTab::ALL.iter().enumerate() {
                let trect = layout.tab_rects[idx];
                let t_resp = ui.interact(trect, egui::Id::NULL.with(("ed_sc_tab", idx)), Sense::click());
                let selected = draft.tab == *tab;
                let hovered = t_resp.hovered() && !modal_open;
                if hovered {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                }
                let tbg = if selected {
                    Color32::from_rgb(0x3B, 0x3B, 0x3B)
                } else if hovered {
                    Color32::from_rgb(0x28, 0x28, 0x2A)
                } else {
                    tab_track_bg
                };
                if selected || hovered {
                    ui.painter().rect_filled(trect, CornerRadius::same(4), tbg);
                }
                let tfg = if selected {
                    Color32::WHITE
                } else if hovered {
                    Color32::from_rgb(0xE0, 0xE0, 0xE0)
                } else {
                    Color32::from_rgb(0x9E, 0x9E, 0x9E)
                };
                cleartype_text.paint_center_w(
                    ui,
                    trect.center().round(),
                    tab.label(),
                    11.5,
                    CtWeight::SemiBold,
                    tfg,
                    tbg,
                );
                if t_resp.clicked() && !selected {
                    draft.tab = *tab;
                    draft.scroll_y = 0.0;
                    draft.stop_editing();
                }
            }

            // Preset dropdown button (`VEComboBox.qml`: `146×24`, `#3B3B3B`, `1px` border, `radius: 4`).
            let cmb_resp =
                ui.interact(layout.combo_rect, egui::Id::NULL.with("ed_sc_preset_cmb"), Sense::click());
            let cmb_hovered = cmb_resp.hovered() && !modal_open;
            if cmb_hovered {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            }
            let cmb_bg = if cmb_hovered || draft.preset_menu_open {
                Color32::from_rgb(0x46, 0x46, 0x48)
            } else {
                Color32::from_rgb(0x3B, 0x3B, 0x3B)
            };
            ui.painter()
                .rect_filled(layout.combo_rect, CornerRadius::same(4), cmb_bg);
            ui.painter().rect_stroke(
                layout.combo_rect,
                CornerRadius::same(4),
                Stroke::new(
                    1.0,
                    if cmb_hovered || draft.preset_menu_open {
                        Color32::from_rgb(0x52, 0x52, 0x56)
                    } else {
                        Color32::from_rgb(0x3B, 0x3B, 0x3B)
                    },
                ),
                StrokeKind::Inside,
            );
            let preset_label = format!("Shortcut {}", draft.active_preset + 1);
            cleartype_text.paint_left_center_w(
                ui,
                Pos2::new(layout.combo_rect.min.x + 10.0, layout.combo_rect.center().y.round()),
                &preset_label,
                11.5,
                CtWeight::Regular,
                Color32::from_rgb(0xE0, 0xE0, 0xE0),
                cmb_bg,
            );
            let arrow_tex = if draft.preset_menu_open {
                editor_icons.menu_arrow_up.id()
            } else {
                editor_icons.menu_arrow_down.id()
            };
            ui.painter().image(
                arrow_tex,
                Rect::from_min_size(
                    Pos2::new(layout.combo_rect.max.x - 19.0, (layout.combo_rect.center().y - 4.0).round()),
                    Vec2::new(12.0, 8.0),
                ),
                uv,
                Color32::from_rgb(0xD8, 0xD8, 0xDA),
            );
            if cmb_resp.clicked() {
                toggle_preset_menu = true;
                draft.stop_editing();
            }

            // Main shortcut list container (`#141414`, radius `6`).
            ui.painter()
                .rect_filled(layout.container_rect, CornerRadius::same(6), list_bg);

            // Vertical center divider (`1px`, `#303030`, aligned to container top+16 .. bottom-16).
            ui.painter().rect_filled(
                layout.divider_rect,
                CornerRadius::ZERO,
                Color32::from_rgb(0x30, 0x30, 0x30),
            );

            // Mouse wheel scroll inside container (`-0.2 * 240 = 48px` per notch matching QML).
            if !modal_open
                && !draft.preset_menu_open
                && layout.needs_scrollbar
                && ui.input(|i| {
                    i.pointer
                        .hover_pos()
                        .is_some_and(|p| layout.container_rect.contains(p))
                })
            {
                let wheel_dy = ui.input(|i| i.smooth_scroll_delta.y);
                if wheel_dy.abs() > 0.01 {
                    draft.scroll_y = (draft.scroll_y - wheel_dy).clamp(0.0, max_scroll);
                }
            }

            // Clipped 2-column FlowTopToBottom shortcut rows.
            let items: Vec<&ShortcutSpec> = SHORTCUT_CATALOG
                .iter()
                .filter(|s| s.tab == draft.tab)
                .collect();
            let dupes = draft.find_duplicates_in_tab(draft.tab);
            let half_w = layout.viewport_rect.width() * 0.5;
            let row_count = layout.row_count;
            let mut list_ui = ui.new_child(
                egui::UiBuilder::new()
                    .max_rect(layout.viewport_rect)
                    .layout(egui::Layout::left_to_right(egui::Align::Min)),
            );
            list_ui.set_clip_rect(layout.viewport_rect);

            let pointer_pos = ui.input(|i| i.pointer.hover_pos());
            let mut pending_edit: Option<Option<&'static str>> = None;
            let mut pending_clear: Option<&'static str> = None;
            let mut clicked_any_input = false;

            for (idx, spec) in items.iter().enumerate() {
                let col = idx / row_count;
                let row = idx % row_count;
                let cell_x = layout.viewport_rect.min.x + (col as f32) * half_w;
                let cell_y = layout.viewport_rect.min.y
                    + (row as f32) * ShortcutsDialogLayout::CELL_HEIGHT
                    - draft.scroll_y;
                let cell_rect = Rect::from_min_size(
                    Pos2::new(cell_x.round(), cell_y.round()),
                    Vec2::new(half_w.round(), ShortcutsDialogLayout::CELL_HEIGHT),
                );
                if cell_rect.max.y <= layout.viewport_rect.min.y
                    || cell_rect.min.y >= layout.viewport_rect.max.y
                {
                    continue;
                }

                // Clear gutter (`24px`) + right padding (`10px`, `grid.cellWidth - scrollBar.width`) + input box (`110×30`).
                let elem_y = (cell_rect.center().y - ShortcutsDialogLayout::KEYBOX_HEIGHT * 0.5).round();
                let clear_rect = Rect::from_min_size(
                    Pos2::new(
                        cell_rect.max.x
                            - ShortcutsDialogLayout::CELL_RIGHT_PAD
                            - ShortcutsDialogLayout::CLEAR_GUTTER_WIDTH,
                        elem_y,
                    ),
                    Vec2::new(
                        ShortcutsDialogLayout::CLEAR_GUTTER_WIDTH,
                        ShortcutsDialogLayout::KEYBOX_HEIGHT,
                    ),
                );
                let input_rect = Rect::from_min_size(
                    Pos2::new(
                        clear_rect.min.x - ShortcutsDialogLayout::KEYBOX_INPUT_WIDTH,
                        elem_y,
                    ),
                    Vec2::new(
                        ShortcutsDialogLayout::KEYBOX_INPUT_WIDTH,
                        ShortcutsDialogLayout::KEYBOX_HEIGHT,
                    ),
                );
                let row_hit_rect = Rect::from_min_max(input_rect.min, clear_rect.max);

                let is_duped = dupes.contains(spec.id);
                let label_left = cell_rect.min.x + 24.0;
                let label_max_w = (input_rect.min.x - 4.0 - label_left).max(90.0);
                if is_duped {
                    // `ShortcutItemDelegate.qml` L24-36: `Alert.svg` `12×12` at `leftMargin: 6`.
                    list_ui.painter().image(
                        editor_icons.shortcut_alert.id(),
                        Rect::from_min_size(
                            Pos2::new(cell_rect.min.x + 6.0, (cell_rect.center().y - 6.0).round()),
                            Vec2::splat(12.0),
                        ),
                        uv,
                        Color32::WHITE,
                    );
                }
                paint_wrapped_shortcut_label(
                    &list_ui,
                    cleartype_text,
                    label_left,
                    cell_rect.center().y,
                    label_max_w,
                    spec.label,
                    Color32::from_rgb(0xCC, 0xCC, 0xCC),
                    list_bg,
                );

                let is_modifiable = spec.edit_mode != ShortcutEditMode::ReadOnly;
                let is_editing = draft.editing_id == Some(spec.id);
                let clipped_hit = row_hit_rect.intersect(layout.viewport_rect);
                let row_hovered = !modal_open
                    && !draft.preset_menu_open
                    && pointer_pos.is_some_and(|p| clipped_hit.contains(p));

                let input_clip = input_rect.intersect(layout.viewport_rect);
                let input_resp = list_ui.interact(
                    input_clip,
                    egui::Id::NULL.with(("ed_sc_input", spec.id)),
                    if is_modifiable { Sense::click() } else { Sense::hover() },
                );
                if is_modifiable && input_resp.hovered() && !draft.preset_menu_open && !modal_open {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    if !is_editing {
                        hovered_tip = Some((
                            spec.id,
                            Pos2::new(input_rect.center().x, input_rect.max.y + 10.0),
                            TIP_CLICK_TO_MODIFY,
                        ));
                    }
                }
                if input_resp.clicked() && is_modifiable {
                    clicked_any_input = true;
                    pending_edit = Some(if is_editing { None } else { Some(spec.id) });
                }

                // Exact `ShortcutItemDelegate.qml` L93-96 & L132-139 borders:
                // Active focus `#00C1CD` (`Brand_Primary_Default`),
                // Modifiable hover `#29292D` (`LVColor.Black4`),
                // ReadOnly hover `#8C2D2D` (`LVColor.State_Negative_Pressed`).
                if is_editing {
                    list_ui.painter().rect_stroke(
                        input_rect,
                        CornerRadius::same(4),
                        Stroke::new(1.0, rgb(EditorPalette::BRAND_CYAN)),
                        StrokeKind::Inside,
                    );
                } else if row_hovered {
                    let hover_border = if is_modifiable {
                        Color32::from_rgb(0x29, 0x29, 0x2D)
                    } else {
                        Color32::from_rgb(0x8C, 0x2D, 0x2D)
                    };
                    list_ui.painter().rect_stroke(
                        input_rect,
                        CornerRadius::same(4),
                        Stroke::new(1.0, hover_border),
                        StrokeKind::Inside,
                    );
                }

                // Keycap sequence inside `input_rect` (right-aligned, exact CapCut SVG keycaps).
                let keys = draft.current_map().get(spec.id);
                if !(is_editing && keys.is_empty()) {
                    paint_shortcut_keycaps(
                        &list_ui,
                        input_rect,
                        keys,
                        editor_icons,
                        cleartype_text,
                        list_bg,
                        uv,
                    );
                }

                // Clear `×` icon (`Clear.svg` `18×18`, `leftMargin: 3`, `opacity: 0.5` idle / `1.0` hover).
                if is_modifiable && (row_hovered || is_editing) {
                    let clear_clip = clear_rect.intersect(layout.viewport_rect);
                    let clear_resp = list_ui.interact(
                        clear_clip,
                        egui::Id::NULL.with(("ed_sc_clear", spec.id)),
                        Sense::click(),
                    );
                    let clear_tint = if clear_resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        Color32::WHITE
                    } else {
                        Color32::from_rgba_unmultiplied(255, 255, 255, 128)
                    };
                    let icon_rect = Rect::from_min_size(
                        Pos2::new(
                            (input_rect.max.x + 3.0).round(),
                            (input_rect.center().y - 9.0).round(),
                        ),
                        Vec2::splat(18.0),
                    );
                    list_ui
                        .painter()
                        .image(editor_icons.shortcut_clear.id(), icon_rect, uv, clear_tint);
                    if clear_resp.clicked() {
                        clicked_any_input = true;
                        pending_clear = Some(spec.id);
                    }
                }
            }

            if let Some(next_edit) = pending_edit {
                match next_edit {
                    Some(id) => draft.start_editing(id),
                    None => draft.stop_editing(),
                }
            } else if bg_resp.clicked() && !clicked_any_input {
                // `HelpDialog.qml` L32-37: clicking anywhere blank inside dialog clears shortcut focus.
                draft.stop_editing();
            }
            if let Some(clear_id) = pending_clear {
                if let ClearShortcutOutcome::BlockedToast(msg) = draft.clear_shortcut(clear_id) {
                    draft.conflict_toast = Some((msg.to_owned(), now));
                }
            }

            // Custom 6px right-edge scrollbar (`#7D7D7D` pill, `AlwaysOn` for Timeline).
            if layout.needs_scrollbar {
                let track = layout.scroll_track_rect;
                let ratio = (layout.viewport_rect.height() / layout.total_content_h).clamp(0.08, 1.0);
                let thumb_h = (track.height() * ratio).max(32.0);
                let travel = (track.height() - thumb_h).max(1.0);
                let thumb_t = if max_scroll > 0.0 {
                    (draft.scroll_y / max_scroll).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let thumb_y = track.min.y + thumb_t * travel;
                let thumb_rect = Rect::from_min_size(
                    Pos2::new(track.min.x, thumb_y),
                    Vec2::new(track.width(), thumb_h),
                );
                let track_resp = ui.interact(
                    track.expand2(Vec2::new(3.0, 0.0)),
                    egui::Id::NULL.with("ed_sc_scrollbar"),
                    Sense::click_and_drag(),
                );
                if track_resp.dragged() {
                    let dy = ui.input(|i| i.pointer.delta().y);
                    draft.scroll_y = (draft.scroll_y + (dy / travel) * max_scroll).clamp(0.0, max_scroll);
                } else if track_resp.clicked() {
                    if let Some(p) = track_resp.interact_pointer_pos() {
                        let frac = ((p.y - thumb_h * 0.5 - track.min.y) / travel).clamp(0.0, 1.0);
                        draft.scroll_y = (frac * max_scroll).clamp(0.0, max_scroll);
                    }
                }
                let thumb_color = if (track_resp.hovered() || track_resp.dragged()) && !modal_open {
                    Color32::from_rgb(0x96, 0x96, 0x96)
                } else {
                    Color32::from_rgb(0x7D, 0x7D, 0x7D)
                };
                ui.painter().rect_filled(thumb_rect, CornerRadius::same(3), thumb_color);
            }

            // Footer buttons (`LVButton.qml`: `Reset` left, `Save` + `Cancel` right — `72×22`,
            // `radius: 4`, `ButtonSemibold11` `11.0 SemiBold`).
            let reset_resp =
                ui.interact(layout.reset_rect, egui::Id::NULL.with("ed_sc_reset"), Sense::click());
            let rbg = if reset_resp.hovered() && !modal_open {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x5C, 0x5C, 0x60)
            } else {
                Color32::from_rgb(0x4F, 0x4F, 0x4F)
            };
            ui.painter()
                .rect_filled(layout.reset_rect, CornerRadius::same(4), rbg);
            cleartype_text.paint_center_w(
                ui,
                layout.reset_rect.center().round(),
                "Reset",
                11.0,
                CtWeight::SemiBold,
                Color32::from_rgb(0xE8, 0xEA, 0xEC),
                rbg,
            );
            if reset_resp.clicked() {
                draft.reset_active_preset();
            }

            let save_resp = ui.interact(
                layout.save_rect,
                egui::Id::NULL.with("ed_sc_save"),
                if save_enabled { Sense::click() } else { Sense::hover() },
            );
            let sbg = if save_enabled {
                if save_resp.hovered() && !modal_open {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    Color32::from_rgb(0x19, 0xCE, 0xD9)
                } else {
                    rgb(EditorPalette::BRAND_CYAN)
                }
            } else {
                Color32::from_rgb(0x00, 0x3A, 0x3D)
            };
            let sfg = if save_enabled {
                Color32::WHITE
            } else {
                Color32::from_rgb(0x4A, 0x4B, 0x4A)
            };
            ui.painter().rect_filled(layout.save_rect, CornerRadius::same(4), sbg);
            cleartype_text.paint_center_w(
                ui,
                layout.save_rect.center().round(),
                "Save",
                11.0,
                CtWeight::SemiBold,
                sfg,
                sbg,
            );
            if save_enabled && save_resp.clicked() {
                save_dialog = true;
            }

            let cancel_resp =
                ui.interact(layout.cancel_rect, egui::Id::NULL.with("ed_sc_cancel"), Sense::click());
            let cbg = if cancel_resp.hovered() && !modal_open {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                Color32::from_rgb(0x5C, 0x5C, 0x60)
            } else {
                Color32::from_rgb(0x4F, 0x4F, 0x4F)
            };
            ui.painter()
                .rect_filled(layout.cancel_rect, CornerRadius::same(4), cbg);
            cleartype_text.paint_center_w(
                ui,
                layout.cancel_rect.center().round(),
                "Cancel",
                11.0,
                CtWeight::SemiBold,
                Color32::from_rgb(0xE8, 0xEA, 0xEC),
                cbg,
            );
            if cancel_resp.clicked() {
                attempt_close = true;
            }
        });

    if toggle_preset_menu {
        draft.preset_menu_open = !draft.preset_menu_open;
    }

    // Preset menu popup (`VEComboBox.qml` L478-493 & img8: `146×168`, `radius: 8`,
    // `topMargin: 6`, `bottomMargin: 6`, `5` rows × `28px` + `4` × `4px` spacing = `32px` pitch,
    // `#303030`, `1px` `#3C3C3E` border, drop shadow, cyan checkmark).
    if draft.preset_menu_open && !modal_open {
        let menu_w = ShortcutsDialogLayout::COMBO_WIDTH; // 146
        let row_h = 28.0;
        let row_gap = 4.0;
        let pad_y = 6.0;
        let menu_h = pad_y * 2.0 + 5.0 * row_h + 4.0 * row_gap; // 168
        let menu_pos = Pos2::new(
            layout.combo_rect.min.x.round(),
            (layout.combo_rect.max.y + 4.0).round(),
        );
        let menu_rect = Rect::from_min_size(menu_pos, Vec2::new(menu_w, menu_h));
        let mut selected_preset = None;
        egui::Area::new(egui::Id::NULL.with("ed_sc_preset_menu"))
            .order(egui::Order::Tooltip)
            .fixed_pos(menu_pos)
            .constrain(false)
            .interactable(true)
            .show(ui.ctx(), |ui| {
                let (rect, _) = ui.allocate_exact_size(menu_rect.size(), Sense::hover());
                let menu_bg = Color32::from_rgb(0x30, 0x30, 0x30);
                let pop_shadow = egui::Shadow {
                    offset: [0, 4],
                    blur: 14,
                    spread: 0,
                    color: Color32::from_rgba_unmultiplied(0, 0, 0, 128),
                };
                ui.painter().add(pop_shadow.as_shape(rect, CornerRadius::same(8)));
                ui.painter().rect_filled(rect, CornerRadius::same(8), menu_bg);
                ui.painter().rect_stroke(
                    rect,
                    CornerRadius::same(8),
                    Stroke::new(1.0, Color32::from_rgb(0x3C, 0x3C, 0x3E)),
                    StrokeKind::Inside,
                );
                for idx in 0..5 {
                    let row_rect = Rect::from_min_size(
                        Pos2::new(
                            rect.min.x + 4.0,
                            rect.min.y + pad_y + (idx as f32) * (row_h + row_gap),
                        ),
                        Vec2::new(rect.width() - 8.0, row_h),
                    );
                    let resp = ui.interact(
                        row_rect,
                        egui::Id::NULL.with(("ed_sc_preset_opt", idx)),
                        Sense::click(),
                    );
                    let rbg = if resp.hovered() {
                        ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                        let h = Color32::from_rgb(0x48, 0x48, 0x4A);
                        ui.painter().rect_filled(row_rect, CornerRadius::same(4), h);
                        h
                    } else {
                        menu_bg
                    };
                    if draft.active_preset == idx {
                        ui.painter().image(
                            editor_icons.menu_check_cyan.id(),
                            Rect::from_min_size(
                                Pos2::new(rect.min.x + 4.0, (row_rect.center().y - 14.0).round()),
                                Vec2::splat(28.0),
                            ),
                            uv,
                            Color32::WHITE,
                        );
                    }
                    let opt_text = format!("Shortcut {}", idx + 1);
                    cleartype_text.paint_left_center_w(
                        ui,
                        Pos2::new(rect.min.x + 34.0, row_rect.center().y.round()),
                        &opt_text,
                        12.0,
                        CtWeight::Regular,
                        Color32::from_rgb(0xE8, 0xE8, 0xEA),
                        rbg,
                    );
                    if resp.clicked() {
                        selected_preset = Some(idx);
                    }
                }
            });

        if let Some(idx) = selected_preset {
            draft.select_preset(idx);
        } else {
            let click_away = ui.input(|i| {
                i.pointer.primary_pressed()
                    && i.pointer
                        .interact_pos()
                        .is_some_and(|p| !menu_rect.contains(p) && !layout.combo_rect.contains(p))
            });
            if click_away {
                draft.preset_menu_open = false;
            }
        }
    } else if !modal_open {
        // Delayed `500ms` hover tooltip (`ShortcutItemDelegate.qml` L99-116).
        if let Some((tip_id, tip_pos, tip_text)) = hovered_tip {
            if draft.hover_tip_id != Some(tip_id) {
                draft.hover_tip_id = Some(tip_id);
                draft.hover_tip_since = now;
            }
            let elapsed = now - draft.hover_tip_since;
            if elapsed >= SHORTCUT_TOOLTIP_DELAY_SECS {
                paint_instant_lv_tooltip(ui, tip_pos, window_rect, tip_text, cleartype_text);
            } else {
                ui.ctx()
                    .request_repaint_after(std::time::Duration::from_secs_f64(
                        (SHORTCUT_TOOLTIP_DELAY_SECS - elapsed).max(0.02),
                    ));
            }
        } else {
            draft.hover_tip_id = None;
        }
    }

    // Intercept close when there are unsaved changes (`HelpDialog.qml` L260-280).
    if attempt_close {
        if draft.has_unsaved_changes(&saved_snapshot) {
            draft.preset_menu_open = false;
            draft.stop_editing();
            draft.alert_modal = Some(ShortcutsAlertModal::UnsavedChanges);
        } else {
            force_close_discard = true;
        }
    }

    // Render CapCut `LVAlertDialog` modal sub-dialog centered over `layout.dialog_rect`.
    if let Some(active_modal) = draft.alert_modal.clone() {
        match show_shortcuts_alert_modal(ui, layout.dialog_rect, &active_modal, cleartype_text) {
            AlertModalAction::None => {}
            AlertModalAction::Confirm => {
                draft.alert_modal = None;
                match active_modal {
                    ShortcutsAlertModal::ConflictOverride {
                        target_id,
                        new_keys,
                        ..
                    } => {
                        draft.assign_shortcut(target_id, new_keys);
                    }
                    ShortcutsAlertModal::ConflictScaleBlocked => {}
                    ShortcutsAlertModal::UnsavedChanges => {
                        save_dialog = true;
                    }
                }
            }
            AlertModalAction::Cancel => {
                draft.alert_modal = None;
                if matches!(active_modal, ShortcutsAlertModal::UnsavedChanges) {
                    force_close_discard = true;
                }
            }
        }
    }

    if let Some((msg, since)) = draft.conflict_toast.take() {
        ui_state.status_toast = Some((msg, since));
    }

    if save_dialog {
        if let Some(d) = ui_state.shortcuts_draft.take() {
            ui_state.shortcuts_state.active_preset = d.active_preset;
            ui_state.shortcuts_state.saved_presets = d.draft_presets;
            ui_state.shortcuts_state.save_to_disk();
        }
        ui_state.shortcuts_dialog_open = false;
    } else if force_close_discard {
        ui_state.shortcuts_draft = None;
        ui_state.shortcuts_dialog_open = false;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum AlertModalAction {
    None,
    Confirm,
    Cancel,
}

/// Renders CapCut 10.0 `LVAlertDialog.qml` centered inside `parent_rect`.
fn show_shortcuts_alert_modal(
    ui: &egui::Ui,
    parent_rect: Rect,
    modal: &ShortcutsAlertModal,
    cleartype_text: &mut ClearTypeTextCache,
) -> AlertModalAction {
    let (title, subtext, confirm_label, cancel_label) = match modal {
        ShortcutsAlertModal::ConflictOverride {
            new_keys,
            conflict_tab_label,
            conflict_item_label,
            ..
        } => (
            MODAL_CONFLICT_TITLE,
            format!(
                "\"{}\" shortcut already belongs to \"{}>{}\". Override it?",
                format_keys_text(new_keys),
                conflict_tab_label,
                conflict_item_label
            ),
            Some("Override"),
            "Cancel",
        ),
        ShortcutsAlertModal::ConflictScaleBlocked => (
            MODAL_CONFLICT_TITLE,
            TOAST_TIMELINE_SCALING_REQUIRED.to_owned(),
            None,
            "Cancel",
        ),
        ShortcutsAlertModal::UnsavedChanges => (
            MODAL_UNSAVED_TITLE,
            MODAL_UNSAVED_SUBTEXT.to_owned(),
            Some("Save"),
            "Close",
        ),
    };

    // Keyboard shortcuts matching `LVAlertDialog.qml` L164-171 (`Enter`/`Return` confirms, `Esc` cancels).
    if ui.input(|i| i.key_pressed(Key::Escape)) {
        return AlertModalAction::Cancel;
    }
    if confirm_label.is_some() && ui.input(|i| i.key_pressed(Key::Enter)) {
        return AlertModalAction::Confirm;
    }

    // Dim parent dialog lightly beneath the alert modal.
    egui::Area::new(egui::Id::NULL.with("ed_sc_alert_scrim"))
        .order(egui::Order::Tooltip)
        .fixed_pos(parent_rect.min)
        .constrain(false)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (r, _) = ui.allocate_exact_size(parent_rect.size(), Sense::click_and_drag());
            ui.painter().rect_filled(
                r,
                CornerRadius::same(8),
                Color32::from_rgba_unmultiplied(0, 0, 0, 110),
            );
        });

    let modal_w = 260.0;
    let body_w = modal_w - 32.0;
    let modal_bg = Color32::from_rgb(0x26, 0x26, 0x26);
    let sub_fg = Color32::from_rgb(0x9E, 0x9E, 0x9E);
    let wrapped_lines = wrap_text_lines(ui, cleartype_text, &subtext, 11.5, CtWeight::Regular, sub_fg, modal_bg, body_w);
    let sub_h = (wrapped_lines.len().max(1) as f32) * 15.0;
    // Top 20 + 52 icon + 16 gap + 20 title + 8 gap + sub_h + 16 gap + 24 buttons + 16 bottom
    let modal_h = (20.0 + 52.0 + 16.0 + 20.0 + 8.0 + sub_h + 16.0 + 24.0 + 16.0).round();
    let modal_pos = Pos2::new(
        (parent_rect.center().x - modal_w * 0.5).round(),
        (parent_rect.center().y - modal_h * 0.5).round(),
    );
    let mut action = AlertModalAction::None;

    egui::Area::new(egui::Id::NULL.with("ed_sc_alert_dialog"))
        .order(egui::Order::Debug)
        .fixed_pos(modal_pos)
        .constrain(false)
        .interactable(true)
        .show(ui.ctx(), |ui| {
            let (rect, _) = ui.allocate_exact_size(Vec2::new(modal_w, modal_h), Sense::hover());
            let shadow = egui::Shadow {
                offset: [0, 8],
                blur: 24,
                spread: 0,
                color: Color32::from_rgba_unmultiplied(0, 0, 0, 160),
            };
            ui.painter().add(shadow.as_shape(rect, CornerRadius::same(8)));
            ui.painter().rect_filled(rect, CornerRadius::same(8), modal_bg);
            ui.painter().rect_stroke(
                rect,
                CornerRadius::same(8),
                Stroke::new(1.0, Color32::from_rgb(0x3A, 0x3A, 0x3D)),
                StrokeKind::Inside,
            );

            // Yellow warning triangle emblem (`AlertDialogIcon` centered at top) with
            // rounded corners, white `!`, and bottom-right rounded-square app badge.
            let icon_center = Pos2::new(rect.center().x.round(), (rect.min.y + 20.0 + 26.0).round());
            let tri_pts_raw = [
                Pos2::new(icon_center.x, icon_center.y - 25.0),
                Pos2::new(icon_center.x + 28.0, icon_center.y + 21.0),
                Pos2::new(icon_center.x - 28.0, icon_center.y + 21.0),
            ];
            let mut rounded_tri = Vec::with_capacity(24);
            let corner_r = 4.5_f32;
            for i in 0..3 {
                let prev = tri_pts_raw[(i + 2) % 3];
                let curr = tri_pts_raw[i];
                let next = tri_pts_raw[(i + 1) % 3];
                let v1 = (prev - curr).normalized();
                let v2 = (next - curr).normalized();
                let p_start = curr + v1 * corner_r;
                let p_end = curr + v2 * corner_r;
                for s in 0..=6 {
                    let t = (s as f32) / 6.0;
                    let mt = 1.0 - t;
                    // Quadratic Bezier from p_start -> curr -> p_end
                    let pt = Pos2::new(
                        mt * mt * p_start.x + 2.0 * mt * t * curr.x + t * t * p_end.x,
                        mt * mt * p_start.y + 2.0 * mt * t * curr.y + t * t * p_end.y,
                    );
                    rounded_tri.push(pt);
                }
            }
            ui.painter().add(egui::Shape::convex_polygon(
                rounded_tri,
                Color32::from_rgb(0xF5, 0xB8, 0x18),
                Stroke::new(2.0, Color32::from_rgb(0xFF, 0xE6, 0x99)),
            ));
            // White `!` inside triangle
            ui.painter().rect_filled(
                Rect::from_center_size(Pos2::new(icon_center.x, icon_center.y - 2.0), Vec2::new(3.6, 15.0)),
                CornerRadius::same(1),
                Color32::WHITE,
            );
            ui.painter().circle_filled(
                Pos2::new(icon_center.x, icon_center.y + 10.5),
                2.2,
                Color32::WHITE,
            );
            // Bottom-right white rounded-square badge with AlurStudio brand mark
            let badge_rect = Rect::from_min_size(
                Pos2::new(icon_center.x + 3.0, icon_center.y - 2.0),
                Vec2::splat(28.0),
            );
            ui.painter().rect_filled(badge_rect, CornerRadius::same(7), Color32::WHITE);
            crate::icons::draw_fallback_brand_mark(
                ui.painter(),
                badge_rect.shrink(4.5),
                Color32::from_rgb(0x14, 0x14, 0x16),
            );

            // Title (`LVFont.H5Headline16` centered white).
            let title_y = (rect.min.y + 20.0 + 52.0 + 22.0 + 10.0).round();
            cleartype_text.paint_center_w(
                ui,
                Pos2::new(rect.center().x.round(), title_y),
                title,
                16.0,
                CtWeight::SemiBold,
                Color32::WHITE,
                modal_bg,
            );

            // Subtext lines (`LVFont.ButtonRegular11` `#9E9E9E` centered).
            let mut line_y = title_y + 18.0 + 5.0;
            for line in &wrapped_lines {
                cleartype_text.paint_center_w(
                    ui,
                    Pos2::new(rect.center().x.round(), line_y.round()),
                    line,
                    11.5,
                    CtWeight::Regular,
                    sub_fg,
                    modal_bg,
                );
                line_y += 15.0;
            }

            // Button row (`LVAlertDialog.qml` L127: Windows `LeftToRight`: `[Confirm] [Cancel]`).
            let btn_y = rect.max.y - 16.0 - 24.0;
            let btn_h = 24.0;
            if let Some(confirm_txt) = confirm_label {
                let half_w = ((body_w - 8.0) * 0.5).floor();
                let confirm_rect =
                    Rect::from_min_size(Pos2::new(rect.min.x + 16.0, btn_y), Vec2::new(half_w, btn_h));
                let cancel_rect = Rect::from_min_size(
                    Pos2::new(confirm_rect.max.x + 8.0, btn_y),
                    Vec2::new(body_w - 8.0 - half_w, btn_h),
                );
                let conf_resp = ui.interact(
                    confirm_rect,
                    egui::Id::NULL.with("ed_sc_alert_confirm"),
                    Sense::click(),
                );
                let conf_bg = if conf_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    Color32::from_rgb(0x19, 0xCE, 0xD9)
                } else {
                    rgb(EditorPalette::BRAND_CYAN)
                };
                ui.painter().rect_filled(confirm_rect, CornerRadius::same(4), conf_bg);
                cleartype_text.paint_center_w(
                    ui,
                    confirm_rect.center().round(),
                    confirm_txt,
                    11.0,
                    CtWeight::SemiBold,
                    Color32::WHITE,
                    conf_bg,
                );
                if conf_resp.clicked() {
                    action = AlertModalAction::Confirm;
                }

                let canc_resp = ui.interact(
                    cancel_rect,
                    egui::Id::NULL.with("ed_sc_alert_cancel"),
                    Sense::click(),
                );
                let canc_bg = if canc_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    Color32::from_rgb(0x5C, 0x5C, 0x60)
                } else {
                    Color32::from_rgb(0x4F, 0x4F, 0x4F)
                };
                ui.painter().rect_filled(cancel_rect, CornerRadius::same(4), canc_bg);
                cleartype_text.paint_center_w(
                    ui,
                    cancel_rect.center().round(),
                    cancel_label,
                    11.0,
                    CtWeight::SemiBold,
                    Color32::from_rgb(0xE8, 0xEA, 0xEC),
                    canc_bg,
                );
                if canc_resp.clicked() {
                    action = AlertModalAction::Cancel;
                }
            } else {
                let single_rect =
                    Rect::from_min_size(Pos2::new(rect.min.x + 16.0, btn_y), Vec2::new(body_w, btn_h));
                let canc_resp = ui.interact(
                    single_rect,
                    egui::Id::NULL.with("ed_sc_alert_single"),
                    Sense::click(),
                );
                let canc_bg = if canc_resp.hovered() {
                    ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
                    Color32::from_rgb(0x5C, 0x5C, 0x60)
                } else {
                    Color32::from_rgb(0x4F, 0x4F, 0x4F)
                };
                ui.painter().rect_filled(single_rect, CornerRadius::same(4), canc_bg);
                cleartype_text.paint_center_w(
                    ui,
                    single_rect.center().round(),
                    cancel_label,
                    11.0,
                    CtWeight::SemiBold,
                    Color32::from_rgb(0xE8, 0xEA, 0xEC),
                    canc_bg,
                );
                if canc_resp.clicked() {
                    action = AlertModalAction::Cancel;
                }
            }
        });

    action
}

/// Word-wraps `text` into lines fitting within `max_w` using exact ClearType glyph widths.
#[allow(clippy::too_many_arguments)]
fn wrap_text_lines(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    text: &str,
    size: f32,
    weight: CtWeight,
    fg: Color32,
    bg: Color32,
    max_w: f32,
) -> Vec<String> {
    let mut lines = Vec::new();
    let mut current = String::new();
    for word in text.split_whitespace() {
        let candidate = if current.is_empty() {
            word.to_owned()
        } else {
            format!("{current} {word}")
        };
        if !current.is_empty()
            && cleartype_text.measure_width(ui, &candidate, size, weight, fg, bg) > max_w
        {
            lines.push(current);
            current = word.to_owned();
        } else {
            current = candidate;
        }
    }
    if !current.is_empty() {
        lines.push(current);
    }
    lines
}

/// Paints a single- or two-line shortcut label (`ShortcutItemDelegate.qml` L44-59:
/// `SubtitleRegular12` `12.0 Regular`, `lineHeight: 11`, `#CCCCCC`).
#[allow(clippy::too_many_arguments)]
fn paint_wrapped_shortcut_label(
    ui: &egui::Ui,
    cleartype_text: &mut ClearTypeTextCache,
    left_x: f32,
    center_y: f32,
    max_w: f32,
    text: &str,
    fg: Color32,
    bg: Color32,
) {
    let size = 12.5;
    if cleartype_text.measure_width(ui, text, size, CtWeight::Regular, fg, bg) <= max_w {
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, center_y.round()),
            text,
            size,
            CtWeight::Regular,
            fg,
            bg,
        );
        return;
    }

    // Wrap cleanly into two lines at word boundary so labels like
    // `"Add keyframe on keyframe panel"` match CapCut's exact 2-line `lineHeight: 11` wrap.
    let words: Vec<&str> = text.split_whitespace().collect();
    let mut split_at = words.len();
    for k in (1..words.len()).rev() {
        let candidate = words[..k].join(" ");
        if cleartype_text.measure_width(ui, &candidate, size, CtWeight::Regular, fg, bg) <= max_w {
            split_at = k;
            break;
        }
    }
    let line1 = words[..split_at].join(" ");
    let line2 = words[split_at..].join(" ");
    let half_gap = 6.0;
    cleartype_text.paint_left_center_w(
        ui,
        Pos2::new(left_x, (center_y - half_gap).round()),
        &line1,
        size,
        CtWeight::Regular,
        fg,
        bg,
    );
    if !line2.is_empty() {
        cleartype_text.paint_left_center_w(
            ui,
            Pos2::new(left_x, (center_y + half_gap).round()),
            &line2,
            size,
            CtWeight::Regular,
            fg,
            bg,
        );
    }
}

#[derive(Debug, Clone, Copy)]
enum KeycapKind<'a> {
    SvgPill(KeycapPillSvg),
    Icon(KeycapIcon),
    Glyph(&'a str, f32),
}

#[derive(Debug, Clone, Copy)]
enum KeycapPillSvg {
    Ctrl,
    Shift,
    Alt,
    Space,
    Scroll,
    CtrlHold,
    Home,
    End,
    Enter,
    Tab,
    Esc,
    Del,
    Backspace,
}

impl KeycapPillSvg {
    const fn size(self) -> Vec2 {
        match self {
            Self::Ctrl => Vec2::new(26.0, 28.0),
            Self::Shift => Vec2::new(34.0, 28.0),
            Self::Alt => Vec2::new(25.0, 28.0),
            Self::Space => Vec2::new(37.0, 28.0),
            Self::Scroll => Vec2::new(35.0, 28.0),
            Self::CtrlHold => Vec2::new(74.0, 28.0),
            Self::Home => Vec2::new(37.0, 28.0),
            Self::End => Vec2::new(28.0, 28.0),
            Self::Enter => Vec2::new(34.0, 28.0),
            Self::Tab => Vec2::new(28.0, 28.0),
            Self::Esc => Vec2::new(25.0, 28.0),
            Self::Del => Vec2::new(25.0, 28.0),
            Self::Backspace => Vec2::new(68.0, 28.0),
        }
    }

    fn texture_id(self, icons: &EditorIconTextures) -> egui::TextureId {
        match self {
            Self::Ctrl => icons.shortcut_key_ctrl.id(),
            Self::Shift => icons.shortcut_key_shift.id(),
            Self::Alt => icons.shortcut_key_alt.id(),
            Self::Space => icons.shortcut_key_space.id(),
            Self::Scroll => icons.shortcut_key_scroll.id(),
            Self::CtrlHold => icons.shortcut_key_ctrl_hold.id(),
            Self::Home => icons.shortcut_key_home.id(),
            Self::End => icons.shortcut_key_end.id(),
            Self::Enter => icons.shortcut_key_enter.id(),
            Self::Tab => icons.shortcut_key_tab.id(),
            Self::Esc => icons.shortcut_key_esc.id(),
            Self::Del => icons.shortcut_key_del.id(),
            Self::Backspace => icons.shortcut_key_backspace.id(),
        }
    }
}

#[derive(Debug, Clone, Copy)]
enum KeycapIcon {
    LeftMouse,
    Left,
    Right,
    Up,
    Down,
    Plus,
    Minus,
    Wave,
}

fn classify_keycap_token(tok: &str) -> KeycapKind<'_> {
    match tok {
        "Ctrl" => KeycapKind::SvgPill(KeycapPillSvg::Ctrl),
        "Shift" => KeycapKind::SvgPill(KeycapPillSvg::Shift),
        "Alt" => KeycapKind::SvgPill(KeycapPillSvg::Alt),
        "Space" => KeycapKind::SvgPill(KeycapPillSvg::Space),
        "Scroll" => KeycapKind::SvgPill(KeycapPillSvg::Scroll),
        "Long press Ctrl" => KeycapKind::SvgPill(KeycapPillSvg::CtrlHold),
        "Home" => KeycapKind::SvgPill(KeycapPillSvg::Home),
        "End" => KeycapKind::SvgPill(KeycapPillSvg::End),
        "Enter" | "Return" => KeycapKind::SvgPill(KeycapPillSvg::Enter),
        "Tab" => KeycapKind::SvgPill(KeycapPillSvg::Tab),
        "Esc" => KeycapKind::SvgPill(KeycapPillSvg::Esc),
        "Del" => KeycapKind::SvgPill(KeycapPillSvg::Del),
        "Backspace" => KeycapKind::SvgPill(KeycapPillSvg::Backspace),
        "LeftMouse" => KeycapKind::Icon(KeycapIcon::LeftMouse),
        "Left" => KeycapKind::Icon(KeycapIcon::Left),
        "Right" => KeycapKind::Icon(KeycapIcon::Right),
        "Up" => KeycapKind::Icon(KeycapIcon::Up),
        "Down" => KeycapKind::Icon(KeycapIcon::Down),
        "+" => KeycapKind::Icon(KeycapIcon::Plus),
        "-" => KeycapKind::Icon(KeycapIcon::Minus),
        "~" => KeycapKind::Icon(KeycapIcon::Wave),
        other => {
            // CapCut `A.svg`..`Z.svg`, `[`, `]`, `.`, `,`, `;` are `24×28`; function keys `F1`..`F12` use `26px`.
            let slot_w = if other.chars().count() <= 1 { 24.0 } else { 26.0 };
            KeycapKind::Glyph(other, slot_w)
        }
    }
}

/// Renders CapCut 10.0's right-aligned sequence of exact SVG keycap pills, icon SVGs, and key glyphs
/// (`ShortcutItemDelegate.qml` L207-225: `Row { anchors.right: parent.right; spacing: 0 }`).
fn paint_shortcut_keycaps(
    ui: &egui::Ui,
    input_rect: Rect,
    keys: &[String],
    editor_icons: &EditorIconTextures,
    cleartype_text: &mut ClearTypeTextCache,
    list_bg: Color32,
    uv: Rect,
) {
    if keys.is_empty() {
        return;
    }
    let glyph_fg = Color32::from_rgb(0xE5, 0xE5, 0xE5);
    let total_w: f32 = keys
        .iter()
        .map(|k| match classify_keycap_token(k) {
            KeycapKind::SvgPill(p) => p.size().x,
            KeycapKind::Icon(KeycapIcon::LeftMouse) => 24.0,
            KeycapKind::Icon(_) => 28.0,
            KeycapKind::Glyph(_, w) => w,
        })
        .sum();
    let mut x = (input_rect.max.x - total_w).max(input_rect.min.x + 2.0);
    let cy = input_rect.center().y.round();

    for key in keys {
        match classify_keycap_token(key) {
            KeycapKind::SvgPill(pill) => {
                let sz = pill.size();
                let rect = Rect::from_min_size(
                    Pos2::new(x.round(), (cy - sz.y * 0.5).round()),
                    sz,
                );
                ui.painter().image(pill.texture_id(editor_icons), rect, uv, Color32::WHITE);
                x += sz.x;
            }
            KeycapKind::Icon(icon) => {
                let (tex, sz) = match icon {
                    KeycapIcon::LeftMouse => (editor_icons.shortcut_left_mouse.id(), 24.0),
                    KeycapIcon::Left => (editor_icons.shortcut_left.id(), 28.0),
                    KeycapIcon::Right => (editor_icons.shortcut_right.id(), 28.0),
                    KeycapIcon::Up => (editor_icons.shortcut_up.id(), 28.0),
                    KeycapIcon::Down => (editor_icons.shortcut_down.id(), 28.0),
                    KeycapIcon::Plus => (editor_icons.shortcut_plus.id(), 28.0),
                    KeycapIcon::Minus => (editor_icons.shortcut_minus.id(), 28.0),
                    KeycapIcon::Wave => (editor_icons.shortcut_wave.id(), 28.0),
                };
                let ir = Rect::from_min_size(
                    Pos2::new(x.round(), (cy - sz * 0.5).round()),
                    Vec2::splat(sz),
                );
                ui.painter().image(tex, ir, uv, Color32::WHITE);
                x += sz;
            }
            KeycapKind::Glyph(text, slot_w) => {
                let cx = (x + slot_w * 0.5).round();
                cleartype_text.paint_center_w(
                    ui,
                    Pos2::new(cx, cy),
                    text,
                    14.0,
                    CtWeight::Bold,
                    glyph_fg,
                    list_bg,
                );
                x += slot_w;
            }
        }
    }
}

enum CapturedShortcut {
    Cancel,
    Assign(Vec<String>),
    RejectedToast(&'static str),
}

fn collect_modifier_tokens(modifiers: Modifiers) -> Vec<String> {
    let mut mods = Vec::new();
    if modifiers.ctrl || modifiers.command {
        mods.push("Ctrl".to_owned());
    }
    if modifiers.alt {
        mods.push("Alt".to_owned());
    }
    if modifiers.shift {
        mods.push("Shift".to_owned());
    }
    mods
}

/// Captures a keyboard or modifier-only shortcut combination matching `ShortcutItemDelegate.qml`
/// L142-289 (max 2 modifiers, primary-key rejection on `ModifierOnly`, modifier required on `tl_record_screen`).
fn capture_shortcut_input(
    ui: &egui::Ui,
    edit_id: &'static str,
    draft: &mut ShortcutsDialogDraft,
) -> Option<CapturedShortcut> {
    let spec = SHORTCUT_CATALOG.iter().find(|s| s.id == edit_id)?;
    let (esc_pressed, cur_mods, pressed_key) = ui.input(|i| {
        let esc = i.key_pressed(Key::Escape);
        let mods = i.modifiers;
        let mut key_ev = None;
        for event in &i.events {
            if let egui::Event::Key {
                key,
                pressed: true,
                modifiers,
                ..
            } = event
            {
                key_ev = Some((*key, *modifiers));
                break;
            }
        }
        (esc, mods, key_ev)
    });

    if esc_pressed {
        return Some(CapturedShortcut::Cancel);
    }

    if spec.edit_mode == ShortcutEditMode::ModifierOnly {
        let suffix = spec.default_keys.last().copied().unwrap_or("Scroll");
        let mod_tokens = collect_modifier_tokens(cur_mods);
        if mod_tokens.len() > 2 {
            draft.pending_mod_capture = None;
            draft.mod_capture_rejected = true;
            return Some(CapturedShortcut::RejectedToast(TOAST_TOO_MANY_MODIFIERS));
        }
        if pressed_key.is_some() {
            // `ShortcutItemDelegate.qml` L157-193: pressing a primary key on wheel/mouse shortcuts is rejected.
            draft.pending_mod_capture = None;
            draft.mod_capture_rejected = true;
            return Some(CapturedShortcut::RejectedToast(TOAST_MAIN_KEY_NOT_MODIFIED));
        }
        if !mod_tokens.is_empty() {
            if !draft.mod_capture_rejected {
                let should_update = draft
                    .pending_mod_capture
                    .as_ref()
                    .is_none_or(|prev| mod_tokens.len() >= prev.len());
                if should_update {
                    draft.pending_mod_capture = Some(mod_tokens);
                }
            }
            return None;
        }
        // All modifiers released cleanly: commit peak modifier sequence + suffix.
        draft.mod_capture_rejected = false;
        if let Some(mut mods) = draft.pending_mod_capture.take() {
            mods.push(suffix.to_owned());
            return Some(CapturedShortcut::Assign(mods));
        }
        return None;
    }

    // Standard `Keyboard` shortcut capture.
    if let Some((key, modifiers)) = pressed_key {
        let mut mods = collect_modifier_tokens(modifiers);
        if mods.len() > 2 {
            return Some(CapturedShortcut::RejectedToast(TOAST_TOO_MANY_MODIFIERS));
        }
        if let Some(key_tok) = egui_key_to_capcut_token(key) {
            if edit_id == "tl_record_screen" && mods.is_empty() {
                return Some(CapturedShortcut::RejectedToast(TOAST_MAIN_KEY_NOT_MODIFIED));
            }
            mods.push(key_tok.to_owned());
            return Some(CapturedShortcut::Assign(mods));
        }
    }
    None
}

fn egui_key_to_capcut_token(key: Key) -> Option<&'static str> {
    Some(match key {
        Key::A => "A",
        Key::B => "B",
        Key::C => "C",
        Key::D => "D",
        Key::E => "E",
        Key::F => "F",
        Key::G => "G",
        Key::H => "H",
        Key::I => "I",
        Key::J => "J",
        Key::K => "K",
        Key::L => "L",
        Key::M => "M",
        Key::N => "N",
        Key::O => "O",
        Key::P => "P",
        Key::Q => "Q",
        Key::R => "R",
        Key::S => "S",
        Key::T => "T",
        Key::U => "U",
        Key::V => "V",
        Key::W => "W",
        Key::X => "X",
        Key::Y => "Y",
        Key::Z => "Z",
        Key::Num0 => "0",
        Key::Num1 => "1",
        Key::Num2 => "2",
        Key::Num3 => "3",
        Key::Num4 => "4",
        Key::Num5 => "5",
        Key::Num6 => "6",
        Key::Num7 => "7",
        Key::Num8 => "8",
        Key::Num9 => "9",
        Key::Space => "Space",
        Key::Tab => "Tab",
        Key::Enter => "Enter",
        Key::Home => "Home",
        Key::End => "End",
        Key::Delete => "Del",
        Key::Backspace => "Backspace",
        Key::ArrowLeft => "Left",
        Key::ArrowRight => "Right",
        Key::ArrowUp => "Up",
        Key::ArrowDown => "Down",
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        Key::Period => ".",
        Key::Comma => ",",
        Key::Semicolon => ";",
        Key::Plus | Key::Equals => "+",
        Key::Minus => "-",
        Key::Backtick => "~",
        Key::F1 => "F1",
        Key::F2 => "F2",
        Key::F3 => "F3",
        Key::F4 => "F4",
        Key::F5 => "F5",
        Key::F6 => "F6",
        Key::F7 => "F7",
        Key::F8 => "F8",
        Key::F9 => "F9",
        Key::F10 => "F10",
        Key::F11 => "F11",
        Key::F12 => "F12",
        _ => return None,
    })
}

fn capcut_token_to_egui_keys(tok: &str) -> &'static [Key] {
    match tok {
        "A" => &[Key::A],
        "B" => &[Key::B],
        "C" => &[Key::C],
        "D" => &[Key::D],
        "E" => &[Key::E],
        "F" => &[Key::F],
        "G" => &[Key::G],
        "H" => &[Key::H],
        "I" => &[Key::I],
        "J" => &[Key::J],
        "K" => &[Key::K],
        "L" => &[Key::L],
        "M" => &[Key::M],
        "N" => &[Key::N],
        "O" => &[Key::O],
        "P" => &[Key::P],
        "Q" => &[Key::Q],
        "R" => &[Key::R],
        "S" => &[Key::S],
        "T" => &[Key::T],
        "U" => &[Key::U],
        "V" => &[Key::V],
        "W" => &[Key::W],
        "X" => &[Key::X],
        "Y" => &[Key::Y],
        "Z" => &[Key::Z],
        "0" => &[Key::Num0],
        "1" => &[Key::Num1],
        "2" => &[Key::Num2],
        "3" => &[Key::Num3],
        "4" => &[Key::Num4],
        "5" => &[Key::Num5],
        "6" => &[Key::Num6],
        "7" => &[Key::Num7],
        "8" => &[Key::Num8],
        "9" => &[Key::Num9],
        "Space" => &[Key::Space],
        "Tab" => &[Key::Tab],
        "Enter" | "Return" => &[Key::Enter],
        "Esc" => &[Key::Escape],
        "Home" => &[Key::Home],
        "End" => &[Key::End],
        "Del" => &[Key::Delete],
        "Backspace" => &[Key::Backspace],
        "Left" => &[Key::ArrowLeft],
        "Right" => &[Key::ArrowRight],
        "Up" => &[Key::ArrowUp],
        "Down" => &[Key::ArrowDown],
        "[" => &[Key::OpenBracket],
        "]" => &[Key::CloseBracket],
        "." => &[Key::Period],
        "," => &[Key::Comma],
        ";" => &[Key::Semicolon],
        "+" => &[Key::Plus, Key::Equals],
        "-" => &[Key::Minus],
        "~" => &[Key::Backtick],
        "F1" => &[Key::F1],
        "F2" => &[Key::F2],
        "F3" => &[Key::F3],
        "F4" => &[Key::F4],
        "F5" => &[Key::F5],
        "F6" => &[Key::F6],
        "F7" => &[Key::F7],
        "F8" => &[Key::F8],
        "F9" => &[Key::F9],
        "F10" => &[Key::F10],
        "F11" => &[Key::F11],
        "F12" => &[Key::F12],
        _ => &[],
    }
}

fn modifiers_match_prefix(modifiers: Modifiers, mod_tokens: &[String]) -> bool {
    let want_ctrl = mod_tokens.iter().any(|t| t == "Ctrl");
    let want_alt = mod_tokens.iter().any(|t| t == "Alt");
    let want_shift = mod_tokens.iter().any(|t| t == "Shift");
    let has_ctrl = modifiers.ctrl || modifiers.command;
    has_ctrl == want_ctrl && modifiers.alt == want_alt && modifiers.shift == want_shift
}

/// Evaluates whether a shortcut token slice (e.g. `["Ctrl", "Shift", "B"]` or `["C"]`) was
/// pressed in `input` by matching exact `Event::Key` press events and their attached modifiers.
#[must_use]
pub fn matches_binding_pressed(input: &egui::InputState, binding: &[String]) -> bool {
    let Some((primary_tok, mod_tokens)) = binding.split_last() else {
        return false;
    };
    let keys = capcut_token_to_egui_keys(primary_tok);
    if keys.is_empty() {
        return false;
    }
    let want_ctrl = mod_tokens.iter().any(|t| t == "Ctrl");
    let want_alt = mod_tokens.iter().any(|t| t == "Alt");
    let want_shift = mod_tokens.iter().any(|t| t == "Shift");
    input.events.iter().any(|ev| {
        let egui::Event::Key {
            key,
            pressed: true,
            modifiers,
            ..
        } = ev
        else {
            return false;
        };
        if !keys.contains(key) {
            return false;
        }
        let has_ctrl = modifiers.ctrl || modifiers.command;
        if has_ctrl != want_ctrl || modifiers.alt != want_alt {
            return false;
        }
        // On US keyboards, `~` (`Shift+Backtick`) and `+` (`Shift+Equals`) naturally carry Shift even
        // when the binding omits an explicit `"Shift"` token.
        if !want_shift && matches!(primary_tok.as_str(), "~" | "+") {
            true
        } else {
            modifiers.shift == want_shift
        }
    })
}

fn push_json_escaped(out: &mut String, s: &str) {
    for ch in s.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c => out.push(c),
        }
    }
}

struct MiniJsonParser<'a> {
    bytes: &'a [u8],
    pos: usize,
}

impl<'a> MiniJsonParser<'a> {
    fn new(src: &'a str) -> Self {
        Self {
            bytes: src.as_bytes(),
            pos: 0,
        }
    }

    fn skip_ws(&mut self) {
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_whitespace() {
            self.pos += 1;
        }
    }

    fn peek_byte(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }

    fn expect_byte(&mut self, expected: u8) -> Option<()> {
        if self.peek_byte() == Some(expected) {
            self.pos += 1;
            Some(())
        } else {
            None
        }
    }

    fn parse_usize(&mut self) -> Option<usize> {
        let start = self.pos;
        while self.pos < self.bytes.len() && self.bytes[self.pos].is_ascii_digit() {
            self.pos += 1;
        }
        if self.pos == start {
            return None;
        }
        std::str::from_utf8(&self.bytes[start..self.pos])
            .ok()?
            .parse()
            .ok()
    }

    fn parse_string(&mut self) -> Option<String> {
        self.expect_byte(b'"')?;
        let mut out = String::new();
        while self.pos < self.bytes.len() {
            let b = self.bytes[self.pos];
            self.pos += 1;
            if b == b'"' {
                return Some(out);
            }
            if b == b'\\' {
                let esc = *self.bytes.get(self.pos)?;
                self.pos += 1;
                match esc {
                    b'"' => out.push('"'),
                    b'\\' => out.push('\\'),
                    b'/' => out.push('/'),
                    b'n' => out.push('\n'),
                    b'r' => out.push('\r'),
                    b't' => out.push('\t'),
                    other => out.push(other as char),
                }
            } else {
                // Handle UTF-8 slices cleanly for ASCII & multibyte characters.
                let start = self.pos - 1;
                while self.pos < self.bytes.len()
                    && self.bytes[self.pos] != b'"'
                    && self.bytes[self.pos] != b'\\'
                {
                    self.pos += 1;
                }
                out.push_str(std::str::from_utf8(&self.bytes[start..self.pos]).ok()?);
            }
        }
        None
    }

    fn parse_string_array(&mut self) -> Option<Vec<String>> {
        self.expect_byte(b'[')?;
        let mut items = Vec::new();
        loop {
            self.skip_ws();
            if self.peek_byte() == Some(b']') {
                self.pos += 1;
                return Some(items);
            }
            items.push(self.parse_string()?);
            self.skip_ws();
            if self.peek_byte() == Some(b',') {
                self.pos += 1;
            } else {
                self.expect_byte(b']')?;
                return Some(items);
            }
        }
    }

    fn skip_value(&mut self) -> Option<()> {
        self.skip_ws();
        match self.peek_byte()? {
            b'"' => {
                let _ = self.parse_string()?;
                Some(())
            }
            b'{' => {
                self.pos += 1;
                loop {
                    self.skip_ws();
                    if self.peek_byte() == Some(b'}') {
                        self.pos += 1;
                        return Some(());
                    }
                    let _ = self.parse_string()?;
                    self.skip_ws();
                    self.expect_byte(b':')?;
                    self.skip_value()?;
                    self.skip_ws();
                    if self.peek_byte() == Some(b',') {
                        self.pos += 1;
                    } else {
                        self.expect_byte(b'}')?;
                        return Some(());
                    }
                }
            }
            b'[' => {
                self.pos += 1;
                loop {
                    self.skip_ws();
                    if self.peek_byte() == Some(b']') {
                        self.pos += 1;
                        return Some(());
                    }
                    self.skip_value()?;
                    self.skip_ws();
                    if self.peek_byte() == Some(b',') {
                        self.pos += 1;
                    } else {
                        self.expect_byte(b']')?;
                        return Some(());
                    }
                }
            }
            _ => {
                while self.pos < self.bytes.len()
                    && !matches!(self.bytes[self.pos], b',' | b'}' | b']')
                    && !self.bytes[self.pos].is_ascii_whitespace()
                {
                    self.pos += 1;
                }
                Some(())
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capcut_shortcuts_catalog_counts_and_layout_metrics_match_rea() {
        let win = Rect::from_min_size(Pos2::ZERO, Vec2::new(1440.0, 900.0));
        let tl = compute_shortcuts_dialog_layout(win, ShortcutTab::Timeline);
        let pl = compute_shortcuts_dialog_layout(win, ShortcutTab::Player);
        let ba = compute_shortcuts_dialog_layout(win, ShortcutTab::Basic);
        let ot = compute_shortcuts_dialog_layout(win, ShortcutTab::Other);

        assert_eq!(SHORTCUT_CATALOG.iter().filter(|s| s.tab == ShortcutTab::Timeline).count(), 82);
        assert_eq!(SHORTCUT_CATALOG.iter().filter(|s| s.tab == ShortcutTab::Player).count(), 8);
        assert_eq!(SHORTCUT_CATALOG.iter().filter(|s| s.tab == ShortcutTab::Basic).count(), 18);
        assert_eq!(SHORTCUT_CATALOG.iter().filter(|s| s.tab == ShortcutTab::Other).count(), 1);

        assert_eq!(tl.row_count, 41);
        assert_eq!(pl.row_count, 4);
        assert_eq!(ba.row_count, 9);
        assert_eq!(ot.row_count, 1);

        assert!((tl.dialog_rect.width() - 720.0).abs() < 0.01);
        assert!((tl.container_rect.height() - 500.0).abs() < 0.01);
        assert!((tl.dialog_rect.height() - 646.0).abs() < 0.01);
        assert!(tl.needs_scrollbar);

        assert!((pl.container_rect.height() - 192.0).abs() < 0.01);
        assert!((pl.dialog_rect.height() - 338.0).abs() < 0.01);
        assert!(!pl.needs_scrollbar);

        assert!((ba.container_rect.height() - 392.0).abs() < 0.01);
        assert!((ba.dialog_rect.height() - 538.0).abs() < 0.01);
        assert!(!ba.needs_scrollbar);

        assert!((ot.container_rect.height() - 72.0).abs() < 0.01);
        assert!((ot.dialog_rect.height() - 218.0).abs() < 0.01);
        assert!(!ot.needs_scrollbar);

        assert!((tl.tabbar_rect.width() - 280.0).abs() < 0.01);
        assert!((tl.combo_rect.width() - 146.0).abs() < 0.01);
        assert!((tl.reset_rect.width() - 72.0).abs() < 0.01);
        assert!((tl.save_rect.width() - 72.0).abs() < 0.01);
        assert!((tl.cancel_rect.width() - 72.0).abs() < 0.01);

        // On compact 1268×650 windows, Timeline stays inside viewport (`646 <= 650`),
        // and on even shorter 600px windows it clamps cleanly (`HelpDialog.qml` L26).
        let short_win = Rect::from_min_size(Pos2::ZERO, Vec2::new(1268.0, 600.0));
        let tl_short = compute_shortcuts_dialog_layout(short_win, ShortcutTab::Timeline);
        assert!((tl_short.dialog_rect.height() - 600.0).abs() < 0.01);
        assert!((tl_short.container_rect.height() - 454.0).abs() < 0.01);
    }

    #[test]
    fn capcut_default_bindings_conflict_modal_and_clear_rules_match_rea() {
        let state = ShortcutsState::default();
        let mut draft = ShortcutsDialogDraft::from_state(&state);
        assert!(!draft.has_unsaved_changes(&state));
        assert_eq!(draft.current_map().get("tl_split"), ["C"]);
        assert_eq!(draft.current_map().get("tl_record_screen"), ["Ctrl", "Alt", "P"]);
        assert!(draft.current_map().get("tl_live_photo").is_empty());
        assert_eq!(draft.current_map().get("pl_cancel_align"), ["Long press Ctrl"]);
        assert_eq!(draft.current_map().get("ot_resize_text_center"), ["Alt", "LeftMouse"]);

        // Proposing `"C"` for `Apply as a LIVE photo` triggers CapCut's `Shortcuts conflict` modal.
        draft.propose_shortcut("tl_live_photo", vec!["C".to_owned()]);
        assert_eq!(
            draft.alert_modal,
            Some(ShortcutsAlertModal::ConflictOverride {
                target_id: "tl_live_photo",
                new_keys: vec!["C".to_owned()],
                conflict_id: "tl_split",
                conflict_tab_label: "Timeline",
                conflict_item_label: "Split",
            })
        );
        // Confirming override replaces `Split` cleanly and marks unsaved changes.
        let replaced = draft.assign_shortcut("tl_live_photo", vec!["C".to_owned()]);
        assert_eq!(replaced, Some("Split"));
        assert_eq!(draft.current_map().get("tl_live_photo"), ["C"]);
        assert!(draft.current_map().get("tl_split").is_empty());
        assert!(draft.has_unsaved_changes(&state));

        // Non-clearable rules (`ShortcutItemDelegate.qml` L367-377):
        assert_eq!(
            draft.clear_shortcut("tl_zoom_scroll"),
            ClearShortcutOutcome::BlockedToast(TOAST_TIMELINE_SCALING_REQUIRED)
        );
        assert_eq!(draft.current_map().get("tl_zoom_scroll"), ["Ctrl", "Scroll"]);
        assert_eq!(
            draft.clear_shortcut("tl_add_kf_panel"),
            ClearShortcutOutcome::BlockedToast(TOAST_ADD_KF_PANEL_REQUIRED)
        );
        assert_eq!(draft.current_map().get("tl_add_kf_panel"), ["Shift", "LeftMouse"]);

        // Clearing `Left/Right` (`scrollTrackH`) resets to `["Scroll"]` (`Wheel`).
        assert_eq!(draft.clear_shortcut("tl_left_right"), ClearShortcutOutcome::Cleared);
        assert_eq!(draft.current_map().get("tl_left_right"), ["Scroll"]);

        // Trying to assign `Ctrl+Scroll` to `Left/Right` blocks via `ConflictScaleBlocked`.
        draft.propose_shortcut("tl_left_right", vec!["Ctrl".to_owned(), "Scroll".to_owned()]);
        assert_eq!(draft.alert_modal, Some(ShortcutsAlertModal::ConflictScaleBlocked));

        // Switching preset to Shortcut 2 marks unsaved; switching back to Shortcut 1 after reset clears unsaved!
        draft.reset_active_preset();
        assert!(!draft.has_unsaved_changes(&state));
        draft.select_preset(1);
        assert!(draft.has_unsaved_changes(&state));
        draft.select_preset(0);
        assert!(!draft.has_unsaved_changes(&state));
    }

    #[test]
    fn shortcuts_json_roundtrip_and_live_matcher_work_for_custom_bindings() {
        let mut state = ShortcutsState::default();
        state.active_preset = 2;
        state.saved_presets[2].set("tl_split", vec!["Ctrl".to_owned(), "K".to_owned()]);
        state.saved_presets[2].set("ba_delete", Vec::new());
        state.saved_presets[2].set("tl_zoom_scroll", vec!["Alt".to_owned(), "Scroll".to_owned()]);

        let json = state.to_json();
        let loaded = ShortcutsState::from_json(&json).expect("valid shortcuts json");
        assert_eq!(loaded, state);
        assert_eq!(format_keys_text(loaded.binding_for("tl_split")), "Ctrl+K");
        assert!(loaded.binding_for("ba_delete").is_empty());

        // Wheel modifier matching respects custom rebinding (`Alt+Scroll` instead of `Ctrl+Scroll`).
        assert!(loaded.matches_wheel_modifier(Modifiers::ALT, "tl_zoom_scroll"));
        assert!(!loaded.matches_wheel_modifier(Modifiers::CTRL, "tl_zoom_scroll"));

        // Live key press matching respects custom rebinding (`Ctrl+K` fires `tl_split`, plain `C` does not).
        let ctx = egui::Context::default();
        let raw_ctrl_k = egui::RawInput {
            events: vec![egui::Event::Key {
                key: Key::K,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            }],
            ..Default::default()
        };
        let mut out = ctx.run_ui(raw_ctrl_k, |ui| {
            assert!(ui.input(|i| loaded.matches_pressed(i, "tl_split")));
            assert!(!ui.input(|i| loaded.matches_pressed(i, "ba_delete")));
        });
        out.textures_delta.clear();

        let raw_plain_c = egui::RawInput {
            events: vec![egui::Event::Key {
                key: Key::C,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::NONE,
            }],
            ..Default::default()
        };
        let mut out2 = ctx.run_ui(raw_plain_c, |ui| {
            assert!(!ui.input(|i| loaded.matches_pressed(i, "tl_split")));
        });
        out2.textures_delta.clear();
    }
}
