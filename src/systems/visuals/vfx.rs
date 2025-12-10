use bevy::prelude::*;
use std::time::Duration;
use rand::prelude::*;

// ===============================================================
//  VFX RESOURCES (Preloaded materials & meshes)
// ===============================================================

#[derive(Resource)]
pub struct VfxResources {
    // Meshes
    pub sphere_mesh: Handle<Mesh>,
    pub quad_mesh: Handle<Mesh>,
    pub cylinder_mesh: Handle<Mesh>,
    pub circle_mesh: Handle<Mesh>,

    // Materials
    pub explosion_material: Handle<StandardMaterial>,
    pub spark_material: Handle<StandardMaterial>,
    pub flash_material: Handle<StandardMaterial>,
    pub thruster_material: Handle<StandardMaterial>,
    pub light_streak_material: Handle<StandardMaterial>,
}

#[derive(Resource, Default)]
pub struct VfxBudget {
    pub active_particles: u32,
    pub max_particles: u32,
}

impl VfxBudget {
    pub fn can_spawn(&self, count: u32) -> bool {
        self.active_particles + count <= self.max_particles
    }

    pub fn add(&mut self, count: u32) {
        self.active_particles += count;
    }

    pub fn remove(&mut self, count: u32) {
        self.active_particles = self.active_particles.saturating_sub(count);
    }
}

// ===============================================================
//  VFX PLUGIN
// ===============================================================

pub struct VfxPlugin;

impl Plugin for VfxPlugin {
    fn build(&self, app: &mut App) {
        app
            // Resources
            .insert_resource(VfxBudget {
                active_particles: 0,
                max_particles: 500,
            })

            // Events
            .add_message::<ScreenShakeEvent>()
            .add_message::<HitFlashEvent>()
            .add_message::<SpawnDamageNumber>()
            .add_message::<SpawnShockwave>()
            .add_message::<SpawnMuzzleFlash>()
            .add_message::<SpawnSpeedLines>()
            .add_message::<SpawnEngineTrail>()
            .add_message::<SpawnParticleBurst>()
            .add_message::<SpawnExplosion>()
            .add_message::<SpawnImpactSparks>()

            // Setup
            .add_systems(Startup, setup_vfx_resources)

            // Update Systems
            .add_systems(
                Update,
                (
                    setup_thruster_visuals,
                    hit_flash_system,
                    damage_numbers_system,
                    shockwave_system,
                    muzzle_flash_system,
                    speed_lines_system,
                    engine_trails_system,
                    particle_burst_system,
                    explosion_system,
                    impact_sparks_system,
                    thruster_system,
                    light_flicker_system,
                    billboard_system,
                )
            )
            // Screen shake runs after camera follow to apply shake offset on top
            .add_systems(
                Update,
                screen_shake_system.after(crate::core::resources::schedule::InGameSet::EntityUpdates),
            );
    }
}

fn setup_vfx_resources(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let resources = VfxResources {
        // Meshes
        sphere_mesh: meshes.add(Sphere::new(1.0).mesh().ico(2).unwrap()),
        quad_mesh: meshes.add(Rectangle::new(1.0, 1.0)),
        cylinder_mesh: meshes.add(Cylinder::new(0.5, 2.0)),
        circle_mesh: meshes.add(Circle::new(1.0)),

        // Materials
        explosion_material: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.5, 0.0),
            emissive: LinearRgba::new(3.0, 1.5, 0.0, 1.0),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        spark_material: materials.add(StandardMaterial {
            base_color: Color::srgb(1.0, 0.9, 0.5),
            emissive: LinearRgba::new(2.0, 1.8, 1.0, 1.0),
            unlit: true,
            ..default()
        }),
        flash_material: materials.add(StandardMaterial {
            base_color: Color::WHITE,
            emissive: LinearRgba::new(2.0, 2.0, 2.0, 1.0),
            unlit: true,
            ..default()
        }),
        thruster_material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.3, 0.6, 1.0),
            emissive: LinearRgba::new(0.6, 1.2, 2.5, 1.0),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
        light_streak_material: materials.add(StandardMaterial {
            base_color: Color::srgb(0.9, 0.9, 1.0),
            emissive: LinearRgba::new(1.8, 1.8, 2.0, 1.0),
            unlit: true,
            alpha_mode: AlphaMode::Blend,
            ..default()
        }),
    };

    commands.insert_resource(resources);
}

// ===============================================================
//  SCREEN SHAKE (camera impulse)
// ===============================================================

#[derive(Event, Message)]
pub struct ScreenShakeEvent {
    pub intensity: f32,
    pub duration: f32,
}

#[derive(Component)]
struct ScreenShake {
    intensity: f32,
    timer: Timer,
    offset: Vec3,
}

fn screen_shake_system(
    mut commands: Commands,
    mut events: MessageReader<ScreenShakeEvent>,
    mut camera_query: Query<(Entity, &mut Transform, Option<&mut ScreenShake>), With<Camera>>,
    time: Res<Time>,
) {
    // Start camera shake from new events
    for ev in events.read() {
        for (ent, _, existing_shake) in camera_query.iter_mut() {
            if let Some(_) = existing_shake {
                // Already shaking, don't restart
                continue;
            }

            commands.entity(ent).insert(ScreenShake {
                intensity: ev.intensity,
                timer: Timer::new(Duration::from_secs_f32(ev.duration), TimerMode::Once),
                offset: Vec3::ZERO,
            });
        }
    }

    // Update shaking - apply offset on top of current position
    for (ent, mut trans, shake_option) in camera_query.iter_mut() {
        let Some(mut shake) = shake_option else {
            continue;
        };

        // Remove old offset first
        trans.translation -= shake.offset;

        shake.timer.tick(time.delta());

        if shake.timer.is_finished() {
            // Shake finished, remove component
            commands.entity(ent).remove::<ScreenShake>();
            continue;
        }

        // Calculate new offset
        let mag = shake.intensity * (1.0 - shake.timer.fraction());
        let mut rng = rand::rng();
        shake.offset = Vec3::new(
            (rng.random::<f32>() - 0.5) * mag,
            (rng.random::<f32>() - 0.5) * mag,
            0.0,
        );

        // Apply new offset
        trans.translation += shake.offset;
    }
}

// ===============================================================
//  HIT FLASH (mesh material flash on damage)
// ===============================================================

#[derive(Event, Message)]
pub struct HitFlashEvent {
    pub entity: Entity,
    pub flash_color: Color,
    pub duration: f32,
}

#[derive(Component)]
struct HitFlash {
    original_color: Color,
    flash_color: Color,
    timer: Timer,
}

fn hit_flash_system(
    mut commands: Commands,
    mut events: MessageReader<HitFlashEvent>,
    mut q_mesh: Query<(Entity, &MeshMaterial3d<StandardMaterial>)>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    mut q_flash: Query<(Entity, &mut HitFlash, &MeshMaterial3d<StandardMaterial>)>,
    time: Res<Time>,
) {
    // Start flash
    for ev in events.read() {
        if let Ok((ent, mat_handle)) = q_mesh.get_mut(ev.entity) {
            if let Some(mat) = mats.get(mat_handle) {
                commands.entity(ent).insert(HitFlash {
                    original_color: mat.base_color,
                    flash_color: ev.flash_color,
                    timer: Timer::new(Duration::from_secs_f32(ev.duration), TimerMode::Once),
                });
            }
        }
    }

    // Update flash
    for (entity, mut flash, mat_handle) in q_flash.iter_mut() {
        if let Some(mat) = mats.get_mut(mat_handle) {
            flash.timer.tick(time.delta());

            let t = flash.timer.fraction();
            let start: LinearRgba = flash.flash_color.into();
            let end: LinearRgba = flash.original_color.into();
            mat.base_color = start.mix(&end, t).into();
            
            if flash.timer.is_finished() {
                 commands.entity(entity).remove::<HitFlash>();
            }
        }
    }
}

// ===============================================================
//  DAMAGE NUMBERS (floating text)
// ===============================================================

#[derive(Event, Message)]
pub struct SpawnDamageNumber {
    pub amount: i32,
    pub world_pos: Vec3,
}

#[derive(Component)]
struct DamageNumber {
    timer: Timer,
    velocity: Vec3,
}

fn damage_numbers_system(
    mut commands: Commands,
    mut events: MessageReader<SpawnDamageNumber>,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut DamageNumber)>,
) {
    // Spawn damage number
    for ev in events.read() {
        commands.spawn((
            Text2d::new(format!("{}", ev.amount)),
            TextFont {
                font_size: 22.0,
                ..default()
            },
            TextColor(Color::WHITE),
            DamageNumber {
                timer: Timer::from_seconds(0.6, TimerMode::Once),
                velocity: Vec3::new(0.0, 1.2, 0.0),
            },
            Transform::from_translation(ev.world_pos),
            GlobalTransform::default(),
            Visibility::default(),
            InheritedVisibility::default(),
        ));
    }

    // Animate & fade
    for (ent, mut trans, mut dmg) in q.iter_mut() {
        dmg.timer.tick(time.delta());
        trans.translation += dmg.velocity * time.delta_secs();

        dmg.velocity *= 0.92;

        if dmg.timer.is_finished() {
            commands.entity(ent).despawn();
        }
    }
}

// ===============================================================
//  SHOCKWAVE (expanding flat disk)
// ===============================================================

#[derive(Event, Message)]
pub struct SpawnShockwave {
    pub position: Vec3,
    pub max_radius: f32,
}

#[derive(Component)]
struct Shockwave {
    timer: Timer,
    max_radius: f32,
}

fn shockwave_system(
    mut commands: Commands,
    mut events: MessageReader<SpawnShockwave>,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut Shockwave)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for ev in events.read() {
        commands.spawn((
            Mesh3d(meshes.add(Circle::new(1.0))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgba(0.5, 0.8, 1.0, 0.5),
                alpha_mode: AlphaMode::Blend,
                unlit: true,
                ..default()
            })),
            Transform::from_translation(ev.position),
            GlobalTransform::default(),
            Visibility::default(),
            InheritedVisibility::default(),
            Shockwave {
                timer: Timer::from_seconds(0.35, TimerMode::Once),
                max_radius: ev.max_radius,
            },
        ));
    }

    for (ent, mut trans, mut sw) in q.iter_mut() {
        sw.timer.tick(time.delta());

        let t = sw.timer.fraction();
        let r = sw.max_radius * t;

        trans.scale = Vec3::new(r, r, 1.0);

        if sw.timer.is_finished() {
            commands.entity(ent).despawn();
        }
    }
}

// ===============================================================
//  MUZZLE FLASH (fast expanding sprite)
// ===============================================================

#[derive(Event, Message)]
pub struct SpawnMuzzleFlash {
    pub position: Vec3,
    pub size: f32,
}

#[derive(Component)]
struct MuzzleFlash {
    timer: Timer,
    base_size: f32,
}

fn muzzle_flash_system(
    mut commands: Commands,
    mut events: MessageReader<SpawnMuzzleFlash>,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut MuzzleFlash)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for ev in events.read() {
        commands.spawn((
            Mesh3d(meshes.add(Rectangle::new(1.0, 1.0))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.8, 0.4),
                emissive: LinearRgba::new(2.0, 1.6, 0.8, 1.0),
                unlit: true,
                ..default()
            })),
            Transform::from_translation(ev.position).with_scale(Vec3::splat(ev.size)),
            GlobalTransform::default(),
            Visibility::default(),
            InheritedVisibility::default(),
            MuzzleFlash {
                timer: Timer::from_seconds(0.12, TimerMode::Once),
                base_size: ev.size,
            },
        ));
    }

    for (ent, mut trans, mut flash) in q.iter_mut() {
        flash.timer.tick(time.delta());

        let t = flash.timer.fraction();
        trans.scale = Vec3::splat(flash.base_size * (1.0 + 2.5 * t));

        if flash.timer.is_finished() {
            commands.entity(ent).despawn();
        }
    }
}

// ===============================================================
//  SPEED LINES (motion streaks behind a ship)
// ===============================================================

#[derive(Event, Message)]
pub struct SpawnSpeedLines {
    pub parent: Entity,
}

#[derive(Component)]
struct SpeedLines;

fn speed_lines_system(
    mut commands: Commands,
    mut events: MessageReader<SpawnSpeedLines>,
    parents: Query<&Transform>,
) {
    for ev in events.read() {
        if let Ok(trans) = parents.get(ev.parent) {
            commands.spawn((
            Mesh3d(Handle::default()), // Placeholder or copy from parent?
            // Actually SpeedLines usually needs a mesh. The original code copied PbrBundle from parent?
            // "transform: *trans" implies it copies transform.
            // But PbrBundle has mesh/material.
            // If parent has Mesh3d, we should copy it?
            // The original code: `PbrBundle { transform: *trans, ..default() }`
            // This creates a PbrBundle with default mesh/material (Handle::default()) and parent's transform.
            // So it spawns an invisible entity?
            // Ah, SpeedLines system probably adds mesh later? No, it just spawns it.
            // If it's invisible, what's the point?
            // Maybe it's a marker for something else?
            // Or maybe it's meant to be a trail renderer?
            // Let's just replicate the "default mesh/material" behavior.
            Mesh3d(Handle::default()),
            MeshMaterial3d::<StandardMaterial>(Handle::default()),
            *trans,
            GlobalTransform::default(),
            Visibility::default(),
            InheritedVisibility::default(),
            SpeedLines,
        ));
        }
    }
}

// ===============================================================
//  ENGINE TRAILS (decaying quads)
// ===============================================================

#[derive(Event, Message)]
pub struct SpawnEngineTrail {
    pub position: Vec3,
}

#[derive(Component)]
struct EngineTrail {
    timer: Timer,
}

fn engine_trails_system(
    mut commands: Commands,
    mut events: MessageReader<SpawnEngineTrail>,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut EngineTrail)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    for ev in events.read() {
        commands.spawn((
            Mesh3d(meshes.add(Cuboid::new(1.0, 1.0, 1.0))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(0.2, 0.6, 1.0),
                emissive: LinearRgba::new(0.4, 1.2, 2.0, 1.0),
                alpha_mode: AlphaMode::Blend,
                ..default()
            })),
            Transform::from_translation(ev.position).with_scale(Vec3::new(0.05, 0.05, 0.4)),
            GlobalTransform::default(),
            Visibility::default(),
            InheritedVisibility::default(),
            EngineTrail {
                timer: Timer::from_seconds(0.25, TimerMode::Once),
            },
        ));
    }

    for (ent, mut trans, mut trail) in q.iter_mut() {
        trail.timer.tick(time.delta());
        trans.scale *= 0.93;

        if trail.timer.is_finished() {
            commands.entity(ent).despawn();
        }
    }
}

// ===============================================================
//  PARTICLE BURST (fake particles: tiny quads)
// ===============================================================

#[derive(Event, Message)]
pub struct SpawnParticleBurst {
    pub count: u32,
    pub speed: f32,
    pub origin: Vec3,
}

#[derive(Component)]
struct Particle {
    timer: Timer,
    velocity: Vec3,
}

fn particle_burst_system(
    mut commands: Commands,
    mut events: MessageReader<SpawnParticleBurst>,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut Particle)>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut rng = rand::rng();
    for ev in events.read() {
        for _ in 0..ev.count {
            let dir = Vec3::new(
                rng.random::<f32>() - 0.5,
                rng.random::<f32>() - 0.5,
                rng.random::<f32>() - 0.5,
            )
            .normalize_or_zero();

            commands.spawn((
            Mesh3d(meshes.add(Sphere::new(0.1))),
            MeshMaterial3d(materials.add(StandardMaterial {
                base_color: Color::srgb(1.0, 0.5, 0.0),
                emissive: LinearRgba::new(2.0, 1.0, 0.0, 1.0),
                unlit: true,
                ..default()
            })),
            Transform::from_translation(ev.origin).with_scale(Vec3::splat(0.5)),
            GlobalTransform::default(),
            Visibility::default(),
            InheritedVisibility::default(),
            Particle {
                timer: Timer::from_seconds(0.4, TimerMode::Once),
                velocity: dir * ev.speed,
            },
        ));
        }
    }

    for (ent, mut trans, mut p) in q.iter_mut() {
        p.timer.tick(time.delta());

        trans.translation += p.velocity * time.delta_secs();
        p.velocity *= 0.92; // friction

        if p.timer.is_finished() {
            commands.entity(ent).despawn();
        }
    }
}

// ===============================================================
//  EXPLOSION (improved with sphere expansion & light)
// ===============================================================

#[derive(Event, Message)]
pub struct SpawnExplosion {
    pub position: Vec3,
    pub size: f32,
}

#[derive(Component)]
struct Explosion {
    timer: Timer,
    max_size: f32,
}

fn explosion_system(
    mut commands: Commands,
    mut events: MessageReader<SpawnExplosion>,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut Explosion, Option<&mut PointLight>)>,
    vfx_res: Option<Res<VfxResources>>,
    mut budget: ResMut<VfxBudget>,
) {
    let Some(vfx_res) = vfx_res else { return; };

    for ev in events.read() {
        if !budget.can_spawn(1) {
            continue;
        }

        budget.add(1);

        commands.spawn((
            Mesh3d(vfx_res.sphere_mesh.clone()),
            MeshMaterial3d(vfx_res.explosion_material.clone()),
            Transform::from_translation(ev.position).with_scale(Vec3::splat(0.1)),
            GlobalTransform::default(),
            Visibility::default(),
            InheritedVisibility::default(),
            Explosion {
                timer: Timer::from_seconds(0.3, TimerMode::Once),
                max_size: ev.size,
            },
        ))
        .with_children(|parent| {
            parent.spawn((
                PointLight {
                    color: Color::srgb(1.0, 0.5, 0.0),
                    intensity: 5000.0,
                    range: ev.size * 5.0,
                    ..default()
                },
                Transform::default(),
            ));
        });
    }

    for (ent, mut trans, mut expl, light) in q.iter_mut() {
        expl.timer.tick(time.delta());

        let t = expl.timer.fraction();
        let scale = expl.max_size * t;
        trans.scale = Vec3::splat(scale);

        if expl.timer.is_finished() {
            budget.remove(1);
            commands.entity(ent).despawn();
        }
    }
}

// ===============================================================
//  IMPACT SPARKS (small particles with random velocities)
// ===============================================================

#[derive(Event, Message)]
pub struct SpawnImpactSparks {
    pub position: Vec3,
    pub count: u32,
}

#[derive(Component)]
struct Spark {
    timer: Timer,
    velocity: Vec3,
}

fn impact_sparks_system(
    mut commands: Commands,
    mut events: MessageReader<SpawnImpactSparks>,
    time: Res<Time>,
    mut q: Query<(Entity, &mut Transform, &mut Spark)>,
    vfx_res: Option<Res<VfxResources>>,
    mut budget: ResMut<VfxBudget>,
) {
    let Some(vfx_res) = vfx_res else { return; };
    let mut rng = rand::rng();

    for ev in events.read() {
        let count = ev.count.min(20);
        if !budget.can_spawn(count) {
            continue;
        }

        budget.add(count);

        for _ in 0..count {
            let dir = Vec3::new(
                rng.random::<f32>() - 0.5,
                rng.random::<f32>() - 0.5,
                rng.random::<f32>() - 0.5,
            )
            .normalize_or_zero();

            let speed = rng.random::<f32>() * 15.0 + 5.0;

            commands.spawn((
                Mesh3d(vfx_res.sphere_mesh.clone()),
                MeshMaterial3d(vfx_res.spark_material.clone()),
                Transform::from_translation(ev.position).with_scale(Vec3::splat(0.15)),
                GlobalTransform::default(),
                Visibility::default(),
                InheritedVisibility::default(),
                Spark {
                    timer: Timer::from_seconds(0.5, TimerMode::Once),
                    velocity: dir * speed,
                },
            ));
        }
    }

    for (ent, mut trans, mut spark) in q.iter_mut() {
        spark.timer.tick(time.delta());
        trans.translation += spark.velocity * time.delta_secs();
        spark.velocity *= 0.88;

        trans.scale *= 0.95;

        if spark.timer.is_finished() {
            budget.remove(1);
            commands.entity(ent).despawn();
        }
    }
}

// ===============================================================
//  THRUSTER (persistent effect attached to ships)
// ===============================================================

#[derive(Component)]
pub struct Thruster {
    pub offset: Vec3,
    pub base_scale: Vec3,
}

#[derive(Component)]
struct ThrusterVisual;

fn setup_thruster_visuals(
    mut commands: Commands,
    q_thrusters: Query<(Entity, &Thruster), Without<ThrusterVisual>>,
    vfx_res: Option<Res<VfxResources>>,
) {
    let Some(vfx_res) = vfx_res else { return; };

    for (entity, thruster) in q_thrusters.iter() {
        commands.entity(entity)
            .insert((
                Mesh3d(vfx_res.cylinder_mesh.clone()),
                MeshMaterial3d(vfx_res.thruster_material.clone()),
                ThrusterVisual,
            ));
    }
}

fn thruster_system(
    // For now, thrusters are static. In the future, we can add dynamic scaling based on velocity
    // by storing the parent entity reference or using a marker component.
) {
    // TODO: Add dynamic thruster scaling based on ship velocity
    // Currently thrusters are just static visual effects attached to ships
}

// ===============================================================
//  LIGHT FLICKER (for dynamic lighting effects)
// ===============================================================

#[derive(Component)]
pub struct LightFlicker {
    pub timer: Timer,
    pub base_intensity: f32,
    pub flicker_amount: f32,
}

fn light_flicker_system(
    mut q: Query<(&mut PointLight, &mut LightFlicker)>,
    time: Res<Time>,
) {
    let mut rng = rand::rng();
    for (mut light, mut flicker) in q.iter_mut() {
        flicker.timer.tick(time.delta());

        let random_offset = (rng.random::<f32>() - 0.5) * flicker.flicker_amount;
        light.intensity = flicker.base_intensity + random_offset;
    }
}

// ===============================================================
//  BILLBOARD (make quads face camera)
// ===============================================================

#[derive(Component)]
pub struct Billboard;

fn billboard_system(
    mut q_billboards: Query<&mut Transform, (With<Billboard>, Without<crate::entities::camera::MainCamera>)>,
    q_camera: Query<&Transform, With<crate::entities::camera::MainCamera>>,
) {
    let Ok(camera_trans) = q_camera.single() else {
        return;
    };

    for mut trans in q_billboards.iter_mut() {
        let direction = camera_trans.translation - trans.translation;
        let normalized_dir = direction.normalize_or_zero();
        if normalized_dir.length_squared() > 0.0 {
            trans.rotation = Quat::from_rotation_arc(Vec3::NEG_Z, normalized_dir);
        }
    }
}
