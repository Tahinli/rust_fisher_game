use bevy::prelude::*;

#[derive(Debug, Default, Component)]
pub struct PlayerInventory {
    pub money: usize,
    pub fish: usize,
}
