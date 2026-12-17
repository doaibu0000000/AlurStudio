//! CapCut 10.0 Font Catalog & Windows DirectWrite System Font Discovery (`font_catalog.rs`).
//!
//! Provides the full `Presets` + Windows system font catalog (`System`, CapCut cloud presets with
//! Pro / Commercial metadata, and live installed Windows DirectWrite families such as `Arial`,
//! `Georgia`, `Impact`, `Segoe UI`, `Times New Roman`, `Verdana`, `Yu Gothic`, etc.) along with
//! search, `All`/`Commercial` filtering, `Recently used` history, favorites (`☆`), and download
//! tracking (`↓`).

use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, OnceLock};

use eframe::egui;

/// Visual preview family fallback for CapCut preset fonts before local TTF download.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(super) enum FontPreviewStyle {
    Sans,
    BoldSans,
    Serif,
    ItalicSerif,
    Mono,
    DisplayHeavy,
}

/// A single entry in the `Text > Basic > Font` picker catalog.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct FontCatalogEntry {
    pub(super) name: String,
    /// True for CapCut cloud presets (showing download icon until selected/downloaded).
    pub(super) is_preset: bool,
    /// True for Pro-gated presets (displaying the purple Pro diamond badge).
    pub(super) is_pro: bool,
    /// True when cleared for commercial usage (`Commercial` filter pill).
    pub(super) commercial_free: bool,
    pub(super) preview_style: FontPreviewStyle,
}

/// Persistent UI state for the CapCut 10.0 `Font` picker popup (`All | Commercial`,
/// `Search for text`, `Recently used`, `Presets`, favorites, and downloaded presets).
pub(super) struct FontPickerState {
    pub(super) open: bool,
    pub(super) search_query: String,
    pub(super) commercial_only: bool,
    pub(super) recently_used_expanded: bool,
    pub(super) presets_expanded: bool,
    pub(super) recently_used: Vec<String>,
    pub(super) favorites: HashSet<String>,
    pub(super) downloaded_presets: HashSet<String>,
    pub(super) catalog: Vec<FontCatalogEntry>,
    pub(super) scroll_y: f32,
}

impl Default for FontPickerState {
    fn default() -> Self {
        Self {
            open: false,
            search_query: String::new(),
            commercial_only: false,
            recently_used_expanded: true,
            presets_expanded: true,
            recently_used: Vec::new(),
            favorites: HashSet::new(),
            downloaded_presets: HashSet::new(),
            catalog: Vec::new(),
            scroll_y: 0.0,
        }
    }
}

impl FontPickerState {
    /// Lazily populates `catalog` with `"System"`, CapCut preset fonts, and all installed
    /// Windows DirectWrite system font families.
    pub(super) fn ensure_loaded(&mut self) {
        if !self.catalog.is_empty() {
            return;
        }
        self.catalog = build_default_font_catalog();
    }

    #[must_use]
    pub(super) fn is_downloaded(&self, entry: &FontCatalogEntry) -> bool {
        !entry.is_preset || self.downloaded_presets.contains(&entry.name)
    }

    #[must_use]
    pub(super) fn is_favorite(&self, name: &str) -> bool {
        self.favorites.contains(name)
    }

    pub(super) fn toggle_favorite(&mut self, name: &str) {
        if !self.favorites.remove(name) {
            self.favorites.insert(name.to_owned());
        }
    }

    /// Records `name` as downloaded (if a preset) and promotes it to `Recently used`.
    pub(super) fn select_font(&mut self, name: &str) {
        self.ensure_loaded();
        if self
            .catalog
            .iter()
            .any(|e| e.name == name && e.is_preset)
        {
            self.downloaded_presets.insert(name.to_owned());
        }
        if name != "System" {
            self.recently_used.retain(|n| n != name);
            self.recently_used.insert(0, name.to_owned());
            self.recently_used.truncate(8);
        }
    }

    #[must_use]
    pub(super) fn entry_by_name(&self, name: &str) -> Option<&FontCatalogEntry> {
        self.catalog.iter().find(|e| e.name == name)
    }

    #[must_use]
    fn matches_filters(&self, entry: &FontCatalogEntry, q_lower: &str) -> bool {
        if self.commercial_only && !entry.commercial_free {
            return false;
        }
        if q_lower.is_empty() {
            return true;
        }
        entry.name.to_ascii_lowercase().contains(q_lower)
    }

    /// Returns filtered `Recently used` entries matching the active search & `Commercial` filter.
    #[must_use]
    pub(super) fn filtered_recent(&self) -> Vec<&FontCatalogEntry> {
        let q = self.search_query.trim().to_ascii_lowercase();
        self.recently_used
            .iter()
            .filter_map(|name| self.entry_by_name(name))
            .filter(|e| self.matches_filters(e, &q))
            .collect()
    }

    /// Returns filtered `Presets` entries (`System` + cloud presets + Windows system fonts).
    #[must_use]
    pub(super) fn filtered_presets(&self) -> Vec<&FontCatalogEntry> {
        let q = self.search_query.trim().to_ascii_lowercase();
        self.catalog
            .iter()
            .filter(|e| self.matches_filters(e, &q))
            .collect()
    }

    /// Steps through available installed / downloaded fonts when clicking the `▲`/`▼` stepper.
    pub(super) fn step_font(&mut self, current: &str, dir: i32) -> String {
        self.ensure_loaded();
        let cycle: Vec<&str> = self
            .catalog
            .iter()
            .filter(|e| !e.is_preset || self.downloaded_presets.contains(&e.name))
            .map(|e| e.name.as_str())
            .collect();
        if cycle.is_empty() {
            return "System".to_owned();
        }
        let cur_idx = cycle.iter().position(|&n| n == current).unwrap_or(0);
        let next_idx = if dir > 0 {
            (cur_idx + cycle.len() - 1) % cycle.len()
        } else {
            (cur_idx + 1) % cycle.len()
        };
        cycle[next_idx].to_owned()
    }
}

const CAPCUT_PRESET_SPECS: &[(&str, bool, bool, FontPreviewStyle)] = &[
    // (name, is_pro, commercial_free, preview_style)
    ("Poppins-Bd", false, true, FontPreviewStyle::BoldSans),
    ("GRAINSTORM", true, true, FontPreviewStyle::ItalicSerif),
    ("TRAPEZE", true, false, FontPreviewStyle::DisplayHeavy),
    ("WINTER NIGHT", true, false, FontPreviewStyle::DisplayHeavy),
    ("Letter", false, true, FontPreviewStyle::ItalicSerif),
    ("SNOW ELVE", false, true, FontPreviewStyle::BoldSans),
    ("Rimelet", true, false, FontPreviewStyle::ItalicSerif),
    ("SCOREBOARD", true, true, FontPreviewStyle::Mono),
    ("Snowy Night", true, false, FontPreviewStyle::Sans),
    ("CC-SnowCandles", false, true, FontPreviewStyle::DisplayHeavy),
    ("Italianno", false, true, FontPreviewStyle::ItalicSerif),
    ("Colorful Dust", true, false, FontPreviewStyle::ItalicSerif),
    ("UGLY SWEATER", true, false, FontPreviewStyle::DisplayHeavy),
    ("CC-Jolly", true, true, FontPreviewStyle::Sans),
    ("WONDER", false, true, FontPreviewStyle::Serif),
    ("BLACKMAZEEN", true, false, FontPreviewStyle::Mono),
    ("CC-Telegram", true, true, FontPreviewStyle::Sans),
    ("Flourishing", true, false, FontPreviewStyle::ItalicSerif),
    ("CC-Contrast", true, true, FontPreviewStyle::Serif),
    ("Lucette", false, true, FontPreviewStyle::Serif),
    ("Noto Serif", false, true, FontPreviewStyle::Serif),
    ("Montserrat", false, true, FontPreviewStyle::Sans),
    ("Halfman", false, true, FontPreviewStyle::Serif),
    ("Roster", true, false, FontPreviewStyle::DisplayHeavy),
    ("Chunky Block", true, false, FontPreviewStyle::BoldSans),
    ("Capsule", true, true, FontPreviewStyle::BoldSans),
    ("Gummy", true, false, FontPreviewStyle::DisplayHeavy),
    ("Waves", true, false, FontPreviewStyle::ItalicSerif),
    ("GEOMETRY", true, true, FontPreviewStyle::Sans),
    ("UFO", true, false, FontPreviewStyle::DisplayHeavy),
    ("Solitreo", false, true, FontPreviewStyle::ItalicSerif),
    ("Fillet", true, false, FontPreviewStyle::BoldSans),
    ("Toy", true, true, FontPreviewStyle::BoldSans),
    ("Keraian", true, false, FontPreviewStyle::BoldSans),
    ("Bioserif", false, true, FontPreviewStyle::Serif),
    ("KARN", true, false, FontPreviewStyle::Serif),
    ("Mungil", true, true, FontPreviewStyle::BoldSans),
    ("ANVILION", true, true, FontPreviewStyle::Serif),
    ("Circuito", false, true, FontPreviewStyle::DisplayHeavy),
    ("BANGERS", true, false, FontPreviewStyle::DisplayHeavy),
    ("Callum", true, true, FontPreviewStyle::BoldSans),
    ("Montra", true, true, FontPreviewStyle::BoldSans),
    ("Parterre", false, true, FontPreviewStyle::BoldSans),
    ("Biotech", true, true, FontPreviewStyle::BoldSans),
    ("CC-Defender", true, true, FontPreviewStyle::BoldSans),
];

/// Builds the full ordered font catalog: `"System"`, CapCut preset fonts, and installed
/// Windows DirectWrite system font families.
#[must_use]
pub(super) fn build_default_font_catalog() -> Vec<FontCatalogEntry> {
    let mut entries = Vec::with_capacity(CAPCUT_PRESET_SPECS.len() + 64);
    let mut seen: HashSet<String> = HashSet::new();

    entries.push(FontCatalogEntry {
        name: "System".to_owned(),
        is_preset: false,
        is_pro: false,
        commercial_free: true,
        preview_style: FontPreviewStyle::Sans,
    });
    seen.insert("system".to_owned());

    for &(name, is_pro, commercial_free, preview_style) in CAPCUT_PRESET_SPECS {
        if seen.insert(name.to_ascii_lowercase()) {
            entries.push(FontCatalogEntry {
                name: name.to_owned(),
                is_preset: true,
                is_pro,
                commercial_free,
                preview_style,
            });
        }
    }

    for sys_name in enumerate_windows_system_fonts() {
        if seen.insert(sys_name.to_ascii_lowercase()) {
            let style = classify_system_font_preview_style(&sys_name);
            entries.push(FontCatalogEntry {
                name: sys_name,
                is_preset: false,
                is_pro: false,
                commercial_free: true,
                preview_style: style,
            });
        }
    }

    entries
}

#[must_use]
fn classify_system_font_preview_style(name: &str) -> FontPreviewStyle {
    let lower = name.to_ascii_lowercase();
    if lower.contains("consolas") || lower.contains("courier") || lower.contains("mono") {
        FontPreviewStyle::Mono
    } else if lower.contains("impact") || lower.contains("black") {
        FontPreviewStyle::DisplayHeavy
    } else if lower.contains("italic") || lower.contains("script") || lower.contains("gabriola") {
        FontPreviewStyle::ItalicSerif
    } else if lower.contains("georgia")
        || lower.contains("times")
        || lower.contains("cambria")
        || lower.contains("constantia")
        || lower.contains("palatino")
        || lower.contains("serif")
    {
        FontPreviewStyle::Serif
    } else if lower.contains("bold") {
        FontPreviewStyle::BoldSans
    } else {
        FontPreviewStyle::Sans
    }
}

/// Enumerates installed system font families via Windows DirectWrite (`IDWriteFactory::GetSystemFontCollection`),
/// sorted alphabetically and excluding vertical `@`-prefixed faces.
#[must_use]
pub(super) fn enumerate_windows_system_fonts() -> Vec<String> {
    #[cfg(target_os = "windows")]
    {
        let mut names = unsafe { dwrite_enum::collect_system_font_families() };
        if !names.is_empty() {
            names.sort_by_key(|a| a.to_ascii_lowercase());
            names.dedup_by(|a, b| a.eq_ignore_ascii_case(b));
            return names;
        }
    }
    vec![
        "Arial".to_owned(),
        "Calibri".to_owned(),
        "Cambria".to_owned(),
        "Comic Sans MS".to_owned(),
        "Consolas".to_owned(),
        "Courier New".to_owned(),
        "Georgia".to_owned(),
        "Impact".to_owned(),
        "Segoe UI".to_owned(),
        "Tahoma".to_owned(),
        "Times New Roman".to_owned(),
        "Trebuchet MS".to_owned(),
        "Verdana".to_owned(),
    ]
}

#[cfg(target_os = "windows")]
mod dwrite_enum {
    use std::ffi::c_void;

    #[repr(C)]
    struct Guid {
        data1: u32,
        data2: u16,
        data3: u16,
        data4: [u8; 8],
    }

    const IID_IDWRITE_FACTORY: Guid = Guid {
        data1: 0xb859_ee5a,
        data2: 0xd838,
        data3: 0x4b5b,
        data4: [0xa2, 0xe8, 0x1a, 0xdc, 0x7d, 0x93, 0xdb, 0x48],
    };

    #[link(name = "dwrite")]
    unsafe extern "system" {
        fn DWriteCreateFactory(
            factory_type: u32,
            iid: *const Guid,
            factory: *mut *mut c_void,
        ) -> i32;
    }

    #[inline]
    unsafe fn vtable_fn(obj: *mut c_void, slot: usize) -> *const c_void {
        let vt = unsafe { *(obj as *const *const *const c_void) };
        unsafe { *vt.add(slot) }
    }

    #[inline]
    unsafe fn release(obj: *mut c_void) {
        if !obj.is_null() {
            let f: extern "system" fn(*mut c_void) -> u32 =
                unsafe { std::mem::transmute(vtable_fn(obj, 2)) };
            f(obj);
        }
    }

    pub(super) unsafe fn collect_system_font_families() -> Vec<String> {
        let mut factory: *mut c_void = std::ptr::null_mut();
        if unsafe { DWriteCreateFactory(0, &IID_IDWRITE_FACTORY, &mut factory) } < 0
            || factory.is_null()
        {
            return Vec::new();
        }

        // IDWriteFactory::GetSystemFontCollection (slot 3)
        let get_collection: extern "system" fn(*mut c_void, *mut *mut c_void, i32) -> i32 =
            unsafe { std::mem::transmute(vtable_fn(factory, 3)) };
        let mut collection: *mut c_void = std::ptr::null_mut();
        if get_collection(factory, &mut collection, 0) < 0 || collection.is_null() {
            unsafe { release(factory) };
            return Vec::new();
        }

        // IDWriteFontCollection::GetFontFamilyCount (slot 3) & GetFontFamily (slot 4)
        let get_count: extern "system" fn(*mut c_void) -> u32 =
            unsafe { std::mem::transmute(vtable_fn(collection, 3)) };
        let get_family: extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
            unsafe { std::mem::transmute(vtable_fn(collection, 4)) };

        let count = get_count(collection);
        let en_us: Vec<u16> = "en-us\0".encode_utf16().collect();
        let mut out = Vec::with_capacity(count as usize);

        for i in 0..count {
            let mut family: *mut c_void = std::ptr::null_mut();
            if get_family(collection, i, &mut family) < 0 || family.is_null() {
                continue;
            }
            // IDWriteFontFamily::GetFamilyNames (slot 6)
            let get_names: extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                unsafe { std::mem::transmute(vtable_fn(family, 6)) };
            let mut names: *mut c_void = std::ptr::null_mut();
            if get_names(family, &mut names) >= 0 && !names.is_null() {
                // IDWriteLocalizedStrings: GetCount(3), FindLocaleName(4), GetStringLength(7), GetString(8)
                let str_count_fn: extern "system" fn(*mut c_void) -> u32 =
                    unsafe { std::mem::transmute(vtable_fn(names, 3)) };
                let find_locale: extern "system" fn(*mut c_void, *const u16, *mut u32, *mut i32) -> i32 =
                    unsafe { std::mem::transmute(vtable_fn(names, 4)) };
                let str_len_fn: extern "system" fn(*mut c_void, u32, *mut u32) -> i32 =
                    unsafe { std::mem::transmute(vtable_fn(names, 7)) };
                let get_str_fn: extern "system" fn(*mut c_void, u32, *mut u16, u32) -> i32 =
                    unsafe { std::mem::transmute(vtable_fn(names, 8)) };

                if str_count_fn(names) > 0 {
                    let mut loc_idx = 0u32;
                    let mut exists = 0i32;
                    if find_locale(names, en_us.as_ptr(), &mut loc_idx, &mut exists) < 0
                        || exists == 0
                    {
                        loc_idx = 0;
                    }
                    let mut len = 0u32;
                    if str_len_fn(names, loc_idx, &mut len) >= 0 && len > 0 && len < 256 {
                        let mut buf = vec![0u16; (len + 1) as usize];
                        if get_str_fn(names, loc_idx, buf.as_mut_ptr(), len + 1) >= 0 {
                            let s = String::from_utf16_lossy(&buf[..len as usize]);
                            let trimmed = s.trim();
                            if !trimmed.is_empty() && !trimmed.starts_with('@') {
                                out.push(trimmed.to_owned());
                            }
                        }
                    }
                }
                unsafe { release(names) };
            }
            unsafe { release(family) };
        }

        unsafe {
            release(collection);
            release(factory);
        }
        out
    }

    const IID_IDWRITE_LOCAL_FONT_FILE_LOADER: Guid = Guid {
        data1: 0xb2d9_f3ec,
        data2: 0xc9fe,
        data3: 0x4a11,
        data4: [0xa2, 0xec, 0xd8, 0x62, 0x08, 0xf7, 0xc0, 0xa2],
    };

    /// Resolves a Windows system font family via DirectWrite (`IDWriteFontCollection::FindFamilyName` ->
    /// `CreateFontFace` -> `GetFiles` -> `IDWriteLocalFontFileLoader::GetFilePathFromKey`) and reads its
    /// raw SFNT/TTC bytes plus `IDWriteFontFace::GetIndex` collection face index.
    pub(super) unsafe fn load_system_font_file_and_index(
        family_name: &str,
        bold: bool,
    ) -> Option<(Vec<u8>, u32)> {
        use std::ffi::OsString;
        use std::os::windows::ffi::OsStringExt;
        use std::path::PathBuf;

        let mut factory: *mut c_void = std::ptr::null_mut();
        if unsafe { DWriteCreateFactory(0, &IID_IDWRITE_FACTORY, &mut factory) } < 0
            || factory.is_null()
        {
            return None;
        }

        let get_collection: extern "system" fn(*mut c_void, *mut *mut c_void, i32) -> i32 =
            unsafe { std::mem::transmute(vtable_fn(factory, 3)) };
        let mut collection: *mut c_void = std::ptr::null_mut();
        if get_collection(factory, &mut collection, 0) < 0 || collection.is_null() {
            unsafe { release(factory) };
            return None;
        }

        // IDWriteFontCollection::FindFamilyName (slot 5) & GetFontFamily (slot 4)
        let find_family: extern "system" fn(*mut c_void, *const u16, *mut u32, *mut i32) -> i32 =
            unsafe { std::mem::transmute(vtable_fn(collection, 5)) };
        let get_family: extern "system" fn(*mut c_void, u32, *mut *mut c_void) -> i32 =
            unsafe { std::mem::transmute(vtable_fn(collection, 4)) };

        let fam_utf16: Vec<u16> = family_name.encode_utf16().chain(std::iter::once(0)).collect();
        let mut fam_idx = 0u32;
        let mut exists = 0i32;
        let mut family: *mut c_void = std::ptr::null_mut();
        let mut font: *mut c_void = std::ptr::null_mut();
        let mut face: *mut c_void = std::ptr::null_mut();
        let mut font_file: *mut c_void = std::ptr::null_mut();
        let mut loader: *mut c_void = std::ptr::null_mut();
        let mut local_loader: *mut c_void = std::ptr::null_mut();
        let mut result: Option<(Vec<u8>, u32)> = None;

        if find_family(collection, fam_utf16.as_ptr(), &mut fam_idx, &mut exists) >= 0
            && exists != 0
            && get_family(collection, fam_idx, &mut family) >= 0
            && !family.is_null()
        {
            // IDWriteFontFamily::GetFirstMatchingFont (slot 7): weight 700/400, stretch=5 NORMAL, style=0 NORMAL.
            let first_match: extern "system" fn(*mut c_void, u32, u32, u32, *mut *mut c_void) -> i32 =
                unsafe { std::mem::transmute(vtable_fn(family, 7)) };
            let weight = if bold { 700 } else { 400 };
            if first_match(family, weight, 5, 0, &mut font) >= 0 && !font.is_null() {
                // IDWriteFont::CreateFontFace (slot 13)
                let create_face: extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                    unsafe { std::mem::transmute(vtable_fn(font, 13)) };
                if create_face(font, &mut face) >= 0 && !face.is_null() {
                    // IDWriteFontFace::GetFiles (slot 4) & GetIndex (slot 5)
                    let get_files: extern "system" fn(*mut c_void, *mut u32, *mut *mut c_void) -> i32 =
                        unsafe { std::mem::transmute(vtable_fn(face, 4)) };
                    let get_index: extern "system" fn(*mut c_void) -> u32 =
                        unsafe { std::mem::transmute(vtable_fn(face, 5)) };
                    let face_index = get_index(face);
                    let mut num_files = 0u32;
                    if get_files(face, &mut num_files, std::ptr::null_mut()) >= 0
                        && num_files == 1
                        && get_files(face, &mut num_files, &mut font_file) >= 0
                        && !font_file.is_null()
                    {
                        // IDWriteFontFile::GetReferenceKey (slot 3) & GetLoader (slot 4)
                        let get_ref_key: extern "system" fn(
                            *mut c_void,
                            *mut *const c_void,
                            *mut u32,
                        ) -> i32 = unsafe { std::mem::transmute(vtable_fn(font_file, 3)) };
                        let get_loader: extern "system" fn(*mut c_void, *mut *mut c_void) -> i32 =
                            unsafe { std::mem::transmute(vtable_fn(font_file, 4)) };
                        let mut key_ptr: *const c_void = std::ptr::null();
                        let mut key_size = 0u32;
                        if get_ref_key(font_file, &mut key_ptr, &mut key_size) >= 0
                            && !key_ptr.is_null()
                            && get_loader(font_file, &mut loader) >= 0
                            && !loader.is_null()
                        {
                            // IUnknown::QueryInterface (slot 0) -> IDWriteLocalFontFileLoader
                            let qi: extern "system" fn(
                                *mut c_void,
                                *const Guid,
                                *mut *mut c_void,
                            ) -> i32 = unsafe { std::mem::transmute(vtable_fn(loader, 0)) };
                            if qi(loader, &IID_IDWRITE_LOCAL_FONT_FILE_LOADER, &mut local_loader) >= 0
                                && !local_loader.is_null()
                            {
                                // IDWriteLocalFontFileLoader: GetFilePathLengthFromKey (slot 4), GetFilePathFromKey (slot 5)
                                let get_path_len: extern "system" fn(
                                    *mut c_void,
                                    *const c_void,
                                    u32,
                                    *mut u32,
                                ) -> i32 = unsafe { std::mem::transmute(vtable_fn(local_loader, 4)) };
                                let get_path: extern "system" fn(
                                    *mut c_void,
                                    *const c_void,
                                    u32,
                                    *mut u16,
                                    u32,
                                ) -> i32 = unsafe { std::mem::transmute(vtable_fn(local_loader, 5)) };
                                let mut path_len = 0u32;
                                if get_path_len(local_loader, key_ptr, key_size, &mut path_len) >= 0
                                    && path_len > 0
                                    && path_len < 4096
                                {
                                    let mut path_buf = vec![0u16; (path_len + 1) as usize];
                                    if get_path(
                                        local_loader,
                                        key_ptr,
                                        key_size,
                                        path_buf.as_mut_ptr(),
                                        path_len + 1,
                                    ) >= 0
                                    {
                                        let os = OsString::from_wide(&path_buf[..path_len as usize]);
                                        if let Ok(bytes) = std::fs::read(PathBuf::from(os)) {
                                            if is_valid_sfnt_or_ttc(&bytes) {
                                                result = Some((bytes, face_index));
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }

        unsafe {
            release(local_loader);
            release(loader);
            release(font_file);
            release(face);
            release(font);
            release(family);
            release(collection);
            release(factory);
        }
        result
    }

    #[must_use]
    fn is_valid_sfnt_or_ttc(bytes: &[u8]) -> bool {
        if bytes.len() < 12 {
            return false;
        }
        matches!(
            &bytes[..4],
            [0x00, 0x01, 0x00, 0x00] | b"OTTO" | b"ttcf" | b"true"
        )
    }
}

#[derive(Clone)]
struct LoadedDynamicFace {
    data_key: String,
    egui_family_name: String,
    font_data: Arc<egui::FontData>,
}

#[derive(Default)]
struct DynamicFontRegistry {
    attempted: HashSet<(String, bool)>,
    faces: HashMap<(String, bool), LoadedDynamicFace>,
    generation: u64,
}

fn dynamic_font_registry() -> &'static Mutex<DynamicFontRegistry> {
    static REGISTRY: OnceLock<Mutex<DynamicFontRegistry>> = OnceLock::new();
    REGISTRY.get_or_init(|| Mutex::new(DynamicFontRegistry::default()))
}

fn base_font_definitions_cached() -> &'static egui::FontDefinitions {
    static BASE: OnceLock<egui::FontDefinitions> = OnceLock::new();
    BASE.get_or_init(crate::app::base_font_definitions)
}

#[must_use]
fn dynamic_egui_family_name(lower_name: &str, bold: bool) -> String {
    format!("WinFont::{lower_name}::{}", if bold { "b" } else { "r" })
}

#[must_use]
fn preset_preview_spec_by_name(name: &str) -> Option<FontPreviewStyle> {
    CAPCUT_PRESET_SPECS
        .iter()
        .find(|&&(preset_name, _, _, _)| preset_name.eq_ignore_ascii_case(name))
        .map(|&(_, _, _, style)| style)
}

#[must_use]
fn representative_windows_font_for_style(style: FontPreviewStyle) -> (&'static str, bool, bool) {
    match style {
        FontPreviewStyle::Sans => ("Arial", false, false),
        FontPreviewStyle::BoldSans => ("Arial", true, false),
        FontPreviewStyle::Serif => ("Georgia", false, false),
        FontPreviewStyle::ItalicSerif => ("Georgia", false, true),
        FontPreviewStyle::Mono => ("Consolas", false, false),
        FontPreviewStyle::DisplayHeavy => ("Impact", true, false),
    }
}

#[must_use]
fn load_system_font_bytes_cross_platform(family_name: &str, bold: bool) -> Option<(Vec<u8>, u32)> {
    #[cfg(target_os = "windows")]
    {
        unsafe { dwrite_enum::load_system_font_file_and_index(family_name, bold) }
    }
    #[cfg(not(target_os = "windows"))]
    {
        let _ = (family_name, bold);
        None
    }
}

fn ensure_single_windows_font_loaded(ctx: &egui::Context, family_name: &str, bold: bool) -> bool {
    let trimmed = family_name.trim();
    if trimmed.is_empty() || matches!(trimmed, "System" | "Segoe UI" | "Consolas") {
        return false;
    }
    let key = (trimmed.to_ascii_lowercase(), bold);
    let already_attempted = {
        let mut reg = dynamic_font_registry().lock().unwrap_or_else(|e| e.into_inner());
        if reg.attempted.contains(&key) {
            true
        } else {
            reg.attempted.insert(key.clone());
            false
        }
    };

    if !already_attempted {
        if let Some((bytes, face_index)) = load_system_font_bytes_cross_platform(trimmed, bold) {
            let mut data = egui::FontData::from_owned(bytes);
            data.index = face_index;
            let data_key = format!("winfont_{}_{}", key.0, if bold { "b" } else { "r" });
            let egui_family_name = dynamic_egui_family_name(&key.0, bold);
            let face = LoadedDynamicFace {
                data_key,
                egui_family_name,
                font_data: Arc::new(data),
            };
            let mut reg = dynamic_font_registry().lock().unwrap_or_else(|e| e.into_inner());
            reg.faces.insert(key.clone(), face);
            reg.generation += 1;
        }
    }

    let gen_id = egui::Id::NULL.with("ed_winfont_ctx_gen");
    let ctx_gen = ctx.data(|d| d.get_temp::<u64>(gen_id)).unwrap_or(0);
    let updated_defs: Option<(u64, egui::FontDefinitions)> = {
        let reg = dynamic_font_registry().lock().unwrap_or_else(|e| e.into_inner());
        if reg.generation > 0 && ctx_gen != reg.generation {
            let mut defs = base_font_definitions_cached().clone();
            let prop_fallback: Vec<String> = defs
                .families
                .get(&egui::FontFamily::Proportional)
                .cloned()
                .unwrap_or_default();
            for face in reg.faces.values() {
                defs.font_data
                    .insert(face.data_key.clone(), Arc::clone(&face.font_data));
                let mut chain = vec![face.data_key.clone()];
                chain.extend(prop_fallback.iter().cloned());
                defs.families.insert(
                    egui::FontFamily::Name(face.egui_family_name.clone().into()),
                    chain,
                );
            }
            Some((reg.generation, defs))
        } else {
            None
        }
    };

    if let Some((new_gen, defs)) = updated_defs {
        ctx.set_fonts(defs);
        ctx.data_mut(|d| d.insert_temp(gen_id, new_gen));
    }

    let reg = dynamic_font_registry().lock().unwrap_or_else(|e| e.into_inner());
    reg.faces.contains_key(&key)
}

/// Ensures real Windows TrueType/OpenType font bytes for `font_family` (or its preset preview
/// equivalent when rendering a cloud preset) are loaded into `ctx`.
pub(super) fn ensure_caption_font_loaded(ctx: &egui::Context, font_family: &str, bold: bool) {
    if matches!(font_family, "System" | "Segoe UI" | "Consolas") || font_family.trim().is_empty() {
        return;
    }
    if ensure_single_windows_font_loaded(ctx, font_family, bold) {
        return;
    }
    if let Some(style) = preset_preview_spec_by_name(font_family) {
        let (rep_name, rep_bold, _) = representative_windows_font_for_style(style);
        let _ = ensure_single_windows_font_loaded(ctx, rep_name, bold || rep_bold);
    }
}

/// Resolves an already-loaded dynamic `egui::FontFamily` for a system font or CapCut preset, if
/// present (returning `None` for built-ins or unattempted fonts).
#[must_use]
pub(super) fn resolve_loaded_egui_font_family(
    font_family: &str,
    bold: bool,
) -> Option<egui::FontFamily> {
    let lower = font_family.trim().to_ascii_lowercase();
    let reg = dynamic_font_registry().lock().unwrap_or_else(|e| e.into_inner());
    if let Some(face) = reg
        .faces
        .get(&(lower.clone(), bold))
        .or_else(|| reg.faces.get(&(lower, false)))
    {
        return Some(egui::FontFamily::Name(face.egui_family_name.clone().into()));
    }
    if let Some(style) = preset_preview_spec_by_name(font_family) {
        let (rep_name, rep_bold, _) = representative_windows_font_for_style(style);
        if rep_name == "Consolas" {
            return Some(egui::FontFamily::Monospace);
        }
        let rep_lower = rep_name.to_ascii_lowercase();
        let target_bold = bold || rep_bold;
        if let Some(face) = reg
            .faces
            .get(&(rep_lower.clone(), target_bold))
            .or_else(|| reg.faces.get(&(rep_lower, false)))
        {
            return Some(egui::FontFamily::Name(face.egui_family_name.clone().into()));
        }
    }
    None
}

/// Resolves the visual preview font family & italic hint for a row in the CapCut 10.0 Font Picker.
pub(super) fn resolve_picker_preview_font(
    ctx: &egui::Context,
    entry: &FontCatalogEntry,
) -> (egui::FontFamily, bool) {
    if entry.name == "System" {
        return (egui::FontFamily::Name(crate::app::MEDIUM_FONT_FAMILY.into()), false);
    }
    if entry.name == "Consolas" {
        return (egui::FontFamily::Monospace, false);
    }
    if entry.name == "Segoe UI" {
        return (egui::FontFamily::Proportional, false);
    }
    if !entry.is_preset {
        let want_bold = matches!(
            entry.preview_style,
            FontPreviewStyle::BoldSans | FontPreviewStyle::DisplayHeavy
        );
        ensure_caption_font_loaded(ctx, &entry.name, want_bold);
        if let Some(fam) = resolve_loaded_egui_font_family(&entry.name, want_bold) {
            let italic = matches!(entry.preview_style, FontPreviewStyle::ItalicSerif);
            return (fam, italic);
        }
    }
    let (rep_name, rep_bold, rep_italic) = representative_windows_font_for_style(entry.preview_style);
    if rep_name == "Consolas" {
        return (egui::FontFamily::Monospace, false);
    }
    ensure_caption_font_loaded(ctx, rep_name, rep_bold);
    let fam = resolve_loaded_egui_font_family(rep_name, rep_bold).unwrap_or_else(|| {
        if rep_bold {
            egui::FontFamily::Name(crate::app::HERO_FONT_FAMILY.into())
        } else {
            egui::FontFamily::Name(crate::app::MEDIUM_FONT_FAMILY.into())
        }
    });
    (fam, rep_italic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn font_catalog_enumerates_system_fonts_filters_and_tracks_recent_and_favorites() {
        let mut picker = FontPickerState::default();
        picker.ensure_loaded();

        assert_eq!(picker.catalog[0].name, "System");
        assert!(!picker.catalog[0].is_preset);
        assert!(picker.catalog.len() > 50, "expected presets + Windows system fonts");
        assert!(
            picker.catalog.iter().any(|e| e.name == "Arial" && !e.is_preset),
            "expected Arial system font in catalog"
        );
        assert!(
            picker.catalog.iter().any(|e| e.name == "GRAINSTORM" && e.is_pro && e.is_preset),
            "expected GRAINSTORM Pro preset in catalog"
        );

        // `Commercial` filter keeps commercial-free presets + System + Windows system fonts,
        // and hides non-commercial presets such as `TRAPEZE`.
        picker.commercial_only = true;
        let comm = picker.filtered_presets();
        assert!(comm.iter().any(|e| e.name == "Poppins-Bd"));
        assert!(!comm.iter().any(|e| e.name == "TRAPEZE"));

        // Search filters case-insensitively across catalog.
        picker.commercial_only = false;
        picker.search_query = "georgia".to_owned();
        let search_res = picker.filtered_presets();
        assert!(search_res.iter().any(|e| e.name.eq_ignore_ascii_case("Georgia")));

        // Selecting a preset marks it downloaded and promotes it to `Recently used`.
        picker.search_query.clear();
        let poppins_before = picker.entry_by_name("Poppins-Bd").expect("preset exists").clone();
        assert!(!picker.is_downloaded(&poppins_before));
        picker.select_font("Poppins-Bd");
        assert!(picker.is_downloaded(&poppins_before));
        assert_eq!(picker.recently_used.first().map(String::as_str), Some("Poppins-Bd"));
        assert_eq!(
            picker.filtered_recent().iter().map(|e| e.name.as_str()).collect::<Vec<_>>(),
            vec!["Poppins-Bd"]
        );

        // Stepping fonts cycles through available system + downloaded preset fonts cleanly.
        assert_eq!(picker.step_font("System", -1), "Poppins-Bd");
        assert_eq!(picker.step_font("Poppins-Bd", 1), "System");

        // Favorites toggle cleanly.
        assert!(!picker.is_favorite("System"));
        picker.toggle_favorite("System");
        assert!(picker.is_favorite("System"));
        picker.toggle_favorite("System");
        assert!(!picker.is_favorite("System"));
    }
}
