use std::any::Any;

use bevy_inspector_egui::{egui, reflect_inspector::InspectorUi};
use bevy_reflect::PartialReflect;
use enum_map::{Enum, EnumMap};

pub fn ui_for_enum_map<K: Enum + PartialReflect, V: PartialReflect>(
    map: &mut EnumMap<K, V>,
    ui: &mut egui::Ui,
    id: egui::Id,
    _options: &dyn Any,
    env: &mut InspectorUi<'_, '_>,
) -> bool {
    let mut changed = false;

    egui::Grid::new(id).show(ui, |ui| {
        for (i, (key, value)) in map.iter_mut().enumerate() {
            let ui_id = id.with(i);
            env.ui_for_reflect_readonly_with_options(&key, ui, ui_id, &());
            changed |= env.ui_for_reflect_with_options(value, ui, ui_id, &());
            ui.end_row();
        }
    });

    changed
}

pub fn ui_for_enum_map_readonly<K: Enum + PartialReflect, V: PartialReflect>(
    map: &EnumMap<K, V>,
    ui: &mut egui::Ui,
    id: egui::Id,
    _options: &dyn Any,
    env: &mut InspectorUi<'_, '_>,
) {
    egui::Grid::new(id).show(ui, |ui| {
        for (i, (key, value)) in map.iter().enumerate() {
            let ui_id = id.with(i);
            env.ui_for_reflect_readonly_with_options(&key, ui, ui_id, &());
            env.ui_for_reflect_readonly_with_options(value, ui, ui_id, &());
            ui.end_row();
        }
    });
}
