use crate::states::AppMode;
use crate::systems::print_app;
use bevy::prelude::*;

pub struct PrintAppMode;

impl Plugin for PrintAppMode {
    fn build(&self, app: &mut App) {
        app.add_systems(OnEnter(AppMode::Headless), print_app)
            .add_systems(OnEnter(AppMode::Normal), print_app)
            .add_systems(Update, print_app.run_if(in_state(AppMode::Headless)));
        // .init_state::<AppMode>();
        // .insert_state(AppMode::Normal);
    }
}
