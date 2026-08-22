use crate::prelude::*;

pub fn load_sprites(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut layouts: ResMut<Assets<TextureAtlasLayout>>,
) {
    let image = asset_server.load("AllSprites.png");
    let layout = TextureAtlasLayout::from_grid(UVec2::new(32, 32), 64, 95, None, None);
    let layout = layouts.add(layout);
    commands.insert_resource(SpriteSheet { image, layout });
}

pub fn load_font(
    asset_server: Res<AssetServer>,
    mut font_handle: ResMut<MyFont>,
) {
    *font_handle = MyFont(asset_server.load("fonts/Helvetica.ttf"));
}
pub fn load_sfx(
    // mut commands: Commands,
    // asset_server: Res<AssetServer>
) {
    // commands.spawn((
    //     AudioBundle {
    //         source: asset_server.load("RPG Sound Pack/battle/swing.wav"),
    //         settings: PlaybackSettings::ONCE.paused().with_volume(bevy::audio::Volume::new_relative(0.5)),
    //     },
    //     SoundEffect,
    // ));
}

#[derive(Component)]
pub struct SoundEffect;