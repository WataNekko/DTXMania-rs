use bevy::app::App;
use bevy_inspector_egui::quick::ResourceInspectorPlugin;

use super::*;
use crate::debug::inspector_toggled;

pub fn plugin(app: &mut App) {
    app.add_plugins((
        input::debug::plugin,
        ResourceInspectorPlugin::<Config>::default().run_if(inspector_toggled()),
    ));
}
