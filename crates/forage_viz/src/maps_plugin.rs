//! Map catalog, loading, saving and "New empty", driven by [`MapRequest`]s.
//!
//! This plugin does all the file access. It replaces the map through
//! [`SimCommand::LoadMap`], so the simulation plugin stays the only writer of `Sim`.

use bevy::prelude::*;
use forage_core::Map;

use crate::config::{MapsConfig, SimulationConfig, WorldConfig};
use crate::maps::{self, MapEntry, MapSource};
use crate::simulation::{Sim, SimCommand};

/// A request from the panel.
#[derive(Message, Debug, Clone, PartialEq, Eq)]
pub enum MapRequest {
    /// Load the catalog entry at this index.
    Load(usize),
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

/// Outcome of the last request, shown under the map section.
#[derive(Resource, Debug, Clone, Default, PartialEq, Eq)]
pub struct MapStatus {
    /// Message to show, if any.
    pub message: Option<String>,
    /// Whether the message reports a failure.
    pub is_error: bool,
}

impl MapStatus {
    fn info(&mut self, message: impl Into<String>) {
        self.message = Some(message.into());
        self.is_error = false;
    }

    fn error(&mut self, message: impl ToString) {
        self.message = Some(message.to_string());
        self.is_error = true;
    }
}

/// Owns [`MapCatalog`] and [`MapStatus`], and handles [`MapRequest`]s.
///
/// Requires the `MapsConfig`, `SimulationConfig` and `WorldConfig` resources.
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
            .init_resource::<MapStatus>()
            .add_message::<MapRequest>()
            .add_systems(Update, handle_requests);
    }
}

fn handle_requests(
    mut requests: MessageReader<MapRequest>,
    mut catalog: ResMut<MapCatalog>,
    mut status: ResMut<MapStatus>,
    sim: Res<Sim>,
    maps_config: Res<MapsConfig>,
    world: Res<WorldConfig>,
    mut commands: MessageWriter<SimCommand>,
) {
    for request in requests.read() {
        match request {
            MapRequest::Load(index) => {
                let Some(entry) = catalog.entries.get(*index).cloned() else {
                    continue;
                };
                match entry.load().map_err(|e| e.to_string()).and_then(|map| {
                    check(&map, world.cell_size)?;
                    Ok(map)
                }) {
                    Ok(map) => {
                        commands.write(SimCommand::LoadMap(map));
                        catalog.selected = Some(*index);
                        status.message = None;
                    }
                    Err(error) => status.error(error),
                }
            }
            MapRequest::NewEmpty => {
                let empty = maps_config.empty;
                let map = Map::empty("Empty", empty.width, empty.height, empty.nest_radius);
                match check(&map, world.cell_size) {
                    Ok(()) => {
                        commands.write(SimCommand::LoadMap(map));
                        catalog.selected = None;
                        status.info("Empty map: add food and walls with the editor");
                    }
                    Err(error) => status.error(error),
                }
            }
            MapRequest::Save(name) => {
                let map = sim.edited_map(name.trim());
                match maps::save(&map, &maps_config.directory) {
                    Ok(path) => {
                        catalog.entries = maps::scan(&maps_config.directory);
                        catalog.selected = catalog
                            .entries
                            .iter()
                            .position(|e| e.source == MapSource::File(path.clone()));
                        status.info(format!("Saved {}", path.display()));
                    }
                    Err(error) => status.error(error),
                }
            }
            MapRequest::Refresh => {
                let loaded = catalog
                    .selected
                    .and_then(|i| catalog.entries.get(i))
                    .map(|e| e.source.clone());
                catalog.entries = maps::scan(&maps_config.directory);
                catalog.selected = loaded
                    .and_then(|source| catalog.entries.iter().position(|e| e.source == source));
                status.info(format!("{} maps found", catalog.entries.len()));
            }
        }
    }
}

/// Whether `map` can be simulated with this grid.
fn check(map: &Map, cell_size: f32) -> Result<(), String> {
    map.build(cell_size).map(|_| ()).map_err(|e| e.to_string())
}
