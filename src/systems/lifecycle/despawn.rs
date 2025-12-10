use bevy::prelude::*;

use crate::{
    components::health::Health,
    core::resources::schedule::InGameSet,
    core::state::GameState,
    entities::spaceship::SpaceshipMissile,
};

const DESPAWN_DISTANCE: f32 = 100.0;

pub struct DespawnPlugin;

impl Plugin for DespawnPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (despawn_far_away_missiles, despawn_dead_entities)
                .in_set(InGameSet::DespawnEntities),
        )
        .add_systems(OnEnter(GameState::GameOver), despawn_all_entities);
    }
}

fn despawn_far_away_missiles(
    mut commands: Commands,
    query: Query<(Entity, &GlobalTransform), With<SpaceshipMissile>>,
) {
    // Only despawn missiles that go too far
    // Spaceships and asteroids now wrap around screen
    for (entity, transform) in query.iter() {
        let distance = transform.translation().distance(Vec3::ZERO);

        if distance > DESPAWN_DISTANCE {
            commands.entity(entity).despawn();
        }
    }
}

pub fn despawn_dead_entities(
    mut commands: Commands,
    query: Query<(Entity, &Health, &GlobalTransform, Option<&crate::entities::enemy::Enemy>, Option<&crate::entities::asteroids::Asteroid>)>,
    scene_assets: Res<crate::core::resources::asset_loader::SceneAssets>,
    mut explosion_events: MessageWriter<crate::systems::visuals::vfx::SpawnExplosion>,
    mut particle_events: MessageWriter<crate::systems::visuals::vfx::SpawnParticleBurst>,
) {
    for (entity, health, transform, enemy, asteroid) in query.iter() {
        if health.value <= 0.0 {
            let position = transform.translation();

            // Determine explosion size based on entity type
            let explosion_size = if enemy.is_some() {
                // Enemy explosion
                explosion_events.write(crate::systems::visuals::vfx::SpawnExplosion {
                    position,
                    size: 3.0,
                });
                particle_events.write(crate::systems::visuals::vfx::SpawnParticleBurst {
                    origin: position,
                    count: 15,
                    speed: 12.0,
                });
                crate::entities::powerup::spawn_powerup(&mut commands, &scene_assets, position);
            } else if asteroid.is_some() {
                // Asteroid explosion
                explosion_events.write(crate::systems::visuals::vfx::SpawnExplosion {
                    position,
                    size: 2.5,
                });
                particle_events.write(crate::systems::visuals::vfx::SpawnParticleBurst {
                    origin: position,
                    count: 10,
                    speed: 10.0,
                });
            } else {
                // Generic explosion
                explosion_events.write(crate::systems::visuals::vfx::SpawnExplosion {
                    position,
                    size: 2.0,
                });
            };

            commands.entity(entity).despawn();
        }
    }
}

fn despawn_all_entities(mut commands: Commands, query: Query<Entity, With<Health>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}
