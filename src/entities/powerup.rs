use bevy::prelude::*;
use rand::prelude::*;

use crate::{
    components::{
        health::Health,
        ship::{ShipType, WeaponType},
    },
    core::resources::{asset_loader::SceneAssets, schedule::InGameSet},
    entities::spaceship::Spaceship,
    systems::physics::{
        collision::Collider,
        movement::{Acceleration, MovingObjectBundle, Velocity},
    },
};

const POWERUP_RADIUS: f32 = 1.5;
const POWERUP_DURATION: f32 = 10.0; // Seconds before despawning if not collected
const POWERUP_SPAWN_CHANCE: f32 = 0.3; // 30% chance on enemy death

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerupType {
    Health,
    Shield,
    WeaponSwitch(WeaponType),
}

#[derive(Component, Debug)]
pub struct Powerup {
    pub powerup_type: PowerupType,
    pub timer: Timer,
}

pub struct PowerupPlugin;

impl Plugin for PowerupPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(
            Update,
            (powerup_collection, powerup_lifecycle)
                .in_set(InGameSet::EntityUpdates),
        );
    }
}

pub fn spawn_powerup(
    commands: &mut Commands,
    scene_assets: &SceneAssets,
    position: Vec3,
) {
    let mut rng = rand::rng();
    if rng.random::<f32>() > POWERUP_SPAWN_CHANCE {
        return;
    }

    let powerup_type = match rng.random_range(0..3) {
        0 => PowerupType::Health,
        1 => PowerupType::Shield,
        _ => {
            if rng.random_bool(0.5) {
                PowerupType::WeaponSwitch(WeaponType::Missile)
            } else {
                PowerupType::WeaponSwitch(WeaponType::Laser)
            }
        },
    };

    // Color based on type (placeholder since we don't have separate models)
    // We can't easily change color of a scene root without traversing children.
    // So we'll just spawn it and maybe add a PointLight or something?
    // Or just rely on the user picking it up.
    
    commands.spawn((
        MovingObjectBundle {
            velocity: Velocity::new(Vec3::ZERO),
            acceleration: Acceleration::new(Vec3::ZERO),
            collider: Collider::new(POWERUP_RADIUS),
            scene_root: SceneRoot(scene_assets.asteroid.clone()), // Placeholder: use asteroid model but small
            transform: Transform::from_translation(position).with_scale(Vec3::splat(0.3)),
            global_transform: GlobalTransform::from(Transform::from_translation(position)),
            inherited_visibility: InheritedVisibility::default(),
            visibility: Visibility::default(),
        },
        Powerup {
            powerup_type,
            timer: Timer::from_seconds(POWERUP_DURATION, TimerMode::Once),
        },
    ));
    
    info!("Spawned Powerup: {:?}", powerup_type);
}

fn powerup_lifecycle(
    mut commands: Commands,
    mut query: Query<(Entity, &mut Powerup)>,
    time: Res<Time>,
) {
    for (entity, mut powerup) in query.iter_mut() {
        powerup.timer.tick(time.delta());
        if powerup.timer.is_finished() {
            commands.entity(entity).despawn();
        }
    }
}

fn powerup_collection(
    mut commands: Commands,
    mut query: Query<(Entity, &Powerup, &Collider)>,
    mut player_query: Query<(Entity, &Transform, &mut Health, &mut crate::components::ship::ShipType), With<Spaceship>>,
) {
    let Ok((player_entity, _player_transform, mut health, mut ship_type)) = player_query.single_mut() else {
        return;
    };

    for (powerup_entity, powerup, collider) in query.iter() {
        // Simple distance check since collision system handles events but we want immediate effect
        // Actually, let's use the collision event system?
        // But the collision system is generic.
        // Let's just check distance here for simplicity as Powerups are triggers.
        // Wait, Collider component has colliding_entities!
        // We can check that.
        
        if collider.colliding_entities.contains(&player_entity) {
            info!("Collected Powerup: {:?}", powerup.powerup_type);
            
            match powerup.powerup_type {
                PowerupType::Health => {
                    health.value = (health.value + 50.0).min(200.0); // Heal 50, cap at 200
                }
                PowerupType::Shield => {
                    commands.entity(player_entity).insert(crate::entities::spaceship::SpaceshipShield);
                }
                PowerupType::WeaponSwitch(new_weapon) => {
                    // Switch ship type to match weapon?
                    // Or separate weapon from ship type?
                    // Currently weapon logic is tied to ShipType.
                    // So we switch ShipType.
                    match new_weapon {
                        WeaponType::Missile => *ship_type = ShipType::Standard,
                        WeaponType::Laser => *ship_type = ShipType::Laser,
                    }
                }
            }
            
            commands.entity(powerup_entity).despawn();
        }
    }
}
