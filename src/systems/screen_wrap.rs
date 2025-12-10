use bevy::prelude::*;

use crate::core::resources::schedule::InGameSet;
use crate::entities::asteroids::Asteroid;
use crate::entities::spaceship::Spaceship;

// Screen boundaries (matching camera view from 80 units up)
const SCREEN_WIDTH: f32 = 142.0;  // Approximate visible width from camera height
const SCREEN_HEIGHT: f32 = 80.0;  // Approximate visible depth
const WRAP_MARGIN: f32 = 5.0;     // Buffer to prevent pop-in

/// Marker component for entities that should wrap around the screen
#[derive(Component)]
pub struct ScreenWrap;

pub struct ScreenWrapPlugin;

impl Plugin for ScreenWrapPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            wrap_entities_around_screen.in_set(InGameSet::EntityUpdates),
        );
    }
}

// Only wrap entities that are Spaceship or Asteroid (not missiles)
fn wrap_entities_around_screen(
    mut spaceship_query: Query<&mut Transform, With<Spaceship>>,
    mut asteroid_query: Query<&mut Transform, (With<Asteroid>, Without<Spaceship>)>,
) {
    // Wrap spaceship
    for mut transform in spaceship_query.iter_mut() {
        wrap_transform(&mut transform);
    }
    
    // Wrap asteroids
    for mut transform in asteroid_query.iter_mut() {
        wrap_transform(&mut transform);
    }
}

fn wrap_transform(transform: &mut Transform) {
        let pos = &mut transform.translation;

        // Wrap X axis
        if pos.x > SCREEN_WIDTH / 2.0 + WRAP_MARGIN {
            pos.x = -SCREEN_WIDTH / 2.0 - WRAP_MARGIN;
        } else if pos.x < -SCREEN_WIDTH / 2.0 - WRAP_MARGIN {
            pos.x = SCREEN_WIDTH / 2.0 + WRAP_MARGIN;
        }

        // Wrap Z axis (depth in 3D space)
        if pos.z > SCREEN_HEIGHT / 2.0 + WRAP_MARGIN {
            pos.z = -SCREEN_HEIGHT / 2.0 - WRAP_MARGIN;
        } else if pos.z < -SCREEN_HEIGHT / 2.0 - WRAP_MARGIN {
            pos.z = SCREEN_HEIGHT / 2.0 + WRAP_MARGIN;
        }
}
