use bevy::{
    app::{App, PluginGroup, Startup, Update},
    diagnostic::FrameTimeDiagnosticsPlugin,
    prelude::{ImagePlugin, IntoSystemConfigs, Resource},
    utils::default,
    window::{Window, WindowPlugin, WindowTheme},
    DefaultPlugins,
};
use camera::UserCamera;
use market::Market;
use player::Player;
use player_inventory_gui::PlayerInventoryGUI;
use ui::{FPSText, FishCounterText, KeybindingsText, MoneyText};
use water::Water;

mod camera;
mod market;
mod player;
mod player_inventory;
mod player_inventory_gui;
mod ui;
mod water;

pub const CHARACTER_SPEED: f32 = 1000.0;
pub const CAMERA_DECAY_RATE: f32 = 3.0;
pub const INTERACTION_AREA_RADIUS: f32 = 100.0;
pub const FISH_PRICE: usize = 15;

#[derive(Debug, Resource)]
pub struct PlayerGUIStatus {
    looking_inventory: bool,
}

pub fn start_game() {
    App::new()
        .add_plugins(
            DefaultPlugins
                .set(WindowPlugin {
                    primary_window: Some(Window {
                        title: "Fisher ~Tahinli".to_owned(),
                        // present_mode: PresentMode::Immediate, //Vsync off
                        window_theme: Some(WindowTheme::Dark),
                        ..default()
                    }),
                    ..default()
                })
                .set(ImagePlugin::default_nearest()),
        )
        .add_plugins(FrameTimeDiagnosticsPlugin)
        .add_systems(
            Startup,
            (
                FPSText::setup,
                UserCamera::setup,
                Water::setup,
                Market::setup,
                PlayerInventoryGUI::setup,
                Player::setup,
                FishCounterText::setup,
                MoneyText::setup,
                KeybindingsText::setup,
            ),
        )
        .add_systems(
            Update,
            (
                FPSText::update,
                UserCamera::update,
                PlayerInventoryGUI::toggle,
                Player::r#move.before(FishCounterText::update),
                Water::fishing,
                Market::sell.chain().before(MoneyText::update),
                FishCounterText::update,
                MoneyText::update,
            ),
        )
        .insert_resource(PlayerGUIStatus {
            looking_inventory: false,
        })
        .run();
}
