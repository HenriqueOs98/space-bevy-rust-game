mod components;
mod core;
mod debug;
mod entities;
mod systems;

use bevy::prelude::*;

use components::{lives::DeathStats, score::Score};
use core::resources::asset_loader::AssetLoaderPlugin;
use core::resources::schedule::SchedulePlugin;
use core::restart::RestartPlugin;
use core::state::StatePlugin;
use debug::DebugPlugin;
use entities::asteroids::AsteroidPlugin;
use entities::camera::CameraPlugin;
use entities::enemy::EnemyPlugin;
use entities::spaceship::SpaceshipPlugin;
use core::persistence::PersistencePlugin;
use entities::ui::{
    game_over::GameOverPlugin, hud::HudPlugin, main_menu::MainMenuPlugin,
};
use entities::ui::shop::ShopPlugin;
use entities::ui::settings::SettingsPlugin;
use systems::lifecycle::despawn::DespawnPlugin;
use systems::physics::collision::CollisionDetectionPlugin;
use systems::physics::movement::MovementPlugin;
use systems::scoring::ScoringPlugin;
// use systems::screen_wrap::ScreenWrapPlugin;
use systems::upgrade_selection::UpgradeSelectionPlugin;
use systems::xp::XpPlugin;

fn main() {
    App::new()
        .insert_resource(ClearColor(Color::srgb(0.1, 0.0, 0.15)))
        .insert_resource(AmbientLight {
            color: Color::default(),
            brightness: 750.0,
            ..Default::default()
        })
        .init_resource::<Score>()
        .init_resource::<DeathStats>()
        .init_resource::<components::ship::SelectedShip>()
        .add_plugins(DefaultPlugins)
        .add_plugins((
            // Core
            AssetLoaderPlugin,
            SchedulePlugin,
            StatePlugin,
            RestartPlugin,
            PersistencePlugin,
            // Entities
            SpaceshipPlugin,
            AsteroidPlugin,
            EnemyPlugin,
            entities::powerup::PowerupPlugin,
            entities::starfield::StarfieldPlugin,
            CameraPlugin,
        ))
        .add_plugins((
            // Systems
            MovementPlugin,
            CollisionDetectionPlugin,
            DespawnPlugin,
            ScoringPlugin,
            // ScreenWrapPlugin, // Disabled for infinite world
            XpPlugin,
            systems::visuals::vfx::VfxPlugin,
            systems::projectiles::ProjectilePlugin,
            UpgradeSelectionPlugin,
        ))
        .add_plugins((
            // UI
            HudPlugin,
            GameOverPlugin,
            MainMenuPlugin,
            ShopPlugin,
            SettingsPlugin,
            entities::ui::ship_selection::ShipSelectionPlugin,
            entities::ui::pause_menu::PauseMenuPlugin,
            // Debug
            DebugPlugin,
        ))
        .run();
}
