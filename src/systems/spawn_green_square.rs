// use crate::components::Tal;
use bevy::prelude::*;
use bevy::sprite::Sprite;

// use crate::components::Player;

pub fn spawn_green_square(mut commands: Commands) {
    // Spawn múltiples sprites para ver el efecto de mover la cámara
    for x in 0..=0 {
        commands.spawn((
            Transform::from_xyz(x as f32 * 150.0, 0.0, 0.0),
            Sprite {
                color: Color::srgb(0.25, 0.75, 0.25),
                custom_size: Some(Vec2::new(100.0, 100.0)),
                ..default()
            },
        ));
    }
}
