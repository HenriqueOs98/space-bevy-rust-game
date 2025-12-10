use bevy::prelude::*;
use std::collections::HashMap;

use crate::{
    components::health::Health,
    core::resources::schedule::InGameSet,
    entities::{asteroids::Asteroid, spaceship::{Spaceship, SpaceshipMissile}},
};

#[derive(Component, Debug)]
pub struct Collider {
    pub radius: f32,
    pub colliding_entities: Vec<Entity>,
}

impl Collider {
    pub fn new(radius: f32) -> Self {
        Self {
            radius,
            colliding_entities: vec![],
        }
    }
}

#[derive(Component, Debug)]
pub struct CollisionDamage {
    pub amount: f32,
}

impl CollisionDamage {
    pub fn new(amount: f32) -> Self {
        Self { amount }
    }
}

#[derive(Event, Message, Clone, Copy, Debug)]
pub struct CollisionEvent {
    pub entity: Entity,
    pub collided_entity: Entity,
}

impl CollisionEvent {
    pub fn new(entity: Entity, collided_entity: Entity) -> Self {
        Self {
            entity,
            collided_entity,
        }
    }
}

pub struct CollisionDetectionPlugin;

impl Plugin for CollisionDetectionPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            collision_detection.in_set(InGameSet::CollisionDetection),
        )
        .add_systems(
            Update,
            handle_collisions::<Asteroid>.in_set(InGameSet::EntityUpdates),
        )
        .add_systems(
            Update,
            handle_collisions::<Spaceship>.in_set(InGameSet::EntityUpdates),
        )
        .add_systems(
            Update,
            handle_collisions::<SpaceshipMissile>.in_set(InGameSet::EntityUpdates),
        )
        .add_systems(
            Update,
            handle_collisions::<crate::entities::enemy::Enemy>.in_set(InGameSet::EntityUpdates),
        )
        .add_systems(
            Update,
            handle_collisions::<crate::entities::enemy::EnemyMissile>.in_set(InGameSet::EntityUpdates),
        )
        .add_systems(
            Update,
            apply_collision_damage.in_set(InGameSet::EntityUpdates),
        )
        .add_systems(
            Update,
            apply_collision_vfx.in_set(InGameSet::EntityUpdates),
        )
        .add_message::<CollisionEvent>();
    }
}

fn collision_detection(mut query: Query<(Entity, &GlobalTransform, &mut Collider)>) {
    let mut colliding_entities: HashMap<Entity, Vec<Entity>> = HashMap::new();

    // First phase: Detect collisions.
    for (entity_a, transform_a, collider_a) in query.iter() {
        for (entity_b, transform_b, collider_b) in query.iter() {
            if entity_a != entity_b {
                let pos_a = transform_a.translation();
                let pos_b = transform_b.translation();
                let distance = pos_a.distance(pos_b);
                let min_dist = collider_a.radius + collider_b.radius;
                
                if distance < min_dist {
                    colliding_entities
                        .entry(entity_a)
                        .or_insert_with(Vec::new)
                        .push(entity_b);
                }
            }
        }
    }

    // Second phase: Update colliders.
    for (entity, _, mut collider) in query.iter_mut() {
        collider.colliding_entities.clear();
        if let Some(collisions) = colliding_entities.get(&entity) {
            collider
                .colliding_entities
                .extend(collisions.iter().copied());
        }
    }
}

fn handle_collisions<T: Component>(
    mut collision_event_writer: MessageWriter<CollisionEvent>,
    query: Query<(Entity, &Collider), With<T>>,
) {
    for (entity, collider) in query.iter() {
        for &collided_entity in collider.colliding_entities.iter() {
            // Entity collided with another entity of the same type.
            if query.get(collided_entity).is_ok() {
                continue;
            }
            // Send collision event.
            collision_event_writer.write(CollisionEvent::new(entity, collided_entity));
        }
    }
}

fn apply_collision_vfx(
    mut collision_event_reader: MessageReader<CollisionEvent>,
    health_query: Query<&GlobalTransform>,
    collision_damage_query: Query<&CollisionDamage>,
    spaceship_query: Query<Entity, With<Spaceship>>,
    spaceship_missile_query: Query<Entity, With<SpaceshipMissile>>,
    enemy_missile_query: Query<Entity, With<crate::entities::enemy::EnemyMissile>>,
    mut screen_shake_events: MessageWriter<crate::systems::visuals::vfx::ScreenShakeEvent>,
    mut hit_flash_events: MessageWriter<crate::systems::visuals::vfx::HitFlashEvent>,
    mut damage_number_events: MessageWriter<crate::systems::visuals::vfx::SpawnDamageNumber>,
    mut explosion_events: MessageWriter<crate::systems::visuals::vfx::SpawnExplosion>,
    mut spark_events: MessageWriter<crate::systems::visuals::vfx::SpawnImpactSparks>,
) {
    for &CollisionEvent {
        entity,
        collided_entity,
    } in collision_event_reader.read()
    {
        let Ok(transform) = health_query.get(entity) else {
            continue;
        };

        let Ok(collision_damage) = collision_damage_query.get(collided_entity) else {
            continue;
        };

        // --- JUICE: Hit Flash ---
        hit_flash_events.write(crate::systems::visuals::vfx::HitFlashEvent {
            entity,
            flash_color: Color::WHITE,
            duration: 0.1,
        });

        // --- JUICE: Damage Numbers ---
        damage_number_events.write(crate::systems::visuals::vfx::SpawnDamageNumber {
            amount: collision_damage.amount as i32,
            world_pos: transform.translation(),
        });

        // --- JUICE: Camera Shake ---
        let shake_amount = if spaceship_query.contains(entity) {
            0.5
        } else {
            0.1
        };
        screen_shake_events.write(crate::systems::visuals::vfx::ScreenShakeEvent {
            intensity: shake_amount,
            duration: 0.2,
        });

        // --- JUICE: Impact Sparks ---
        spark_events.write(crate::systems::visuals::vfx::SpawnImpactSparks {
            position: transform.translation(),
            count: 8,
        });

        // Projectile impact explosions
        if spaceship_missile_query.contains(collided_entity) || enemy_missile_query.contains(collided_entity) {
            if let Ok(proj_transform) = health_query.get(collided_entity) {
                explosion_events.write(crate::systems::visuals::vfx::SpawnExplosion {
                    position: proj_transform.translation(),
                    size: 1.5,
                });
            }
        }
    }
}

pub fn apply_collision_damage(
    mut commands: Commands,
    mut collision_event_reader: MessageReader<CollisionEvent>,
    mut health_query: Query<&mut Health>,
    collision_damage_query: Query<&CollisionDamage>,
    spaceship_query: Query<Entity, With<Spaceship>>,
    spaceship_missile_query: Query<Entity, With<SpaceshipMissile>>,
    enemy_query: Query<Entity, With<crate::entities::enemy::Enemy>>,
    enemy_missile_query: Query<Entity, With<crate::entities::enemy::EnemyMissile>>,
    asteroid_query: Query<Entity, With<crate::entities::asteroids::Asteroid>>,
    shield_query: Query<Entity, With<crate::entities::spaceship::SpaceshipShield>>,
    piercing_query: Query<Entity, With<crate::entities::spaceship::Piercing>>,
    explosive_query: Query<&crate::systems::projectiles::ExplosiveProjectile>,
    split_query: Query<(&crate::systems::projectiles::SplitProjectile, &crate::systems::physics::movement::Velocity)>,
    projectile_transforms: Query<&Transform>,
    mut death_stats: ResMut<crate::components::lives::DeathStats>,
    mut explosion_events: MessageWriter<crate::systems::projectiles::ExplosionEvent>,
    mut split_events: MessageWriter<crate::systems::projectiles::SplitProjectileEvent>,
) {
    for &CollisionEvent {
        entity,
        collided_entity,
    } in collision_event_reader.read()
    {
        let Ok(mut health) = health_query.get_mut(entity) else {
            continue;
        };

        let Ok(collision_damage) = collision_damage_query.get(collided_entity) else {
            continue;
        };

        // Check for Shield
        if shield_query.contains(entity) {
            info!("Shield blocked damage!");
            commands.entity(entity).remove::<crate::entities::spaceship::SpaceshipShield>();
            continue;
        }

        health.value -= collision_damage.amount;

        // Track death cause if this kills the spaceship
        if spaceship_query.contains(entity) && health.value <= 0.0 {
            use crate::components::lives::DeathCause;

            let cause = if enemy_missile_query.contains(collided_entity) {
                DeathCause::EnemyMissile
            } else if enemy_query.contains(collided_entity) {
                DeathCause::Enemy
            } else if asteroid_query.contains(collided_entity) {
                DeathCause::Asteroid
            } else {
                DeathCause::Collision
            };

            death_stats.record_death(cause);
            info!("Player died from: {:?}", cause);
        }

        // Handle Projectile Despawn
        // If collided_entity is a missile, it usually despawns on hit.
        // But if it is Piercing, it should NOT despawn.
        if spaceship_missile_query.contains(collided_entity) {
            // Check for explosive projectile
            if let Ok(explosive) = explosive_query.get(collided_entity) {
                if let Ok(transform) = projectile_transforms.get(collided_entity) {
                    explosion_events.write(crate::systems::projectiles::ExplosionEvent {
                        position: transform.translation,
                        radius: explosive.explosion_radius,
                        damage: explosive.explosion_damage,
                    });
                }
            }

            // Check for split projectile
            if let Ok((split, velocity)) = split_query.get(collided_entity) {
                if !split.has_split {
                    if let Ok(transform) = projectile_transforms.get(collided_entity) {
                        if let Ok(damage) = collision_damage_query.get(collided_entity) {
                            split_events.write(crate::systems::projectiles::SplitProjectileEvent {
                                position: transform.translation,
                                original_velocity: velocity.value,
                                damage: damage.amount,
                                count: split.split_count,
                            });
                        }
                    }
                }
            }

            if !piercing_query.contains(collided_entity) {
                 commands.entity(collided_entity).despawn();
            }
        } else if enemy_missile_query.contains(collided_entity) {
             commands.entity(collided_entity).despawn();
        }
    }
}
