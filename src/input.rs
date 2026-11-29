use bevy::{
    input::{InputSystems, keyboard::KeyboardInput},
    prelude::*,
};
use bevy_seedling::{
    firewheel::clock::InstantSeconds,
    time::{Audio, AudioTime},
};

use crate::assets::{config::Config, song::DrumNote};

pub struct InputPlugin;

impl Plugin for InputPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<DrumHitEvent>()
            .add_systems(PreUpdate, handle_keyboard.after(InputSystems));
    }
}

#[derive(Message, Debug)]
pub struct DrumHitEvent {
    pub instant: InstantSeconds,
    pub note: DrumNote,
}

fn handle_keyboard(
    mut keyboard: MessageReader<KeyboardInput>,
    mut events: MessageWriter<DrumHitEvent>,
    config: If<Res<Config>>,
    time: Res<Time<Audio>>,
) {
    for input in keyboard.read() {
        if input.repeat || !input.state.is_pressed() {
            continue;
        }

        let trigger = input.key_code.into();
        if let Some(note) = config.drum_input_map.trigger_note(&trigger) {
            events.write(DrumHitEvent {
                instant: time.now(),
                note,
            });
        }
    }
}
