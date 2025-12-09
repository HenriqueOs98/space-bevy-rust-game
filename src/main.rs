mod components;
mod core;
mod debug;
mod entities;
mod systems;

use bevy::prelude::*;

use core::resources::asset_loader::AssetLoaderPlugin;
use core::resources::schedule::SchedulePlugin;
use core::state::StatePlugin;
use entities::asteroids::AsteroidPlugin;
use entities::camera::CameraPlugin;
use entities::spaceship::SpaceshipPlugin;
use systems::lifecycle::despawn::DespawnPlugin;
use systems::physics::collision::CollisionDetectionPlugin;
use systems::physics::movement::MovementPlugin;
use debug::DebugPlugin;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.1, 0.0, 0.15)))
        .insert_resource(AmbientLight {
            color: Color::default(),
            brightness: 750.0,
            ..Default::default()
        })
        .add_plugins(DefaultPlugins)
        .add_plugins((
            AssetLoaderPlugin,
            SpaceshipPlugin,
            AsteroidPlugin,
            MovementPlugin,
            CollisionDetectionPlugin,
            DespawnPlugin,
            SchedulePlugin,
            StatePlugin,
            CameraPlugin,
            DebugPlugin,
        ))
        .run();
}
