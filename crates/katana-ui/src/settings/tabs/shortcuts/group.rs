use super::ShortcutsTabOps;
use crate::app_state::AppState;
use crate::state::command_inventory::CommandInventory;
use crate::state::command_inventory::CommandInventoryItem;
use crate::state::command_inventory::types::CommandGroup;
use eframe::egui;
use std::collections::HashMap;

struct ShortcutRows<'a> {
    state: &'a mut AppState,
    recording_id: &'a str,
    salt: egui::Id,
    bindings: &'a HashMap<String, String>,
}
impl ShortcutsTabOps {
    /* WHY: Renders one accordion group of shortcuts, filtered by the search query */
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn render_group(
        ui: &mut egui::Ui,
        state: &mut AppState,
        group: CommandGroup,
        search_lower: &str,
        recording_id: &str,
        recording_id_salt: egui::Id,
        os_bindings: &HashMap<String, String>,
        accordion_line: bool,
        force_open: Option<bool>,
    ) {
        let all_cmds = CommandInventory::all();
        let cmds_in_group: Vec<&CommandInventoryItem> = all_cmds
            .iter()
            .filter(|c| {
                c.group == group
                    && (search_lower.is_empty()
                        || (c.label)().to_lowercase().contains(search_lower))
            })
            .collect();

        if cmds_in_group.is_empty() {
            return;
        }

        let mut rows = ShortcutRows {
            state,
            recording_id,
            salt: recording_id_salt,
            bindings: os_bindings,
        };
        Self::show_commands(
            ui,
            group,
            &cmds_in_group,
            &mut rows,
            accordion_line,
            force_open,
        );
    }
    fn show_commands(
        ui: &mut egui::Ui,
        group: CommandGroup,
        commands: &[&CommandInventoryItem],
        rows: &mut ShortcutRows<'_>,
        accordion_line: bool,
        force_open: Option<bool>,
    ) {
        ui.push_id(group, |ui| {
            crate::widgets::Accordion::new(
                format!("shortcuts_accordion_{:?}", group),
                egui::RichText::new(group.localized_name())
                    .strong()
                    .size(crate::settings::SECTION_HEADER_SIZE),
                |ui| rows.table(ui, commands),
            )
            .default_open(true)
            .force_open(force_open)
            .show_vertical_line(accordion_line)
            .show(ui);
        });

        ui.add_space(crate::settings::SECTION_SPACING);
    }
}

impl ShortcutRows<'_> {
    fn table(&mut self, ui: &mut egui::Ui, commands: &[&CommandInventoryItem]) {
        use super::row::{ROW_ACTIONS_WIDTH, ROW_H, ROW_LABEL_WIDTH, ROW_SHORTCUT_WIDTH};
        egui_extras::TableBuilder::new(ui)
            .resizable(false)
            .vscroll(false)
            .cell_layout(egui::Layout::left_to_right(egui::Align::Center))
            .column(egui_extras::Column::exact(ROW_LABEL_WIDTH))
            .column(egui_extras::Column::remainder().at_least(ROW_SHORTCUT_WIDTH))
            .column(egui_extras::Column::exact(ROW_ACTIONS_WIDTH))
            .body(|body| {
                body.rows(ROW_H, commands.len(), |mut row| {
                    let cmd = commands[row.index()];

                    ShortcutsTabOps::render_command_row(
                        &mut row,
                        self.state,
                        cmd,
                        self.recording_id,
                        self.salt,
                        self.bindings,
                    );
                });
            });
    }
}
