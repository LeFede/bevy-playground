use bevy::app::ScheduleRunnerPlugin;
use bevy::prelude::*;
use std::time::Duration;

pub struct FpsPlugin {
    fps: f64,
}

impl FpsPlugin {
    pub fn set(fps: u32) -> Self {
        Self { fps: fps as f64 }
    }
}

impl Plugin for FpsPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(ScheduleRunnerPlugin::run_loop(Duration::from_secs_f64(
            1.0 / self.fps,
        )));
    }
}
