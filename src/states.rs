//! Game states and run lifecycle markers.

use bevy::prelude::*;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum GameState {
    /// first frame: assets load in Startup, then we transition to Menu/Playing
    #[default]
    Boot,
    Menu,
    Settings,
    Shop,
    Playing,
    Paused,
    Upgrade,
    Results,
    Achievements,
    History,
    Village,
    Minecart,
    Quests,
    Bestiary,
}

#[derive(Resource, Default, Clone, Copy, PartialEq)]
pub enum ResultsKind {
    #[default]
    Defeat,
    Victory,
}

/// Marks every entity spawned for the current run (floor + player + fx).
#[derive(Component)]
pub struct RunEntity;

/// Marks entities belonging to the current floor (despawned on floor change).
#[derive(Component)]
pub struct FloorEntity;

/// UI root markers, one per screen.
#[derive(Component)]
pub struct MenuRoot;
#[derive(Component)]
pub struct SettingsRoot;
#[derive(Component)]
pub struct ShopRoot;
#[derive(Component)]
pub struct PauseRoot;
#[derive(Component)]
pub struct ResultsRoot;
#[derive(Component)]
pub struct UpgradeRoot;
#[derive(Component)]
pub struct HudRoot;
#[derive(Component)]
pub struct AchievementsRoot;
#[derive(Component)]
pub struct HistoryRoot;
#[derive(Component)]
pub struct VillageRoot;
#[derive(Component)]
pub struct MineRoot;
#[derive(Component)]
pub struct CodexRoot;

/// Despawn all entities with marker `T` (recursive by default in Bevy 0.16).
pub fn despawn_with<T: Component>(mut commands: Commands, q: Query<Entity, With<T>>) {
    for e in &q {
        commands.entity(e).despawn();
    }
}
