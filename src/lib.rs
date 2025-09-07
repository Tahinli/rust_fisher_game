use bevy::{
    app::{App, Startup, Update},
    DefaultPlugins,
};
use camera::{setup_camera, update_camera};
use player::Player;
use water::Water;

mod camera;
mod player;
mod water;

pub const CHARACTER_SPEED: f32 = 300.0;
pub const CAMERA_DECAY_RATE: f32 = 3.0;
pub const FISHING_AREA_RADIUS: f32 = 100.0;

pub fn start_game() {
    App::new()
        .add_plugins(DefaultPlugins)
        .add_systems(
            Startup,
            (setup_camera, Water::setup_water, Player::setup_player),
        )
        .add_systems(Update, (update_camera, Player::move_player, Water::fishing))
        .run();
}
