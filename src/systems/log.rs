// use crate::components::Tal;
use bevy::prelude::*;

pub fn log(query: Query<&Transform, Without<Camera>>) {
    for t in query.iter() {
        println!("x:{} y:{}", t.translation.x, t.translation.y);
    }
}
