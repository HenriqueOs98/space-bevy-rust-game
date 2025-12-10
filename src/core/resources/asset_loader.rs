  use bevy::prelude::*;

  #[derive(Resource, Debug, Default)]
  pub struct SceneAssets {
      pub asteroid: Handle<Scene>,
      pub spaceship: Handle<Scene>,
    pub spaceship_speedster: Handle<Scene>,
    pub spaceship_defensive: Handle<Scene>,
    pub spaceship_enemy: Handle<Scene>,
      pub missiles: Handle<Scene>,
  }

  pub struct AssetLoaderPlugin;

  impl Plugin for AssetLoaderPlugin {
      fn build(&self, app: &mut App) {
          app.init_resource::<SceneAssets>()
              .add_systems(Startup, load_assets);
      }
  }

  fn load_assets(mut scene_assets: ResMut<SceneAssets>,
  asset_server: Res<AssetServer>) {
      *scene_assets = SceneAssets {
          asteroid: asset_server.load(

  GltfAssetLabel::Scene(0).from_asset("Asteroid.glb")
          ),
          spaceship: asset_server.load(

  GltfAssetLabel::Scene(0).from_asset("Spaceship.glb")
          ),
        spaceship_speedster: asset_server.load(GltfAssetLabel::Scene(0).from_asset("spaceship-speedster.glb")),
        spaceship_defensive: asset_server.load(GltfAssetLabel::Scene(0).from_asset("spaceship-defensive.glb")),
        spaceship_enemy: asset_server.load(GltfAssetLabel::Scene(0).from_asset("spaceship-enemie.glb")),
          missiles: asset_server.load(

  GltfAssetLabel::Scene(0).from_asset("Missiles.glb")
          ),
      }
  }