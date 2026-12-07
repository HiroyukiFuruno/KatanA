use std::fs;

use egui::{FontData, FontDefinitions, FontFamily};
use skrifa::{FontRef, MetadataProvider};

use super::types::SystemFontLoader;

impl SystemFontLoader {
    pub(super) fn load_first_valid(
        fonts: &mut FontDefinitions,
        candidates: &[&str],
        tweak: Option<egui::FontTweak>,
        suffix: &str,
    ) -> Option<String> {
        Self::load_first_valid_up_to(fonts, candidates, tweak, suffix, u64::MAX)
    }

    pub(super) fn load_first_valid_up_to(
        fonts: &mut FontDefinitions,
        candidates: &[&str],
        tweak: Option<egui::FontTweak>,
        suffix: &str,
        max_bytes: u64,
    ) -> Option<String> {
        for &path in candidates {
            let Ok(metadata) = fs::metadata(path) else {
                continue;
            };
            if metadata.len() > max_bytes {
                continue;
            }
            let Ok(data) = fs::read(path) else { continue };
            let name = std::path::Path::new(path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("cjk_font")
                .to_string()
                + suffix;
            let mut font_data = FontData::from_owned(data);
            if let Some(t) = tweak {
                font_data.tweak = t;
            }
            fonts
                .font_data
                .insert(name.clone(), std::sync::Arc::new(font_data));
            return Some(name);
        }
        None
    }

    pub(super) fn load_additional_valid(
        fonts: &mut FontDefinitions,
        candidates: &[&str],
        tweak: Option<egui::FontTweak>,
        suffix: &str,
        primary_name: Option<&str>,
    ) -> Vec<String> {
        let mut names = Vec::new();
        const REQUIRED: [char; 5] = ['日', '中', '绪', '준', '한'];
        let required = REQUIRED;
        let mut covered = [false; REQUIRED.len()];
        if let Some(primary) = primary_name.and_then(|name| fonts.font_data.get(name)) {
            for (index, character) in required.iter().enumerate() {
                covered[index] = Self::font_covers(primary.font.as_ref().as_ref(), *character);
            }
        }
        for &path in candidates {
            if covered.iter().all(|is_covered| *is_covered) {
                break;
            }
            let Ok(_) = fs::metadata(path) else {
                continue;
            };
            let name = std::path::Path::new(path)
                .file_stem()
                .and_then(|s| s.to_str())
                .unwrap_or("fallback_font")
                .to_string()
                + suffix;
            if primary_name == Some(name.as_str()) || fonts.font_data.contains_key(&name) {
                continue;
            }
            let Ok(data) = fs::read(path) else { continue };
            let adds_coverage = required
                .iter()
                .enumerate()
                .any(|(index, character)| !covered[index] && Self::font_covers(&data, *character));
            if !adds_coverage {
                continue;
            }
            let mut font_data = FontData::from_owned(data);
            if let Some(t) = tweak.as_ref() {
                font_data.tweak = t.clone();
            }
            fonts
                .font_data
                .insert(name.clone(), std::sync::Arc::new(font_data));
            names.push(name);
            let added = names.last().and_then(|name| fonts.font_data.get(name));
            if let Some(added) = added {
                for (index, character) in required.iter().enumerate() {
                    covered[index] |= Self::font_covers(added.font.as_ref().as_ref(), *character);
                }
            }
        }
        names
    }

    fn font_covers(bytes: &[u8], character: char) -> bool {
        FontRef::from_index(bytes, 0)
            .ok()
            .and_then(|font| font.charmap().map(character))
            .is_some()
    }

    pub(super) fn prepend_primary(fonts: &mut FontDefinitions, family: FontFamily, name: &str) {
        if let Some(list) = fonts.families.get_mut(&family) {
            list.insert(0, name.to_string());
        }
    }

    pub(super) fn append_fallback(fonts: &mut FontDefinitions, family: FontFamily, name: &str) {
        if let Some(list) = fonts.families.get_mut(&family) {
            list.push(name.to_string());
        }
    }

    pub(super) fn insert_after_primary(
        fonts: &mut FontDefinitions,
        family: FontFamily,
        name: &str,
    ) {
        if let Some(list) = fonts.families.get_mut(&family) {
            let pos = 1.min(list.len());
            list.insert(pos, name.to_string());
        }
    }

    pub(super) fn inject_custom_font(fonts: &mut FontDefinitions, path: &str, name: &str) {
        let Ok(data) = fs::read(path) else { return };
        let mut font_data = FontData::from_owned(data);
        font_data.tweak.y_offset = super::normalize::LINUX_Y_OFFSET;
        fonts
            .font_data
            .insert(name.to_string(), std::sync::Arc::new(font_data));
        Self::prepend_primary(fonts, FontFamily::Proportional, name);
        Self::prepend_primary(fonts, FontFamily::Name("MarkdownProportional".into()), name);
    }
}
