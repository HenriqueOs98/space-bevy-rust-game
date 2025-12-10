use bevy::prelude::*;

use crate::{
    components::{lives::Lives, score::Score},
    core::state::GameState,
};

pub struct RestartPlugin;

impl Plugin for RestartPlugin {
    fn build(&self, app: &mut App) {
        app.add_systems(Update, handle_restart_input);
    }
}

fn handle_restart_input(
    keyboard_input: Res<ButtonInput<KeyCode>>,
    state: Res<State<GameState>>,
    mut next_state: ResMut<NextState<GameState>>,
    mut score: ResMut<Score>,
    mut lives: ResMut<Lives>,
) {
    if *state.get() == GameState::GameOver && keyboard_input.just_pressed(KeyCode::Space) {
        // Reset game state
        score.value = 0;
        lives.count = 3;

        info!("Restarting game...");
        next_state.set(GameState::InGame);
    }
}
