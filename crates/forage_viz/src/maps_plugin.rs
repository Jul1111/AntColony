//! Map catalog, loading, saving and "New empty", driven by [`MapRequest`]s.
//!
//! This plugin does all the file access. It replaces the map through
//! [`SimCommand::LoadMap`], so the simulation plugin stays the only writer of `Sim`.

use bevy::prelude::*;
use forage_core::Map;

use crate::config::{MapsConfig, RenderConfig, SimulationConfig, WorldConfig};
use crate::experiments::Experiments;
use crate::maps::{self, MapEntry, MapSource};
use crate::notify::Notification;
use crate::simulation::{Sim, SimCommand};

/// A request from the HUD.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub enum MapRequest {
    /// Load this entry of the catalog.
    Load(MapSource),
    /// Replay the experiment of this name.
    Replay(String),
    /// Start a map with no walls and no food.
    NewEmpty,
    /// Save the edited map under this name in the maps directory.
    Save(String),
    /// Scan the maps directory again.
    Refresh,
}

/// Maps that can be selected, and which one is loaded (`None` for an empty map).
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct MapCatalog {
    /// Bundled maps then files of the maps directory.
    pub entries: Vec<MapEntry>,
    /// Index of the loaded entry.
    pub selected: Option<usize>,
}

/// Owns [`MapCatalog`] and handles [`MapRequest`]s; outcomes are sent as [`Notification`]s.
///
/// Requires the `MapsConfig`, `SimulationConfig`, `WorldConfig` and `RenderConfig` resources.
pub struct MapsPlugin;

impl Plugin for MapsPlugin {
    fn build(&self, app: &mut App) {
        let world = app.world();
        let maps = world
            .get_resource::<MapsConfig>()
            .expect("MapsPlugin needs the MapsConfig resource");
        let initial = &world
            .get_resource::<SimulationConfig>()
            .expect("MapsPlugin needs the SimulationConfig resource")
            .map;
        let entries = maps::scan(&maps.directory);
        let selected = entries.iter().position(|entry| match &entry.source {
            MapSource::Bundled(name) => name == initial,
            MapSource::File(path) => path == std::path::Path::new(initial),
        });
        app.insert_resource(MapCatalog { entries, selected })
            .insert_resource(Experiments::bundled())
            .add_message::<Notification>()
            .add_message::<MapRequest>()
            .add_systems(Update, handle_requests);
    }
}

/// What a map must fit in.
#[derive(bevy::ecs::system::SystemParam)]
struct Limits<'w> {
    world: Res<'w, WorldConfig>,
    render: Res<'w, RenderConfig>,
}

impl Limits<'_> {
    /// Whether `map` can be drawn and simulated.
    fn check(&self, map: &Map) -> Result<(), String> {
        let cell_size = self.world.cell_size;
        maps::check_size(map, cell_size, &self.render).map_err(|e| e.to_string())?;
        map.build(cell_size).map(|_| ()).map_err(|e| e.to_string())
    }
}

/// Where maps come from.
#[derive(bevy::ecs::system::SystemParam)]
struct Sources<'w> {
    maps: Res<'w, MapsConfig>,
    experiments: Res<'w, Experiments>,
}

fn handle_requests(
    mut requests: MessageReader<MapRequest>,
    mut catalog: ResMut<MapCatalog>,
    mut notifications: MessageWriter<Notification>,
    sim: Res<Sim>,
    sources: Sources,
    limits: Limits,
    mut commands: MessageWriter<SimCommand>,
) {
    for request in requests.read() {
        match request {
            MapRequest::Load(source) => {
                let Some(index) = catalog.entries.iter().position(|e| e.source == *source) else {
                    continue;
                };
                let entry = catalog.entries[index].clone();
                match entry.load().map_err(|e| e.to_string()).and_then(|map| {
                    limits.check(&map)?;
                    Ok(map)
                }) {
                    Ok(map) => {
                        commands.write(SimCommand::LoadMap(map));
                        catalog.selected = Some(index);
                    }
                    Err(error) => {
                        notifications.write(Notification::error(error));
                    }
                }
            }
            MapRequest::Replay(name) => {
                if let Some(experiment) = sources.experiments.0.iter().find(|e| e.name == *name) {
                    commands.write(SimCommand::Replay(Box::new(experiment.clone())));
                    catalog.selected = None;
                }
            }
            MapRequest::NewEmpty => {
                let empty = sources.maps.empty;
                let map = Map::empty("Empty", empty.width, empty.height, empty.nest_radius);
                match limits.check(&map) {
                    Ok(()) => {
                        commands.write(SimCommand::LoadMap(map));
                        catalog.selected = None;
                        notifications.write(Notification::info(
                            "Empty map: add food and walls with the editor",
                        ));
                    }
                    Err(error) => {
                        notifications.write(Notification::error(error));
                    }
                }
            }
            MapRequest::Save(name) => {
                let map = sim.edited_map(name.trim());
                match maps::save(&map, &sources.maps.directory) {
                    Ok(path) => {
                        commands.write(SimCommand::MarkSaved(map.name));
                        catalog.entries = maps::scan(&sources.maps.directory);
                        catalog.selected = catalog
                            .entries
                            .iter()
                            .position(|e| e.source == MapSource::File(path.clone()));
                        notifications
                            .write(Notification::info(format!("Saved {}", path.display())));
                    }
                    Err(error) => {
                        notifications.write(Notification::error(error));
                    }
                }
            }
            MapRequest::Refresh => {
                let loaded = catalog
                    .selected
                    .and_then(|i| catalog.entries.get(i))
                    .map(|e| e.source.clone());
                catalog.entries = maps::scan(&sources.maps.directory);
                catalog.selected = loaded
                    .and_then(|source| catalog.entries.iter().position(|e| e.source == source));
                notifications.write(Notification::info(format!(
                    "{} maps found",
                    catalog.entries.len()
                )));
            }
        }
    }
}
