use bevy::app::App;
use bevy_inspector_egui::{
    bevy_egui::prelude::egui,
    inspector_egui_impls::{InspectorEguiImpl, InspectorPrimitive},
    reflect_inspector::InspectorUi,
};

use super::*;

pub fn plugin(app: &mut App) {
    app.register_type_data::<DrumInputMap, InspectorEguiImpl>();
}

impl InspectorPrimitive for DrumInputMap {
    fn ui(
        &mut self,
        ui: &mut egui::Ui,
        options: &dyn std::any::Any,
        id: egui::Id,
        env: InspectorUi<'_, '_>,
    ) -> bool {
        self.ui_readonly(ui, options, id, env);
        false
    }

    fn ui_readonly(
        &self,
        ui: &mut egui::Ui,
        _options: &dyn std::any::Any,
        id: egui::Id,
        mut env: InspectorUi<'_, '_>,
    ) {
        if self.note_to_triggers.is_empty() {
            ui.label("(Empty Bindings)");
            return;
        }

        egui::Grid::new(id).show(ui, |ui| {
            for (note, ..) in DrumInputMapParser::CONFIG_KEYS_AND_DEFAULTS {
                let id = id.with(note);
                env.ui_for_reflect_readonly_with_options(note, ui, id, &());

                for trigger in self.trigger_list(note) {
                    match trigger {
                        Some(trigger) => ui.label(trigger.in_game_display().to_string()),
                        None => ui.weak("<>"),
                    };
                }
                ui.end_row();
            }
        });
    }
}
