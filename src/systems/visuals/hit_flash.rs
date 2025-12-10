use bevy::prelude::*;

#[derive(Component)]
pub struct HitFlash {
    pub timer: Timer,
    pub original_material: Handle<StandardMaterial>,
}

#[derive(Resource)]
pub struct FlashMaterial(pub Handle<StandardMaterial>);

pub struct HitFlashPlugin;

impl Plugin for HitFlashPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Startup, setup_flash_material)
           .add_systems(Update, update_hit_flash);
    }
}

fn setup_flash_material(
    mut commands: Commands,
    mut materials: ResMut<Assets<StandardMaterial>>,
) {
    let material = materials.add(StandardMaterial {
        base_color: Color::WHITE,
        emissive: LinearRgba::new(1.0, 1.0, 1.0, 1.0),
        unlit: true,
        ..default()
    });
    commands.insert_resource(FlashMaterial(material));
}

fn update_hit_flash(
    mut commands: Commands,
    mut query: Query<(Entity, &mut HitFlash, &mut MeshMaterial3d<StandardMaterial>)>,
    time: Res<Time>,
) {
    for (entity, mut flash, mut material) in query.iter_mut() {
        flash.timer.tick(time.delta());
        
        if flash.timer.is_finished() {
            // Revert to original material
            material.0 = flash.original_material.clone();
            commands.entity(entity).remove::<HitFlash>();
        }
    }
}
