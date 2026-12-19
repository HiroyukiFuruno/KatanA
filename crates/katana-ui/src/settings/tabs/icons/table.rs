/* WHY: Operations for rendering the advanced override table. */
pub(crate) struct IconsTableOps;

const COL_ICON_WIDTH: f32 = 180.0;
const COL_VENDOR_WIDTH: f32 = 140.0;
const COL_COLOR_WIDTH: f32 = 120.0;
const COL_BORDER_WIDTH: f32 = 120.0;
const COL_PREVIEW_MIN: f32 = 80.0;
const HEADER_HEIGHT: f32 = 20.0;
const ROW_HEIGHT: f32 = 30.0;
const HEADER_BOTTOM_MARGIN: f32 = 8.0;
const BODY_MAX_HEIGHT: f32 = 400.0;

type IconSettings = katana_platform::settings::types::icon::IconSettings;
type Icon = crate::icon::Icon;
type GroupedIcons = std::collections::BTreeMap<String, Vec<&'static Icon>>;

impl IconsTableOps {
    /* WHY: Renders a sticky header and grouped, scrollable icon override rows. */
    pub(crate) fn render(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        i18n: &crate::i18n::I18nMessages,
        icon_settings: &mut IconSettings,
        settings_changed: &mut bool,
        force_open: Option<bool>,
        search_query: &str,
    ) {
        let grouped_icons = Self::group_icons(search_query);
        Self::render_header(ui, i18n);
        ui.add_space(HEADER_BOTTOM_MARGIN);
        Self::render_groups(
            ui,
            state,
            icon_settings,
            settings_changed,
            force_open,
            grouped_icons,
        );
    }

    fn group_icons(search_query: &str) -> GroupedIcons {
        let query = search_query.to_lowercase();
        let mut grouped = GroupedIcons::new();
        for icon in crate::icon::ALL_ICONS {
            let name = icon.name();
            if name.starts_with("../system/")
                || (!query.is_empty() && !name.to_lowercase().contains(&query))
            {
                continue;
            }
            let vendor = if let Some(slash_idx) = name.find('/') {
                name[..slash_idx].to_string()
            } else {
                "katana".to_string()
            };
            let icons = grouped.entry(vendor).or_default();
            if !icons.iter().any(|item: &&Icon| item.name() == name) {
                icons.push(icon);
            }
        }
        grouped
    }

    fn render_header(ui: &mut egui::Ui, i18n: &crate::i18n::I18nMessages) {
        ui.indent("icons_table_header_indent", |ui| {
            egui_extras::TableBuilder::new(ui)
                .resizable(false)
                .vscroll(false)
                .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
                .column(egui_extras::Column::exact(COL_ICON_WIDTH))
                .column(egui_extras::Column::exact(COL_VENDOR_WIDTH))
                .column(egui_extras::Column::exact(COL_COLOR_WIDTH))
                .column(egui_extras::Column::exact(COL_BORDER_WIDTH))
                .column(egui_extras::Column::remainder().at_least(COL_PREVIEW_MIN))
                .header(HEADER_HEIGHT, |mut header| {
                    for label in [
                        &i18n.settings.icons.table_header_icon,
                        &i18n.settings.icons.table_header_vendor,
                        &i18n.settings.icons.table_header_color,
                        &i18n.settings.icons.table_header_border,
                        &i18n.settings.icons.table_header_preview,
                    ] {
                        header.col(|ui| {
                            ui.strong(label);
                        });
                    }
                })
                .body(|_| {});
        });
    }

    fn render_groups(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        icon_settings: &mut IconSettings,
        settings_changed: &mut bool,
        force_open: Option<bool>,
        grouped_icons: GroupedIcons,
    ) {
        egui::ScrollArea::vertical()
            .id_salt("icons_overrides_tree_scroll")
            .max_height(BODY_MAX_HEIGHT)
            .show(ui, |ui| {
                for (category, icons) in grouped_icons {
                    Self::render_category(
                        ui,
                        state,
                        icon_settings,
                        settings_changed,
                        force_open,
                        category,
                        icons,
                    );
                }
            });
    }

    fn render_category(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        icon_settings: &mut IconSettings,
        settings_changed: &mut bool,
        force_open: Option<bool>,
        category: String,
        icons: Vec<&Icon>,
    ) {
        crate::widgets::Accordion::new(
            format!("icons_advanced_{category}"),
            egui::RichText::new(&category).strong(),
            |ui| Self::render_category_table(ui, state, icon_settings, settings_changed, icons),
        )
        .default_open(true)
        .force_open(force_open)
        .show(ui);
    }

    fn render_category_table(
        ui: &mut egui::Ui,
        state: &mut crate::app_state::AppState,
        icon_settings: &mut IconSettings,
        settings_changed: &mut bool,
        icons: Vec<&Icon>,
    ) {
        egui_extras::TableBuilder::new(ui)
            .striped(true)
            .resizable(false)
            .vscroll(false)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(egui_extras::Column::exact(COL_ICON_WIDTH))
            .column(egui_extras::Column::exact(COL_VENDOR_WIDTH))
            .column(egui_extras::Column::exact(COL_COLOR_WIDTH))
            .column(egui_extras::Column::exact(COL_BORDER_WIDTH))
            .column(egui_extras::Column::remainder().at_least(COL_PREVIEW_MIN))
            .body(|body| {
                body.rows(ROW_HEIGHT, icons.len(), |mut row| {
                    let icon = icons[row.index()];
                    super::table_row::IconsTableRowOps::render_row(
                        &mut row,
                        state,
                        icon,
                        icon_settings,
                        settings_changed,
                    );
                });
            });
    }
}
