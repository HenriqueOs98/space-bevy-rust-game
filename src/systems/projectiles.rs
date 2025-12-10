use bevy::prelude::*;
use crate::{
    components::ship::ShipType,
    core::resources::schedule::InGameSet,
    systems::physics::collision::{Collider, CollisionDamage},
};

// ===============================================================
//  PROJECTILE VARIANTS
// ===============================================================

#[derive(Component, Debug, Clone, Copy)]
pub enum ProjectileVariant {
    // Standard missiles
    Standard,

    // Advanced behaviors
    Homing,
    Explosive,
    Split,
}

#[derive(Component, Debug, Clone, Copy)]
pub struct ProjectileData {
    pub ship_type: crate::components::ship::ShipType,
    pub variant: ProjectileVariant,
}

impl ProjectileVariant {
    /// Get color for this projectile type
    pub fn color(&self, ship_type: ShipType) -> Color {
        match self {
            ProjectileVariant::Standard => match ship_type {
                ShipType::Standard => Color::srgb(0.3, 0.7, 1.0),   // Cyan
                ShipType::Laser => Color::srgb(1.0, 0.2, 0.2),      // Red
                ShipType::Guardian => Color::srgb(0.2, 1.0, 0.3),   // Green
            },
            ProjectileVariant::Homing => Color::srgb(1.0, 0.5, 1.0),     // Magenta
            ProjectileVariant::Explosive => Color::srgb(1.0, 0.6, 0.0),  // Orange
            ProjectileVariant::Split => Color::srgb(0.5, 1.0, 1.0),      // Light cyan
        }
    }

    /// Get emissive intensity
    pub fn emissive_intensity(&self) -> f32 {
        match self {
            ProjectileVariant::Standard => 1.5,
            ProjectileVariant::Homing => 2.5,
            ProjectileVariant::Explosive => 3.0,
            ProjectileVariant::Split => 2.0,
        }
    }

    /// Get scale multiplier
    pub fn scale(&self) -> f32 {
        match self {
            ProjectileVariant::Standard => 1.0,
            ProjectileVariant::Homing => 1.2,
            ProjectileVariant::Explosive => 1.5,
            ProjectileVariant::Split => 0.8,
        }
    }
}

// ===============================================================
//  HOMING BEHAVIOR
// ===============================================================

#[derive(Component)]
pub struct HomingProjectile {
    pub turn_speed: f32,
}

fn homing_projectile_system(
    mut projectiles: Query<(&mut crate::systems::physics::movement::Velocity, &Transform, &HomingProjectile)>,
    enemies: Query<&Transform, (With<crate::entities::enemy::Enemy>, Without<HomingProjectile>)>,
    time: Res<Time>,
) {
    for (mut velocity, proj_transform, homing) in projectiles.iter_mut() {
        // Find nearest enemy
        let mut nearest_dist = f32::MAX;
        let mut nearest_pos = None;

        for enemy_transform in enemies.iter() {
            let dist = proj_transform.translation.distance(enemy_transform.translation);
            if dist < nearest_dist {
                nearest_dist = dist;
                nearest_pos = Some(enemy_transform.translation);
            }
        }

        // Steer towards nearest enemy
        if let Some(target_pos) = nearest_pos {
            let to_target = (target_pos - proj_transform.translation).normalize_or_zero();
            let current_dir = velocity.value.normalize_or_zero();

            // Gradually turn towards target
            let new_dir = (current_dir + to_target * homing.turn_speed * time.delta_secs()).normalize_or_zero();
            let speed = velocity.value.length();
            velocity.value = new_dir * speed;
        }
    }
}

// ===============================================================
//  EXPLOSIVE BEHAVIOR
// ===============================================================

#[derive(Component)]
pub struct ExplosiveProjectile {
    pub explosion_radius: f32,
    pub explosion_damage: f32,
}

#[derive(Event, Message)]
pub struct ExplosionEvent {
    pub position: Vec3,
    pub radius: f32,
    pub damage: f32,
}

fn handle_explosion_damage(
    mut events: MessageReader<ExplosionEvent>,
    mut damageable: Query<(&Transform, &Collider, &mut crate::components::health::Health)>,
    mut explosion_vfx: MessageWriter<crate::systems::visuals::vfx::SpawnExplosion>,
    mut particle_vfx: MessageWriter<crate::systems::visuals::vfx::SpawnParticleBurst>,
) {
    for event in events.read() {
        // Spawn VFX
        explosion_vfx.write(crate::systems::visuals::vfx::SpawnExplosion {
            position: event.position,
            size: event.radius * 0.5,
        });

        particle_vfx.write(crate::systems::visuals::vfx::SpawnParticleBurst {
            origin: event.position,
            count: 20,
            speed: 15.0,
        });

        // Deal damage to all entities in radius
        for (transform, collider, mut health) in damageable.iter_mut() {
            let dist = transform.translation.distance(event.position);
            if dist < event.radius + collider.radius {
                // Falloff damage based on distance
                let damage_mult = 1.0 - (dist / event.radius).clamp(0.0, 1.0);
                health.value -= event.damage * damage_mult;
            }
        }
    }
}

// ===============================================================
//  SPLIT SHOT BEHAVIOR
// ===============================================================

#[derive(Component)]
pub struct SplitProjectile {
    pub split_count: u32,
    pub has_split: bool,
}

#[derive(Event, Message)]
pub struct SplitProjectileEvent {
    pub position: Vec3,
    pub original_velocity: Vec3,
    pub damage: f32,
    pub count: u32,
}

fn handle_split_projectiles(
    mut commands: Commands,
    mut events: MessageReader<SplitProjectileEvent>,
    scene_assets: Res<crate::core::resources::asset_loader::SceneAssets>,
) {
    use std::f32::consts::PI;

    for event in events.read() {
        let angle_step = (2.0 * PI) / event.count as f32;

        for i in 0..event.count {
            let angle = angle_step * i as f32;
            let speed = event.original_velocity.length() * 0.7;

            // Create rotation around the velocity vector
            let forward = event.original_velocity.normalize_or_zero();
            let right = if forward.y.abs() < 0.9 {
                Vec3::Y.cross(forward).normalize()
            } else {
                Vec3::X.cross(forward).normalize()
            };
            let up = forward.cross(right);

            let direction = (forward + (right * angle.cos() + up * angle.sin()) * 0.5).normalize();

            commands.spawn((
                crate::systems::physics::movement::MovingObjectBundle {
                    velocity: crate::systems::physics::movement::Velocity::new(direction * speed),
                    acceleration: crate::systems::physics::movement::Acceleration::new(Vec3::ZERO),
                    collider: Collider::new(0.5),
                    scene_root: SceneRoot(scene_assets.missiles.clone()),
                    transform: Transform::from_translation(event.position),
                    global_transform: GlobalTransform::default(),
                    inherited_visibility: InheritedVisibility::default(),
                    visibility: Visibility::default(),
                },
                crate::entities::spaceship::SpaceshipMissile,
                crate::components::health::Health::new(1.0),
                CollisionDamage::new(event.damage * 0.6), // Reduced damage per split
                ProjectileVariant::Split,
                crate::systems::visuals::vfx::Billboard,
            ));
        }
    }
}

// ===============================================================
//  PROJECTILE COLORING SYSTEM
// ===============================================================

#[derive(Component)]
struct ProjectileColorApplied;

fn colorize_projectiles(
    mut commands: Commands,
    projectiles: Query<(Entity, &ProjectileData), (Without<ProjectileColorApplied>, With<crate::entities::spaceship::SpaceshipMissile>)>,
    children: Query<&Children>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mesh_materials: Query<&MeshMaterial3d<StandardMaterial>>,
) {
    for (entity, data) in projectiles.iter() {
        // Mark as processed
        commands.entity(entity).insert(ProjectileColorApplied);

        // Get color and emissive for this variant
        let color = data.variant.color(data.ship_type);
        let emissive_mult = data.variant.emissive_intensity();
        let emissive_color: LinearRgba = color.into();

        // Find child entities with materials
        if let Ok(child_entities) = children.get(entity) {
            for child in child_entities.iter() {
                if let Ok(mat_handle) = mesh_materials.get(child) {
                    if let Some(material) = materials.get_mut(&mat_handle.0) {
                        material.base_color = color;
                        material.emissive = LinearRgba::new(
                            emissive_color.red * emissive_mult,
                            emissive_color.green * emissive_mult,
                            emissive_color.blue * emissive_mult,
                            1.0,
                        );
                    }
                }
            }
        }
    }
}

// ===============================================================
//  PLUGIN
// ===============================================================

pub struct ProjectilePlugin;

impl Plugin for ProjectilePlugin {
    fn build(&self, app: &mut App) {
        app
            .add_message::<ExplosionEvent>()
            .add_message::<SplitProjectileEvent>()
            .add_systems(
                Update,
                (
                    colorize_projectiles,
                    homing_projectile_system,
                    handle_explosion_damage,
                    handle_split_projectiles,
                )
                    .in_set(InGameSet::EntityUpdates),
            );
    }
}
