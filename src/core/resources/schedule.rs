use bevy::prelude::*;

#[derive(Debug, Hash, PartialEq, Eq, Clone, SystemSet)]
pub enum InGameSet {
    UserInput,
    CollisionDetection,
    EntityUpdates,
    DespawnEntities, // Despawn runs LAST so scoring can check dying entities
}

pub struct SchedulePlugin;

impl Plugin for SchedulePlugin {
    fn build(&self, app: &mut App) {
        app.configure_sets(
            Update,
            (
                InGameSet::UserInput,
                InGameSet::CollisionDetection,
                InGameSet::EntityUpdates,
                InGameSet::DespawnEntities,
            )
                .chain()
                .run_if(in_state(crate::core::state::GameState::InGame)),
        )
        .add_systems(
            Update,
            ApplyDeferred
                .after(InGameSet::EntityUpdates)
                .before(InGameSet::DespawnEntities),
        );
    }
}
