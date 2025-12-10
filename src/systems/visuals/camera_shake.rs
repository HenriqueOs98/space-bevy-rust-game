use bevy::prelude::*;
use rand::prelude::*;

use crate::entities::camera::MainCamera;

#[derive(Resource, Default)]
pub struct CameraShake {
    pub intensity: f32,
    pub trauma: f32, // 0.0 to 1.0
}

impl CameraShake {
    pub fn add_trauma(&mut self, amount: f32) {
        self.trauma = (self.trauma + amount).clamp(0.0, 1.0);
    }
}

pub struct CameraShakePlugin;

impl Plugin for CameraShakePlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<CameraShake>()
           .add_systems(Update, update_camera_shake);
    }
}

fn update_camera_shake(
    mut camera_query: Query<&mut Transform, With<MainCamera>>,
    mut shake: ResMut<CameraShake>,
    time: Res<Time>,
) {
    if shake.trauma > 0.0 {
        // Decrease trauma over time
        shake.trauma = (shake.trauma - time.delta_secs()).max(0.0);
        
        // Shake intensity is non-linear (square of trauma)
        let shake_amount = shake.trauma * shake.trauma * 2.0; // Max shake offset
        
        let mut rng = rand::rng();
        let offset_x = (rng.random::<f32>() * 2.0 - 1.0) * shake_amount;
        let offset_y = (rng.random::<f32>() * 2.0 - 1.0) * shake_amount;
        let offset_z = (rng.random::<f32>() * 2.0 - 1.0) * shake_amount;
        
        if let Some(mut transform) = camera_query.iter_mut().next() {
            transform.translation += Vec3::new(offset_x, offset_y, offset_z);
        }
    }
}
