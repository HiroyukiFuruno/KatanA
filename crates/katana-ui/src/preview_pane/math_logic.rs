/* WHY: Isolated math rendering core and MathJax conversion pipeline into a dedicated logic module. */

use super::super::types::{MathJaxCache, MathLogicOps};
use eframe::egui;

const MATH_BLOCK_H_MARGIN: i8 = 8;
const MATH_BLOCK_V_MARGIN: i8 = 4;
const MATH_BLOCK_CORNER_RADIUS: u8 = 4;
const EX_TO_PX: f32 = 8.5;
const INLINE_MATH_MARGIN_TOP: i8 = -8;
const BLOCK_MATH_MARGIN_VERTICAL: i8 = -10;
impl MathLogicOps {
    pub(crate) fn render_math(ui: &mut egui::Ui, tex: &str, is_inline: bool) {
        let tex = tex.trim();
        if tex.is_empty() {
            return;
        }

        let text_color = ui.visuals().text_color();
        let hex_color = format!(
            "#{:02x}{:02x}{:02x}",
            text_color.r(),
            text_color.g(),
            text_color.b()
        );

        let is_dark = ui.visuals().dark_mode;
        let cache_key = format!(
            "{}:{}:{}:{}",
            if is_dark { "dark" } else { "light" },
            hex_color,
            if is_inline { "inline" } else { "block" },
            tex
        );

        let uri = Self::cached_math(ui, tex, is_inline, cache_key, &hex_color);
        if uri.is_empty() {
            Self::render_math_error(ui, tex, is_inline);
            return;
        }
        Self::show_formula(ui, tex, is_inline, &uri);
    }
    fn cached_math(
        ui: &egui::Ui,
        tex: &str,
        is_inline: bool,
        cache_key: String,
        hex_color: &str,
    ) -> String {
        let cache = ui.ctx().memory_mut(|mem| {
            mem.data
                .get_temp_mut_or_default::<MathJaxCache>(egui::Id::new("katana_mathjax_cache"))
                .clone()
        });

        let mut map = cache.0.lock();
        if let Some(cached_uri) = map.get(&cache_key) {
            cached_uri.clone()
        } else {
            let data_uri = Self::convert_formula(tex, is_inline, hex_color);
            map.insert(cache_key, data_uri.clone());
            data_uri
        }
    }
    fn convert_formula(tex: &str, is_inline: bool, hex_color: &str) -> String {
        static MATHJAX_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());

        let svg_result = {
            let _lock = MATHJAX_LOCK.lock().unwrap();
            Self::render_math_svg(tex, is_inline)
        };

        match svg_result {
            Ok(svg) => Self::svg_uri(svg, hex_color),
            Err(e) => {
                tracing::debug!(
                    "MathJax rendering failed for {:?}: {} (falling back to plain text)",
                    tex,
                    e
                );
                String::new()
            }
        }
    }
    fn svg_uri(mut processed_svg: String, hex_color: &str) -> String {
        let width_re = regex::Regex::new(r#"width="([\d\.]+)ex""#).unwrap();
        let height_re = regex::Regex::new(r#"height="([\d\.]+)ex""#).unwrap();

        if let Some(caps) = width_re.captures(&processed_svg)
            && let Ok(w_ex) = caps.get(1).unwrap().as_str().parse::<f32>()
        {
            let w_px = w_ex * EX_TO_PX;
            processed_svg = width_re
                .replace(&processed_svg, format!("width=\"{w_px}px\""))
                .into_owned();
        }
        if let Some(caps) = height_re.captures(&processed_svg)
            && let Ok(h_ex) = caps.get(1).unwrap().as_str().parse::<f32>()
        {
            let h_px = h_ex * EX_TO_PX;
            processed_svg = height_re
                .replace(&processed_svg, format!("height=\"{h_px}px\""))
                .into_owned();
        }

        processed_svg = processed_svg.replace("currentColor", hex_color);

        use base64::{Engine as _, engine::general_purpose};
        let b64 = general_purpose::STANDARD.encode(processed_svg.as_bytes());
        format!("data:image/svg+xml;base64,{}", b64)
    }
    fn render_math_error(ui: &mut egui::Ui, tex: &str, is_inline: bool) {
        if is_inline {
            ui.label(
                egui::RichText::new(tex)
                    .monospace()
                    .color(ui.visuals().error_fg_color),
            );
        } else {
            egui::Frame::new()
                .fill(ui.visuals().extreme_bg_color)
                .inner_margin(egui::Margin::symmetric(
                    MATH_BLOCK_H_MARGIN,
                    MATH_BLOCK_V_MARGIN,
                ))
                .corner_radius(egui::CornerRadius::same(MATH_BLOCK_CORNER_RADIUS))
                .show(ui, |ui| {
                    ui.label(
                        egui::RichText::new(tex)
                            .monospace()
                            .color(ui.visuals().error_fg_color),
                    );
                });
        }
    }
    fn show_formula(ui: &mut egui::Ui, tex: &str, is_inline: bool, uri: &str) {
        let margin = if is_inline {
            egui::Margin {
                top: INLINE_MATH_MARGIN_TOP,
                ..Default::default()
            }
        } else {
            egui::Margin::symmetric(0, BLOCK_MATH_MARGIN_VERTICAL)
        };
        let response = egui::Frame::new()
            .inner_margin(margin)
            .show(ui, |ui| {
                ui.add(egui::Image::new(uri).fit_to_original_size(1.0))
            })
            .inner;
        response.on_hover_text(tex);

        let mut rect = ui.cursor();
        rect.max = rect.min;
        ui.put(
            rect,
            egui::Label::new(
                egui::RichText::new(tex)
                    .size(1.0)
                    .color(crate::theme_bridge::TRANSPARENT),
            ),
        );
    }

    pub(crate) fn render_math_svg(tex: &str, is_inline: bool) -> Result<String, String> {
        let result = if is_inline {
            mathjax_svg::convert_to_svg_inline(tex)
        } else {
            mathjax_svg::convert_to_svg(tex)
        };
        result.map_err(|error| error.to_string())
    }
}
