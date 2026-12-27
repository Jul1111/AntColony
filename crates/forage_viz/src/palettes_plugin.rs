//! The palettes that can be selected, and saving or deleting the user's own.
//!
//! This plugin does all the access to the `[theme] user_palettes` file.

use bevy::prelude::*;

use crate::config::{Palette, Theme};
use crate::notify::Notification;
use crate::palettes;
use crate::scene::ActivePalette;

/// A request from the palette editor.
#[derive(Message, Debug, Clone, PartialEq)]
pub enum PaletteRequest {
    /// Save this palette in the user's file and select it.
    Save(Box<Palette>),
    /// Delete the user palette with this name.
    Delete(String),
}

/// Every palette that can be selected.
#[derive(Resource, Debug, Clone, Default, PartialEq)]
pub struct PaletteLibrary {
    /// Palettes of the configuration, never modified.
    pub built_in: Vec<Palette>,
    /// Palettes of the user's file.
    pub user: Vec<Palette>,
}

impl PaletteLibrary {
    /// Built-in palettes, then the user's.
    pub fn iter(&self) -> impl Iterator<Item = &Palette> {
        self.built_in.iter().chain(&self.user)
    }

    /// The palette called `name`.
    pub fn find(&self, name: &str) -> Option<&Palette> {
        self.iter().find(|p| p.name == name)
    }

    /// The other version, by day or by night, of `palette`.
    pub fn pair(&self, palette: &Palette) -> Option<&Palette> {
        self.find(palette.pair.as_deref()?)
    }

    /// Whether `name` is one of the user's palettes.
    pub fn is_user(&self, name: &str) -> bool {
        self.user.iter().any(|p| p.name == name)
    }

    /// Replaces the user's palettes. One named like a built-in palette (written
    /// by hand in the file) could not be told apart, so it is left out.
    fn set_user(&mut self, palettes: Vec<Palette>) {
        self.user = palettes
            .into_iter()
            .filter(|p| !self.built_in.iter().any(|b| b.name == p.name))
            .collect();
    }
}

/// Owns [`PaletteLibrary`] and handles [`PaletteRequest`]s.
///
/// Requires the `Theme` and [`ActivePalette`] resources.
pub struct PalettesPlugin;

impl Plugin for PalettesPlugin {
    fn build(&self, app: &mut App) {
        app.init_resource::<PaletteLibrary>()
            .add_message::<PaletteRequest>()
            .add_message::<Notification>()
            .add_systems(Startup, load)
            .add_systems(Update, handle_requests);
    }
}

fn load(
    theme: Res<Theme>,
    mut library: ResMut<PaletteLibrary>,
    mut notifications: MessageWriter<Notification>,
) {
    library.built_in.clone_from(&theme.palettes);
    match palettes::load(&theme.user_palettes) {
        Ok(user) => library.set_user(user),
        Err(error) => {
            notifications.write(Notification::error(error));
        }
    }
}

fn handle_requests(
    mut requests: MessageReader<PaletteRequest>,
    theme: Res<Theme>,
    mut library: ResMut<PaletteLibrary>,
    mut active: ResMut<ActivePalette>,
    mut notifications: MessageWriter<Notification>,
) {
    let path = &theme.user_palettes;
    for request in requests.read() {
        let outcome = match request {
            PaletteRequest::Save(palette) => {
                palettes::save(path, (**palette).clone(), &library.built_in).map(|user| {
                    library.set_user(user);
                    active.palette = (**palette).clone();
                    format!("Palette saved: {}", palette.name)
                })
            }
            PaletteRequest::Delete(name) => palettes::delete(path, name).map(|user| {
                library.set_user(user);
                format!("Palette deleted: {name}")
            }),
        };
        notifications.write(match outcome {
            Ok(text) => Notification::info(text),
            Err(error) => Notification::error(error),
        });
    }
}
