use bevy::prelude::*;

use crate::core::resources::schedule::InGameSet;
use crate::entities::spaceship::Spaceship;
use crate::systems::physics::movement::Velocity;
use crate::systems::physics::collision::Collider;
use crate::components::health::Health;

pub struct DebugPlugin;

impl Plugin for DebugPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, (debug_spaceship, draw_colliders).chain().after(InGameSet::EntityUpdates));
    }
}

/// Debug system specifically for spaceship
fn debug_spaceship(
    spaceship_query: Query<(Entity, &Transform, &GlobalTransform, &Velocity, &Collider, &Health), With<Spaceship>>,
) {
    for (entity, transform, global_transform, _velocity, collider, health) in spaceship_query.iter() {
        // Log collision info
        if !collider.colliding_entities.is_empty() {
            info!(
                "[DEBUG] Spaceship {:?} COLLISION! colliding with {:?}, health={}, local_pos={:?}, global_pos={:?}",
                entity, collider.colliding_entities, health.value, transform.translation, global_transform.translation()
            );
        }
    }
}

/// Draw collider gizmos
fn draw_colliders(
    mut gizmos: Gizmos,
    query: Query<(&GlobalTransform, &Collider)>,
) {
    for (transform, collider) in query.iter() {
        // Draw a circle on the XZ plane (Y=0)
        gizmos.circle(
            transform.translation(),
            collider.radius,
            Color::srgb(0.0, 1.0, 0.0), // Green circle
        );
    }
}
