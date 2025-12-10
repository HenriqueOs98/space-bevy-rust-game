use bevy::prelude::*;
use rand::prelude::*;
use std::ops::Range;

use crate::{
    components::health::Health,
    core::resources::asset_loader::SceneAssets,
    core::resources::schedule::InGameSet,
    entities::spaceship::Spaceship,
    systems::physics::{
        collision::{Collider, CollisionDamage},
        movement::{Acceleration, MovingObjectBundle, Velocity},
    },
};

const SPAWN_RANGE_X: Range<f32> = -25.0..25.0;
const SPAWN_RANGE_Z: Range<f32> = 0.0..25.0;
const ENEMY_SPAWN_TIME_SECONDS: f32 = 10.0; // Rare spawn
const ENEMY_SPEED: f32 = 15.0;
const ENEMY_ROTATION_SPEED: f32 = 2.0;
const ENEMY_RADIUS: f32 = 2.5; // Same as spaceship
const ENEMY_HEALTH: f32 = 50.0;
const ENEMY_COLLISION_DAMAGE: f32 = 50.0;

const ENEMY_MISSILE_SPEED: f32 = 40.0;
const ENEMY_MISSILE_RADIUS: f32 = 1.0;
const ENEMY_MISSILE_HEALTH: f32 = 1.0;
const ENEMY_MISSILE_DAMAGE: f32 = 10.0;
const ENEMY_FIRE_RATE: f32 = 2.0;
const ENEMY_ATTACK_RANGE: f32 = 30.0;

#[derive(Component, Debug)]
pub struct Enemy;

#[derive(Component, Debug)]
pub struct EnemyMissile;

#[derive(Resource)]
pub struct EnemySpawnTimer {
    timer: Timer,
}

#[derive(Component)]
pub struct EnemyWeaponCooldown {
    timer: Timer,
}

pub struct EnemyPlugin;

impl Plugin for EnemyPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(EnemySpawnTimer {
            timer: Timer::from_seconds(ENEMY_SPAWN_TIME_SECONDS, TimerMode::Repeating),
        })
        .add_systems(
            Update,
            (spawn_enemies, enemy_movement, enemy_shooting, despawn_far_enemies)
                .in_set(InGameSet::EntityUpdates),
        );
    }
}

const MIN_SPAWN_DISTANCE: f32 = 40.0;
const MAX_SPAWN_DISTANCE: f32 = 70.0;
const DESPAWN_DISTANCE: f32 = 100.0;

fn spawn_enemies(
    mut commands: Commands,
    mut spawn_timer: ResMut<EnemySpawnTimer>,
    time: Res<Time>,
    scene_assets: Res<SceneAssets>,
    player_query: Query<&Transform, With<Spaceship>>,
) {
    spawn_timer.timer.tick(time.delta());
    if !spawn_timer.timer.just_finished() {
        return;
    }

    let Some(player_transform) = player_query.iter().next() else {
        return;
    };

    let mut rng = rand::rng();
    
    // Spawn in a ring around the player
    let angle = rng.random_range(0.0..std::f32::consts::TAU);
    let distance = rng.random_range(MIN_SPAWN_DISTANCE..MAX_SPAWN_DISTANCE);
    
    let offset = Vec3::new(angle.cos() * distance, 0.0, angle.sin() * distance);
    let translation = player_transform.translation + offset;

    commands.spawn((
        MovingObjectBundle {
            velocity: Velocity::new(Vec3::ZERO),
            acceleration: Acceleration::new(Vec3::ZERO),
            collider: Collider::new(ENEMY_RADIUS),
            scene_root: SceneRoot(scene_assets.spaceship_enemy.clone()),
            transform: Transform::from_translation(translation),
            global_transform: GlobalTransform::default(),
            inherited_visibility: InheritedVisibility::default(),
            visibility: Visibility::default(),
        },
        Enemy,
        Health::new(ENEMY_HEALTH),
        CollisionDamage::new(ENEMY_COLLISION_DAMAGE),
        EnemyWeaponCooldown {
            timer: Timer::from_seconds(ENEMY_FIRE_RATE, TimerMode::Repeating),
        },
    ));
    
    info!("Spawned Enemy at {:?}", translation);
}

fn despawn_far_enemies(
    mut commands: Commands,
    query: Query<(Entity, &Transform), With<Enemy>>,
    player_query: Query<&Transform, With<Spaceship>>,
) {
    let Some(player_transform) = player_query.iter().next() else {
        return;
    };

    for (entity, transform) in query.iter() {
        if transform.translation.distance(player_transform.translation) > DESPAWN_DISTANCE {
            commands.entity(entity).despawn();
        }
    }
}

fn enemy_movement(
    mut enemy_query: Query<(&mut Transform, &mut Velocity), With<Enemy>>,
    player_query: Query<&Transform, (With<Spaceship>, Without<Enemy>)>,
    time: Res<Time>,
) {
    let Some(player_transform) = player_query.iter().next() else {
        return;
    };

    for (mut transform, mut velocity) in enemy_query.iter_mut() {
        // Calculate direction to player
        let direction = player_transform.translation - transform.translation;
        let distance = direction.length();
        
        if distance > 1.0 {
            let target_dir = direction.normalize();
            
            // Rotate towards player
            let forward = -transform.forward(); // Model forward is -Z
            let angle = forward.angle_between(target_dir);
            
            // Simple rotation logic (could be improved with Quaternions but this works for 2D-ish)
            // Determine if we need to rotate left or right
            let cross = forward.cross(target_dir);
            let rotation_sign = if cross.y > 0.0 { 1.0 } else { -1.0 };
            
            if angle > 0.1 {
                transform.rotate_y(rotation_sign * ENEMY_ROTATION_SPEED * time.delta_secs());
            }
            
            // Move forward
            velocity.value = -transform.forward() * ENEMY_SPEED;
        } else {
            velocity.value = Vec3::ZERO;
        }
    }
}

fn enemy_shooting(
    mut commands: Commands,
    mut enemy_query: Query<(&Transform, &mut EnemyWeaponCooldown), With<Enemy>>,
    player_query: Query<&Transform, (With<Spaceship>, Without<Enemy>)>,
    scene_assets: Res<SceneAssets>,
    time: Res<Time>,
) {
    let Some(player_transform) = player_query.iter().next() else {
        return;
    };

    for (transform, mut cooldown) in enemy_query.iter_mut() {
        cooldown.timer.tick(time.delta());
        
        let distance = transform.translation.distance(player_transform.translation);
        
        if distance < ENEMY_ATTACK_RANGE && cooldown.timer.is_finished() {
            // Shoot!
            let spawn_pos = transform.translation + -transform.forward() * 5.0;
            
            commands.spawn((
                MovingObjectBundle {
                    velocity: Velocity::new(-transform.forward() * ENEMY_MISSILE_SPEED),
                    acceleration: Acceleration::new(Vec3::ZERO),
                    collider: Collider::new(ENEMY_MISSILE_RADIUS),
                    scene_root: SceneRoot(scene_assets.missiles.clone()),
                    transform: Transform::from_translation(spawn_pos).with_rotation(transform.rotation),
                    global_transform: GlobalTransform::default(),
                    inherited_visibility: InheritedVisibility::default(),
                    visibility: Visibility::default(),
                },
                EnemyMissile,
                Health::new(ENEMY_MISSILE_HEALTH),
                CollisionDamage::new(ENEMY_MISSILE_DAMAGE),
                crate::systems::visuals::vfx::Billboard, // Make enemy missiles face camera
            ));
        }
    }
}
