use std::ops::Range;

use bevy::prelude::*;
use rand::prelude::*;

use crate::{
    components::health::Health,
    core::resources::asset_loader::SceneAssets,
    core::resources::schedule::InGameSet,
    systems::physics::{
        collision::{Collider, CollisionDamage},
        movement::{Acceleration, MovingObjectBundle, Velocity},
    },
};

const SPAWN_RANGE_X: Range<f32> = -25.0..25.0;
const SPAWN_RANGE_Z: Range<f32> = 0.0..25.0;
const SPAWN_TIME_SECONDS: f32 = 2.5;
const ROTATE_SPEED: f32 = 2.5;

// Asteroid size configurations
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum AsteroidSize {
    Large,
    Medium,
    Small,
}

impl AsteroidSize {
    pub fn radius(&self) -> f32 {
        match self {
            AsteroidSize::Large => 2.0,  // Was 3.0
            AsteroidSize::Medium => 1.0, // Was 1.5
            AsteroidSize::Small => 0.5,  // Was 0.8
        }
    }

    pub fn health(&self) -> f32 {
        match self {
            AsteroidSize::Large => 80.0,
            AsteroidSize::Medium => 40.0,
            AsteroidSize::Small => 20.0,
        }
    }

    pub fn collision_damage(&self) -> f32 {
        match self {
            AsteroidSize::Large => 35.0,
            AsteroidSize::Medium => 20.0,
            AsteroidSize::Small => 10.0,
        }
    }

    pub fn velocity_scalar(&self) -> f32 {
        match self {
            AsteroidSize::Large => 5.0,
            AsteroidSize::Medium => 7.0,
            AsteroidSize::Small => 10.0,
        }
    }

    pub fn points(&self) -> u32 {
        match self {
            AsteroidSize::Large => 10,
            AsteroidSize::Medium => 20,
            AsteroidSize::Small => 50,
        }
    }

    pub fn scale(&self) -> f32 {
        match self {
            AsteroidSize::Large => 0.8,
            AsteroidSize::Medium => 0.4,
            AsteroidSize::Small => 0.2,
        }
    }

    pub fn split_into(&self) -> Option<AsteroidSize> {
        match self {
            AsteroidSize::Large => Some(AsteroidSize::Medium),
            AsteroidSize::Medium => Some(AsteroidSize::Small),
            AsteroidSize::Small => None,
        }
    }
}

#[derive(Component, Debug)]
pub struct Asteroid {
    pub size: AsteroidSize,
}

#[derive(Component)]
struct HasSplit;

#[derive(Resource, Debug)]
pub struct SpawnTimer {
    timer: Timer,
}

pub struct AsteroidPlugin;

impl Plugin for AsteroidPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(SpawnTimer {
            timer: Timer::from_seconds(SPAWN_TIME_SECONDS, TimerMode::Repeating),
        })
        .add_systems(
            Update,
            (spawn_asteroid, rotate_asteroids, despawn_far_asteroids)
                .in_set(InGameSet::EntityUpdates),
        )
        // Split runs AFTER scoring to ensure asteroids can be scored when they die
        .add_systems(
            Update,
            split_asteroids_on_death
                .in_set(InGameSet::EntityUpdates)
                .after(crate::systems::scoring::award_points_for_destroyed_asteroids),
        );
    }
}

const MIN_SPAWN_DISTANCE: f32 = 50.0;
const MAX_SPAWN_DISTANCE: f32 = 80.0;
const DESPAWN_DISTANCE: f32 = 120.0;

fn spawn_asteroid(
    mut commands: Commands,
    mut spawn_timer: ResMut<SpawnTimer>,
    time: Res<Time>,
    scene_assets: Res<SceneAssets>,
    player_query: Query<&Transform, With<crate::entities::spaceship::Spaceship>>,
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

    // Always spawn large asteroids at edges
    spawn_asteroid_at(
        &mut commands,
        &scene_assets,
        translation,
        AsteroidSize::Large,
    );
}

fn despawn_far_asteroids(
    mut commands: Commands,
    query: Query<(Entity, &Transform), With<Asteroid>>,
    player_query: Query<&Transform, With<crate::entities::spaceship::Spaceship>>,
) {
    let Some(player_transform) = player_query.iter().next() else {
        return;
    };

    for (entity, transform) in query.iter() {
        if transform.translation.distance(player_transform.translation) > DESPAWN_DISTANCE {
            commands.entity(entity).despawn(); // Safe to use despawn() as it removes children too
        }
    }
}

fn spawn_asteroid_at(
    commands: &mut Commands,
    scene_assets: &SceneAssets,
    translation: Vec3,
    size: AsteroidSize,
) {
    let mut rng = rand::rng();

    let mut random_unit_vector =
        || Vec3::new(rng.random_range(-1.0..1.0), 0., rng.random_range(-1.0..1.0)).normalize_or_zero();
    let velocity = random_unit_vector() * size.velocity_scalar();
    let acceleration = random_unit_vector() * 1.0;

    let mut transform = Transform::from_translation(translation);
    transform.scale = Vec3::splat(size.scale());

    commands.spawn((
        MovingObjectBundle {
            velocity: Velocity::new(velocity),
            acceleration: Acceleration::new(acceleration),
            collider: Collider::new(size.radius()),
            scene_root: SceneRoot(scene_assets.asteroid.clone()),
            transform,
            global_transform: GlobalTransform::default(),
            inherited_visibility: InheritedVisibility::default(),
            visibility: Visibility::default(),
        },
        Asteroid { size },
        Health::new(size.health()),
        CollisionDamage::new(size.collision_damage()),
    ));
}

fn split_asteroids_on_death(
    mut commands: Commands,
    query: Query<(Entity, &Transform, &Asteroid, &Health), Without<HasSplit>>,
    scene_assets: Res<SceneAssets>,
) {
    for (entity, transform, asteroid, health) in query.iter() {
        // Check if asteroid is about to die
        if health.value <= 0.0 {
            // Check if this asteroid can split
            if let Some(smaller_size) = asteroid.size.split_into() {
                info!("Asteroid {:?} splitting into 2x {:?}", asteroid.size, smaller_size);

                // Spawn 2 smaller asteroids at the same position
                for _ in 0..2 {
                    spawn_asteroid_at(
                        &mut commands,
                        &scene_assets,
                        transform.translation,
                        smaller_size,
                    );
                }
            }

            // Mark this asteroid as split to prevent spawning multiple times
            commands.entity(entity).insert(HasSplit);
        }
    }
}

fn rotate_asteroids(mut query: Query<&mut Transform, With<Asteroid>>, time: Res<Time>) {
    for mut transform in query.iter_mut() {
        transform.rotate_local_z(ROTATE_SPEED * time.delta_secs());
    }
}