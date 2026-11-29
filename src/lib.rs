mod assets;
#[cfg(feature = "dev")]
mod debug;
mod gameplay;
mod input;
mod menu;

use bevy::prelude::*;

use crate::{
    assets::{config::ConfigPlugin, song::SongScanPlugin},
    gameplay::GameplayPlugin,
    input::InputPlugin,
    menu::song_select::SongSelectPlugin,
};

pub use crate::assets::{DtxAssetPlugin, DtxAssetReaderPlugin};

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        #[cfg(feature = "dev")]
        app.add_plugins(debug::plugin);

        app.add_plugins((
            ConfigPlugin,
            InputPlugin,
            SongScanPlugin,
            SongSelectPlugin,
            GameplayPlugin,
        ))
        .init_state::<GameState>();
    }
}

#[derive(States, Clone, Copy, Debug, Eq, PartialEq, Hash, Default, Reflect)]
enum GameState {
    #[default]
    SongSelect,
    Gameplay,
}
