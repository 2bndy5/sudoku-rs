use bevy::{
    platform::collections::HashMap,
    prelude::*,
    settings::{ReflectSettingsGroup, SettingsGroup},
};

/// Handles for every font asset loaded from `assets/fonts/`.
///
/// All handles are loaded eagerly at app startup so they are ready when
/// the game scene spawns.  Reference them by name to build a
/// [`TextFont`] with [`TextFont::with_font`].
///
/// The fields that are not yet wired to UI components are still kept alive
/// here to prevent the asset server from dropping the loaded font data.
#[derive(Resource)]
pub struct FontHandles {
    pub mapping: HashMap<&'static str, Handle<Font>>,
}

pub const NERD_FONT_KEY: &str = "nerd-fonts-symbols-only";
pub const MATERIAL_SYMBOLS_KEY: &str = "material-symbols-rounded";
pub const DEFAULT_FONT_KEY: &str = "geist";
pub const FONT_NAMES: [&str; 16] = [
    "caveat",
    "dancing-script",
    "fira-code",
    "frank-ruhl-libre",
    "fraunces",
    "geist",
    "kode-mono",
    MATERIAL_SYMBOLS_KEY,
    NERD_FONT_KEY,
    "open-sans",
    "piazzolla",
    "playpen-sans-hebrew",
    "roboto",
    "source-code-pro",
    "space-grotesk",
    "victor-mono",
];

pub struct FontsPlugin;

impl Plugin for FontsPlugin {
    fn build(&self, app: &mut App) {
        app.insert_resource(FontSetting::default())
            .add_systems(Startup, load_fonts);
    }
}

fn load_fonts(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    let mut font_mapping = HashMap::new();
    for font_name in FONT_NAMES.iter() {
        let font_path = if font_name.starts_with("nerd-font") {
            "fonts/NerdFontsSymbolsOnly/SymbolsNerdFont-Regular.ttf".to_string()
        } else {
            format!("fonts/{font_name}/{font_name}-latin-400-normal.ttf")
        };
        let font_handle = asset_server.load(font_path);
        font_mapping.insert(*font_name, font_handle);
    }
    commands.insert_resource(FontHandles {
        mapping: font_mapping,
    });
}

#[derive(Resource, SettingsGroup, Reflect)]
#[reflect(Resource, SettingsGroup, Default)]
pub struct FontSetting {
    pub selected: &'static str,
}

impl Default for FontSetting {
    fn default() -> Self {
        FontSetting {
            selected: DEFAULT_FONT_KEY,
        }
    }
}
