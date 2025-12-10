use bevy::prelude::*;

use crate::{
    components::{
        health::Health,
        upgrades::PlayerUpgrades,
    },
    core::resources::asset_loader::SceneAssets,
    core::resources::schedule::InGameSet,
    core::state::GameState,
    systems::physics::{
        collision::{Collider, CollisionDamage},
        movement::{Acceleration, MovingObjectBundle, Velocity},
    },
};

const STARTING_TRANSLATION: Vec3 = Vec3::new(0.0, 0.0, -20.0);
const SPACESHIP_RADIUS: f32 = 2.5;
const SPACESHIP_SPEED: f32 = 25.0;
const SPACESHIP_ROTATION_SPEED: f32 = 2.5;
const SPACESHIP_ROLL_SPEED: f32 = 2.5;
const SPACESHIP_HEALTH: f32 = 100.0;
const SPACESHIP_COLLISION_DAMAGE: f32 = 100.0;
const MISSILE_SPEED: f32 = 50.0;
const MISSILE_FORWARD_SPAWN_SCALAR: f32 = 7.5;
const MISSILE_RADIUS: f32 = 1.0;
const MISSILE_HEALTH: f32 = 1.0;
const MISSILE_COLLISION_DAMAGE: f32 = 10.0; // Increased base damage
const BASE_FIRE_RATE: f32 = 0.25; // Seconds between shots

#[derive(Component, Debug)]
pub struct Spaceship;

#[derive(Component, Debug)]
pub struct SpaceshipShield;

#[derive(Component, Debug)]
pub struct SpaceshipMissile;

#[derive(Component, Debug)]
pub struct WeaponCooldown {
    pub timer: Timer,
}

impl Default for WeaponCooldown {
    fn default() -> Self {
        Self {
            timer: Timer::from_seconds(BASE_FIRE_RATE, TimerMode::Repeating),
        }
    }
}

pub struct SpaceshipPlugin;

impl Plugin for SpaceshipPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(PostStartup, spawn_spaceship)
            .add_systems(
                Update,
                (
                    spaceship_movement_controls,
                    spaceship_weapon_controls,
                    spaceship_shield_controls,
                )
                    .chain()
                    .in_set(InGameSet::UserInput)
                    .run_if(in_state(GameState::InGame)),
            )
            .add_systems(
                Update, 
                spaceship_destroyed
                    .in_set(InGameSet::EntityUpdates)
                    .run_if(in_state(GameState::InGame))
            )
            // Handle restart from GameOver - spawn spaceship when transitioning TO InGame FROM GameOver
            .add_systems(OnExit(GameState::GameOver), spawn_spaceship_on_restart);
    }
}

fn spawn_spaceship(
    mut commands: Commands, 
    scene_assets: Res<SceneAssets>,
    upgrades: Res<PlayerUpgrades>,
    selected_ship: Res<crate::components::ship::SelectedShip>,
) {
    info!("[SPAWN] spawn_spaceship: spawning spaceship (PostStartup)");
    spawn_spaceship_entity(&mut commands, &scene_assets, &upgrades, &selected_ship);
}

/// Spawn spaceship when exiting GameOver state (restart)
fn spawn_spaceship_on_restart(
    mut commands: Commands,
    scene_assets: Res<SceneAssets>,
    upgrades: Res<PlayerUpgrades>,
    selected_ship: Res<crate::components::ship::SelectedShip>,
) {
    info!("[SPAWN] spawn_spaceship_on_restart: spawning spaceship (restart from GameOver)");
    spawn_spaceship_entity(&mut commands, &scene_assets, &upgrades, &selected_ship);
}

fn spawn_spaceship_entity(
    commands: &mut Commands,
    scene_assets: &SceneAssets,
    upgrades: &PlayerUpgrades,
    selected_ship: &crate::components::ship::SelectedShip,
) {
    let base_health = selected_ship.ship_type.base_health();
    let max_health = base_health + upgrades.bonus_health();

    // Determine visual scene based on ship type
    let scene_handle = match selected_ship.ship_type {
        crate::components::ship::ShipType::Standard => scene_assets.spaceship.clone(),
        crate::components::ship::ShipType::Laser => scene_assets.spaceship_speedster.clone(),
        crate::components::ship::ShipType::Guardian => scene_assets.spaceship_defensive.clone(),
    };

    commands.spawn((
        MovingObjectBundle {
            velocity: Velocity::new(Vec3::ZERO),
            acceleration: Acceleration::new(Vec3::ZERO),
            collider: Collider::new(SPACESHIP_RADIUS),
            scene_root: SceneRoot(scene_handle),
            transform: Transform::from_translation(STARTING_TRANSLATION),
            global_transform: GlobalTransform::from(Transform::from_translation(STARTING_TRANSLATION)),
            inherited_visibility: InheritedVisibility::default(),
            visibility: Visibility::default(),
        },
        Spaceship,
        WeaponCooldown::default(),
        Health::new(max_health),
        CollisionDamage::new(SPACESHIP_COLLISION_DAMAGE),
        // Add the selected ship component so we can query it later
        selected_ship.ship_type,
    ))
    .with_children(|parent| {
        // Add thruster VFX as a child entity
        parent.spawn((
            crate::systems::visuals::vfx::Thruster {
                offset: Vec3::new(0.0, 0.0, 2.5), // Behind ship
                base_scale: Vec3::new(0.8, 0.8, 3.0),
            },
            Transform::from_translation(Vec3::new(0.0, 0.0, 2.5)),
            GlobalTransform::default(),
            Visibility::default(),
            InheritedVisibility::default(),
        ));
    });

    // Guardian ship starts with a shield? Or just has the ability?
    if selected_ship.ship_type == crate::components::ship::ShipType::Guardian {
        // Add passive shield component?
        // For now, let's just rely on the high health.
    }
}
    




fn spaceship_movement_controls(
    mut query: Query<(&mut Transform, &mut Velocity, &mut Acceleration, &crate::components::ship::ShipType), With<Spaceship>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    upgrades: Res<PlayerUpgrades>,
    mut trail_events: MessageWriter<crate::systems::visuals::vfx::SpawnEngineTrail>,
) {
    let Some((mut transform, mut velocity, mut acceleration, ship_type)) = query.iter_mut().next() else {
        return;
    };

    let mut rotation = 0.0;
    let mut roll = 0.0;
    let mut thrust = 0.0;
    
    // Apply movement speed upgrade to base ship speed
    let speed = ship_type.base_speed() * upgrades.move_speed_multiplier();

    if keyboard_input.pressed(KeyCode::KeyD) {
        rotation = -SPACESHIP_ROTATION_SPEED * time.delta_secs();
    } else if keyboard_input.pressed(KeyCode::KeyA) {
        rotation = SPACESHIP_ROTATION_SPEED * time.delta_secs();
    }

    if keyboard_input.pressed(KeyCode::KeyS) {
        thrust = -speed;
    } else if keyboard_input.pressed(KeyCode::KeyW) {
        thrust = speed;
        // Emit engine trail
        trail_events.write(crate::systems::visuals::vfx::SpawnEngineTrail {
            position: transform.translation - transform.forward() * 2.0, // Behind ship
        });
    }

    if keyboard_input.pressed(KeyCode::ShiftLeft) {
        roll = -SPACESHIP_ROLL_SPEED * time.delta_secs();
    } else if keyboard_input.pressed(KeyCode::ControlLeft) {
        roll = SPACESHIP_ROLL_SPEED * time.delta_secs();
    }

    // Rotate around the Y-axis.
    transform.rotate_y(rotation);

    // Rotate around the local Z-axis.
    transform.rotate_local_z(roll);

    // Apply thrust as acceleration
    // We multiply by a factor to make it feel responsive enough against the drag
    let thrust_force = 5.0; 
    acceleration.value = -transform.forward() * thrust * thrust_force;
}

fn spaceship_weapon_controls(
    mut commands: Commands,
    mut query: Query<(&Transform, &mut WeaponCooldown, &crate::components::ship::ShipType), With<Spaceship>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
    scene_assets: Res<SceneAssets>,
    time: Res<Time>,
    upgrades: Res<PlayerUpgrades>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
    mut muzzle_events: MessageWriter<crate::systems::visuals::vfx::SpawnMuzzleFlash>,
) {
    let Ok((transform, mut cooldown, ship_type)) = query.single_mut() else {
        return;
    };
    
    // Update cooldown timer
    cooldown.timer.tick(time.delta().mul_f32(upgrades.fire_rate_multiplier()));
    
    if keyboard_input.pressed(KeyCode::Space) {
        if cooldown.timer.is_finished() {
            let damage = MISSILE_COLLISION_DAMAGE * upgrades.damage_multiplier();
            let speed = MISSILE_SPEED * upgrades.projectile_speed_multiplier();
            let extra_shots = upgrades.extra_projectiles();
            
            // Emit Muzzle Flash
            muzzle_events.write(crate::systems::visuals::vfx::SpawnMuzzleFlash {
                position: transform.translation + -transform.forward() * 2.5, // Tip of ship
                size: 0.5,
            });
            
            match ship_type {
                crate::components::ship::ShipType::Standard | crate::components::ship::ShipType::Guardian => {
                    // Standard Missile Logic
                    spawn_missile(&mut commands, &scene_assets, transform, 0.0, damage, speed, *ship_type, &upgrades);

                    if extra_shots > 0 {
                        let spread = 0.26;
                        for i in 1..=extra_shots {
                            let angle = if i % 2 == 1 {
                                spread * ((i + 1) / 2) as f32
                            } else {
                                -spread * (i / 2) as f32
                            };
                            spawn_missile(&mut commands, &scene_assets, transform, angle, damage, speed, *ship_type, &upgrades);
                        }
                    }
                }
                crate::components::ship::ShipType::Laser => {
                    // Laser Logic: Piercing Beam
                    // Use a Cylinder mesh for the beam
                    let laser_speed = speed * 3.0; // Very fast
                    let laser_damage = damage * 0.5; // Less damage per tick/hit but hits multiple
                    
                    let mesh = meshes.add(Cylinder::new(0.2, 4.0));
                    let material = materials.add(StandardMaterial {
                        base_color: Color::srgb(1.0, 0.0, 0.0),
                        emissive: LinearRgba::new(2.0, 0.0, 0.0, 1.0), // Bright glowing red
                        ..default()
                    });
                    
                    let mut spawn_laser = |angle: f32| {
                        let rotation = Quat::from_rotation_y(angle);
                        let spawn_transform = transform.mul_transform(Transform::from_rotation(rotation));
                        let spawn_pos = spawn_transform.translation + -spawn_transform.forward() * MISSILE_FORWARD_SPAWN_SCALAR;
                        
                        // Cylinder is Y-up. We need to rotate it to point -Z.
                        let mesh_rotation = Quat::from_rotation_x(-std::f32::consts::FRAC_PI_2);
                        
                        let mut entity = commands.spawn((
                            MovingObjectBundle {
                                velocity: Velocity::new(-spawn_transform.forward() * laser_speed),
                                acceleration: Acceleration::new(Vec3::ZERO),
                                collider: Collider::new(0.5), // Smaller collider
                                scene_root: SceneRoot(Handle::default()),
                                transform: Transform::from_translation(spawn_pos).with_rotation(spawn_transform.rotation),
                                global_transform: GlobalTransform::from(Transform::from_translation(spawn_pos).with_rotation(spawn_transform.rotation)),
                                inherited_visibility: InheritedVisibility::default(),
                                visibility: Visibility::default(),
                            },
                            SpaceshipMissile,
                            Health::new(MISSILE_HEALTH), // Doesn't matter if piercing?
                            CollisionDamage::new(laser_damage),
                            Piercing, // New component
                            crate::systems::visuals::vfx::Billboard, // Make lasers face camera
                        ));
                        
                        entity.with_children(|parent| {
                            parent.spawn((
                                Mesh3d(mesh.clone()),
                                MeshMaterial3d(material.clone()),
                                Transform::from_rotation(mesh_rotation),
                            ));
                        });
                    };
                    
                    spawn_laser(0.0);
                    
                    if extra_shots > 0 {
                        let spread = 0.1; // Narrower spread for laser
                        for i in 1..=extra_shots {
                            let angle = if i % 2 == 1 {
                                spread * ((i + 1) / 2) as f32
                            } else {
                                -spread * (i / 2) as f32
                            };
                            spawn_laser(angle);
                        }
                    }
                }
            }
        }
    }
}

#[derive(Component)]
pub struct Piercing;

fn spawn_missile(
    commands: &mut Commands,
    scene_assets: &SceneAssets,
    ship_transform: &Transform,
    angle_offset: f32,
    damage: f32,
    speed: f32,
    ship_type: crate::components::ship::ShipType,
    upgrades: &PlayerUpgrades,
) {
    // Calculate spawn position and direction
    let mut spawn_transform = *ship_transform;
    spawn_transform.rotate_y(angle_offset);

    let direction = -spawn_transform.forward();
    let spawn_pos = ship_transform.translation + direction * MISSILE_FORWARD_SPAWN_SCALAR;

    // Determine projectile variant based on upgrades
    let variant = if upgrades.has_explosive {
        crate::systems::projectiles::ProjectileVariant::Explosive
    } else if upgrades.has_homing {
        crate::systems::projectiles::ProjectileVariant::Homing
    } else if upgrades.has_split_shot {
        crate::systems::projectiles::ProjectileVariant::Split
    } else {
        crate::systems::projectiles::ProjectileVariant::Standard
    };

    let mut entity = commands.spawn((
        MovingObjectBundle {
            velocity: Velocity::new(direction * speed),
            acceleration: Acceleration::new(Vec3::ZERO),
            collider: Collider::new(MISSILE_RADIUS),
            scene_root: SceneRoot(scene_assets.missiles.clone()),
            transform: Transform::from_translation(spawn_pos).with_rotation(spawn_transform.rotation),
            global_transform: GlobalTransform::from(Transform::from_translation(spawn_pos).with_rotation(spawn_transform.rotation)),
            inherited_visibility: InheritedVisibility::default(),
            visibility: Visibility::default(),
        },
        SpaceshipMissile,
        Health::new(MISSILE_HEALTH),
        CollisionDamage::new(damage),
        variant,
        crate::systems::visuals::vfx::Billboard,
        crate::systems::projectiles::ProjectileData {
            ship_type,
            variant,
        },
    ));

    // Add behavior-specific components
    if upgrades.has_homing {
        entity.insert(crate::systems::projectiles::HomingProjectile {
            turn_speed: 2.0,
        });
    }

    if upgrades.has_explosive {
        entity.insert(crate::systems::projectiles::ExplosiveProjectile {
            explosion_radius: 8.0,
            explosion_damage: damage * 0.5,
        });
    }

    if upgrades.has_split_shot {
        entity.insert(crate::systems::projectiles::SplitProjectile {
            split_count: 3,
            has_split: false,
        });
    }

    if upgrades.has_piercing {
        entity.insert(Piercing);
    }
}

fn spaceship_shield_controls(
    mut commands: Commands,
    query: Query<Entity, With<Spaceship>>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    let Ok(spaceship) = query.single() else {
        return;
    };
    if keyboard_input.pressed(KeyCode::Tab) {
        commands.entity(spaceship).insert(SpaceshipShield);
    }
}

fn spaceship_destroyed(
    mut next_state: ResMut<NextState<GameState>>,
    mut removed: RemovedComponents<Spaceship>,
    mut death_stats: ResMut<crate::components::lives::DeathStats>,
    score: Res<crate::components::score::Score>,
    time: Res<Time>,
) {
    // This fires ONCE when Spaceship component is removed (entity despawned)
    for _entity in removed.read() {
        info!("Spaceship destroyed! Going to game over screen...");

        // Record stats for death screen
        death_stats.final_score = score.value;
        death_stats.time_survived = time.elapsed_secs();

        // Death cause will be set by the collision system
        // If not set, default to Unknown
        if death_stats.cause.is_none() {
            death_stats.cause = Some(crate::components::lives::DeathCause::Unknown);
        }

        // Go straight to game over (no respawn)
        next_state.set(GameState::GameOver);
    }
}
