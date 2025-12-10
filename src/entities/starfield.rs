use bevy::prelude::*;
use rand::prelude::*;

use crate::entities::spaceship::Spaceship;

const STAR_COUNT: usize = 1000;
const STAR_FIELD_SIZE: f32 = 200.0;
const STAR_Y_LEVEL: f32 = -30.0; // Below the gameplay plane

#[derive(Component)]
pub struct Star;

pub struct StarfieldPlugin;

impl Plugin for StarfieldPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_starfield)
           .add_systems(Update, update_starfield);
    }
}

fn spawn_starfield(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let mut rng = rand::rng();
    
    let mesh = meshes.add(Sphere::new(0.3).mesh().ico(0).unwrap());
    let material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::new(1.0, 1.0, 1.0, 1.0),
        unlit: true,
        ..default()
    });

    for _ in 0..STAR_COUNT {
        let x = rng.random_range(-STAR_FIELD_SIZE..STAR_FIELD_SIZE);
        let z = rng.random_range(-STAR_FIELD_SIZE..STAR_FIELD_SIZE);
        
        commands.spawn((
            Mesh3d(mesh.clone()),
            MeshMaterial3d(material.clone()),
            Transform::from_xyz(x, STAR_Y_LEVEL, z),
            Star,
        ));
    }
}

fn update_starfield(
    mut star_query: Query<&mut Transform, With<Star>>,
    player_query: Query<&Transform, (With<Spaceship>, Without<Star>)>,
) {
    let Some(player_transform) = player_query.iter().next() else {
        return;
    };

    let player_pos = player_transform.translation;
    let half_size = STAR_FIELD_SIZE / 2.0;

    for mut star_transform in star_query.iter_mut() {
        let mut pos = star_transform.translation;

        // Wrap around player
        if pos.x < player_pos.x - half_size {
            pos.x += STAR_FIELD_SIZE;
        } else if pos.x > player_pos.x + half_size {
            pos.x -= STAR_FIELD_SIZE;
        }

        if pos.z < player_pos.z - half_size {
            pos.z += STAR_FIELD_SIZE;
        } else if pos.z > player_pos.z + half_size {
            pos.z -= STAR_FIELD_SIZE;
        }

        star_transform.translation = pos;
    }
}
