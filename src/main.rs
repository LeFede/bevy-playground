use bevy::app::App;
use bevy::app::Startup;
use bevy::log::{Level, LogPlugin};
use bevy::prelude::default;
use bevy::prelude::AppExtStates;
use bevy::prelude::IntoScheduleConfigs;
use bevy::state::app::StatesPlugin;
use playground::plugins::{FpsPlugin, WindowPlugin};
use playground::states::GameState;
use playground::systems::{log, spawn_green_square};

fn main() {
    print!("\x1B[2J\x1B[1;1H");

    App::new()
        .add_plugins((
            LogPlugin {
                level: Level::ERROR,
                ..default()
            },
            StatesPlugin,
            FpsPlugin::set(1),
            WindowPlugin::set(true),
        ))
        .add_systems(Startup, (spawn_green_square, log).chain())
        .init_state::<GameState>()
        .run();
}
