use bevy::prelude::*;

#[derive(Resource, Debug, Default)]
pub struct Score {
    pub value: u32,
}

impl Score {
    pub fn new() -> Self {
        Self { value: 0 }
    }

    pub fn add(&mut self, points: u32) {
        self.value += points;
    }
}
