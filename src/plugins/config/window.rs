use crate::states::AppMode;
use crate::utils::log_ok;
use bevy::a11y::AccessibilityPlugin;
use bevy::app::{App, Plugin, PreStartup, Startup, TaskPoolPlugin};
use bevy::asset::AssetPlugin;
use bevy::core_pipeline::CorePipelinePlugin;
use bevy::diagnostic::FrameCountPlugin;
use bevy::input::InputPlugin;
use bevy::picking::DefaultPickingPlugins;
use bevy::prelude::{Commands, ImagePlugin};
use bevy::render::RenderPlugin;
use bevy::scene::ScenePlugin;
use bevy::sprite::SpritePlugin;
use bevy::state::app::AppExtStates;
use bevy::time::TimePlugin;
use bevy::transform::TransformPlugin;
use bevy::window::{ExitCondition, WindowPlugin as BevyWindow};
use bevy::winit::{WakeUp, WinitPlugin};

pub struct WindowPlugin {
    enabled: bool,
}

impl WindowPlugin {
    pub fn set(on: bool) -> Self {
        Self { enabled: on }
    }
}

impl Plugin for WindowPlugin {
    fn build(&self, app: &mut App) {
        if self.enabled {
            // Configuración con ventana normal
            app.add_plugins((
                TaskPoolPlugin::default(),
                FrameCountPlugin,
                TimePlugin,
                TransformPlugin,
                InputPlugin,
                AccessibilityPlugin,
                AssetPlugin::default(),
                ScenePlugin,
                RenderPlugin::default(),
                ImagePlugin::default(),
                CorePipelinePlugin,
                SpritePlugin,
                DefaultPickingPlugins,
                WinitPlugin::<WakeUp>::default(),
                BevyWindow::default(),
            ));
            app.insert_state(AppMode::Normal);
            app.add_systems(PreStartup, || log_ok("Window Mode Enabled"));
            app.add_systems(Startup, setup_camera);
        } else {
            // Configuración headless (sin ventana)
            let window_plugin = BevyWindow {
                primary_window: None,
                exit_condition: ExitCondition::DontExit,
                close_when_requested: false,
            };
            app.add_plugins(window_plugin);
            app.insert_state(AppMode::Headless);
            app.add_systems(PreStartup, || log_ok("Headless Mode (No Window)"));
        }
    }
}

fn setup_camera(mut commands: Commands) {
    use bevy::prelude::*;
    use bevy::core_pipeline::core_2d::Camera2d;
    
    commands
        .spawn(Camera::default())
        .insert(Camera2d)
        .insert(Transform::from_xyz(150.0, 0.0, 999.0))
        .insert(GlobalTransform::default());
}
