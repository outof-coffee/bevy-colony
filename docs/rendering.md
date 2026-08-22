# Rendering

Sprites, the texture atlas, the manual z-layer convention, the camera, and
the UI text stack.

## Texture atlas

`load_sprites` (`PreStartup`, `src/initializations/load.rs:3-12`) loads
`assets/AllSprites.png` and builds one `TextureAtlasLayout` over it:

```
TextureAtlasLayout::from_grid(UVec2::new(32, 32), 64, 95, None, None)
```

A 64-column by 95-row grid of 32x32px cells, no padding or offset. Both the
image handle and the layout handle are stored together in the `SpriteSheet`
resource (`src/resources.rs:9-13`; see
[Resources: SpriteSheet](resources.md#spritesheet)).

Every sprite-bearing enum (`TileType`, `ItemType`, `ActorType`, `StrikeType`)
implements the same pair of methods:

- `sprite_row_and_col(&self) -> (usize, usize)` - a hardcoded `(row, col)`
  match arm per variant (e.g. `TileType::Grass => (0, 0)`,
  `src/components.rs:151`; `ActorType::Dwarf => (59, 13)`,
  `src/components.rs:101`; `ItemType::Cabbage => (94, 32)`,
  `src/objects.rs:240`).
- `sprite_index(&self) -> usize` - `row * 64 + col`, i.e. the flat index
  into the 64-wide grid that `TextureAtlas { layout, index }` expects.

Every sprite spawn in the codebase follows the same pattern:

```
Sprite::from_atlas_image(
    sprite_sheet.image.clone(),
    TextureAtlas { layout: sprite_sheet.layout.clone(), index: <variant>.sprite_index() },
)
```

Several `ItemType` variants intentionally share one atlas cell as a
placeholder - e.g. `Aloe`, `Azalea`, `Bush`, `CactusRound`, `CactusUp`,
`ThornBush`, `FlowerBush`, `Vine`, `Weed` all resolve to `(67, 57)`
(`src/objects.rs:237-250`), and the three log types (`CedarLog`, `PineLog`,
`OakLog`) all resolve to `(94, 30)` (`src/objects.rs:176-178`).

## Z-layers

`Position.z` (`src/components.rs:7-11`) is always `0` at every spawn site in
the codebase; it plays no role in the layering seen on screen. Visual
stacking instead comes from `Position::to_transform_layer(layer)`
(`src/components.rs:20-26`), which produces a `Transform` at
`(x * TILE_SIZE, y * TILE_SIZE, position.z as f32 + layer)` - i.e. `layer`
*is* the effective z, since `position.z` is always `0`. The actual `layer`
values used throughout the codebase, low to high:

| z | What | Where |
|---|---|---|
| `0` (via `to_transform()`) | Map tiles | `spawn_tile`, `src/initializations/map.rs:79` |
| `0.5` | Starting/grown plants and objects; zone-grown plants and buildings | `src/initializations/startup.rs:83`, `118`; `src/task_system/plant.rs:77`, `102` |
| `1.0` | Units (colonists, animals, generated monsters) and the monster-generator cave sprite | `src/unitgenerator_system.rs:24`; `src/initializations/startup.rs:54` |
| `1.1` | Melee strike visual effect, positioned at the target's tile | `src/combat_system/melee.rs:23` |
| `2.0` | Dropped `Logs` (from chopping) and `Food` (from foraging) | `src/task_system/chop.rs:68`; `src/task_system/forage.rs:79` |

A separate set of `Transform::from_xyz` calls position child entities at a
fixed local offset from their parent (bevy applies these on top of the
parent's transform, since these are spawned as children via `add_children`):
the `HighlightBox` drag-select overlay at parent z `+0.1`
(`src/interface/click.rs:120`), the `WorkMarker` "X" label at local
`(10.0, 20.0, 100.0)` (`src/selection_systems.rs:64`, `261`), the unit
name-tag `Text2d` at local `(0.0, 30.0, 100.0)`
(`src/names_system.rs:19`), and the `ZoneMarker` overlay at local
`(0.0, 0.0, 300.0)` (`src/selection_systems.rs:177`).

## Camera

`setup_camera` (`Startup`, `src/main.rs:108-113`) spawns a `Camera2d` with
`Msaa::Off` and an initial `Transform` translation of
`(TILE_SIZE * 19.0, TILE_SIZE * 11.0, 0.0)` = `(608.0, 352.0, 0.0)`. The map
itself spans `MAP_WIDTH * TILE_SIZE` by `MAP_LENGTH * TILE_SIZE` =
`(1856.0, 960.0)` world units (`src/constants.rs:3-4`, `9`).

Camera panning (`keyboard_input`) and zoom (`scrollwheel_input`, clamping
`OrthographicProjection.scale` to `[0.5, 1.5]`) are covered in
[Interface: keyboard and scroll input](interface.md#keyboard-and-scroll-input).

## UI text stack

Two different text mechanisms are used, depending on whether the text is
anchored to the world or to the screen:

- **World-space labels** use `Text2d`, a normal entity with a `Position` +
  `Transform` (or a child of one): the `WorkMarker` "X" over a selected
  target (`src/selection_systems.rs:58-65`, `255-262`), the floating unit
  name tag spawned by `names_system` (`src/names_system.rs:12-23`, which
  loads `fonts/FiraSans-Medium.ttf` directly through the asset server rather
  than the shared `MyFont` resource), and the rotating status text
  `status_display_system` writes into that same name tag
  (`src/statusdisplay_system.rs`).
- **Screen-space UI** uses Bevy UI `Node`/`Text` components, anchored with
  `PositionType::Absolute` and `Val::Px`/`Val::Percent`: the bottom button
  bar and icon bar (`src/interface/game_ui.rs`), the main menu screen
  (`src/interface/main_menu.rs`), and the info panel / hover text.

The info panel and hover text are built through a shared helper,
`text_line` (`src/text_system.rs:23-35`), which returns `impl Scene` for
`commands.spawn_scene(...)` using the `bsn!` scene-description macro. Both
callers - `info_panel_scene` (`src/interface/info_panel.rs:56-77`) and
`object_text_scene` (`src/text_system.rs:40-71`) - rebuild their entire
scene from scratch on every change rather than mutating existing text
entities in place; see
[Interface: info panel and hover text](interface.md#info-panel-and-hover-text)
for the full read/write flow and the resources that drive it.

The `MyFont` resource (`fonts/Helvetica.ttf`, loaded by `load_font`,
`src/initializations/load.rs:14-19`) is the font used by the info panel,
hover text, main menu, the bottom button bar labels, and the
`select_*`/`create_marker` work-target labels; see
[Resources: MyFont](resources.md#myfont) for the full list of readers.

## See also

- [Components](components.md) for the sprite-bearing enums and their `sprite_row_and_col()` tables.
- [Resources](resources.md) for `SpriteSheet` and `MyFont`.
- [Interface](interface.md) for the UI systems that consume this text stack.
