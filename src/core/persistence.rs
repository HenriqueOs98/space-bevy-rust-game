use bevy::prelude::*;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::fs;
use std::path::PathBuf;

use crate::components::upgrades::UpgradeType;

const SAVE_FILE_NAME: &str = "save_data.json";

#[derive(Resource, Debug, Clone, Serialize, Deserialize)]
pub struct PersistentData {
    pub credits: u32,
    pub unlocked_upgrades: HashMap<UpgradeType, u32>, // UpgradeType -> Level
}

impl Default for PersistentData {
    fn default() -> Self {
        Self {
            credits: 0,
            unlocked_upgrades: HashMap::new(),
        }
    }
}

pub struct PersistencePlugin;

impl Plugin for PersistencePlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(load_data())
            .add_systems(Update, save_data_on_change);
    }
}

fn get_save_path() -> PathBuf {
    // Save to local directory for simplicity in this project
    PathBuf::from(SAVE_FILE_NAME)
}

fn load_data() -> PersistentData {
    let path = get_save_path();
    if path.exists() {
        match fs::read_to_string(&path) {
            Ok(content) => match serde_json::from_str(&content) {
                Ok(data) => {
                    info!("Loaded save data from {:?}", path);
                    return data;
                }
                Err(e) => error!("Failed to parse save data: {}", e),
            },
            Err(e) => error!("Failed to read save file: {}", e),
        }
    }
    
    info!("No save file found, creating new data.");
    PersistentData::default()
}

fn save_data_on_change(
    data: Res<PersistentData>,
    mut _last_saved_credits: Local<u32>,
    // We could track other changes too, but credits is the main volatile one
) {
    if data.is_changed() {
        // Simple debounce/check to avoid saving every frame if nothing changed
        // Bevy's is_changed() is true if the resource was mutated this frame
        
        let path = get_save_path();
        match serde_json::to_string_pretty(&*data) {
            Ok(content) => {
                if let Err(e) = fs::write(&path, content) {
                    error!("Failed to write save file: {}", e);
                } else {
                    // info!("Saved data to {:?}", path);
                }
            }
            Err(e) => error!("Failed to serialize save data: {}", e),
        }
    }
}

pub fn save_data_explicit(data: &PersistentData) {
    let path = get_save_path();
    match serde_json::to_string_pretty(data) {
        Ok(content) => {
            if let Err(e) = fs::write(&path, content) {
                error!("Failed to write save file: {}", e);
            } else {
                info!("Saved data to {:?}", path);
            }
        }
        Err(e) => error!("Failed to serialize save data: {}", e),
    }
}
