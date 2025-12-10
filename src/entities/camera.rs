use bevy::prelude::*;

const CAMERA_DISTANCE: f32 = 80.0;
const CAMERA_FOLLOW_SPEED: f32 = 15.0; // Fast follow to keep up with spaceship
const CAMERA_SNAP_DISTANCE: f32 = 100.0; // Only snap if extremely far (prevents normal gameplay snapping)

#[derive(Component, Debug)]
pub struct MainCamera;

pub struct CameraPlugin;

impl Plugin for CameraPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, spawn_camera)
           .add_systems(Update, camera_follow.in_set(crate::core::resources::schedule::InGameSet::EntityUpdates));
    }
}

fn spawn_camera(mut commands: Commands) {
    commands.spawn((
        Camera3d::default(),
        Transform::from_xyz(0.0, CAMERA_DISTANCE, 0.0)
            .looking_at(Vec3::ZERO, Vec3::Z),
        MainCamera,
    ));
}

fn camera_follow(
    mut camera_query: Query<&mut Transform, (With<MainCamera>, Without<crate::entities::spaceship::Spaceship>)>,
    player_query: Query<&Transform, With<crate::entities::spaceship::Spaceship>>,
    time: Res<Time>,
) {
    let Some(player_transform) = player_query.iter().next() else {
        return;
    };

    let Some(mut camera_transform) = camera_query.iter_mut().next() else {
        return;
    };

    let target_translation = Vec3::new(
        player_transform.translation.x,
        CAMERA_DISTANCE,
        player_transform.translation.z,
    );

    // Check horizontal distance (ignore Y axis)
    let camera_pos_2d = Vec2::new(camera_transform.translation.x, camera_transform.translation.z);
    let target_pos_2d = Vec2::new(target_translation.x, target_translation.z);
    let distance = camera_pos_2d.distance(target_pos_2d);

    // If camera is too far behind, snap to position instead of lerping
    if distance > CAMERA_SNAP_DISTANCE {
        camera_transform.translation = target_translation;
    } else {
        // Smooth follow with increased speed
        camera_transform.translation = camera_transform.translation.lerp(
            target_translation,
            CAMERA_FOLLOW_SPEED * time.delta_secs()
        );
    }
}