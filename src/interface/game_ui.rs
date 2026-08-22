use crate::prelude::*;

// Create plugin.
pub struct GameUiPlugin;

impl Plugin for GameUiPlugin {
    fn build(&self, app: &mut App) {
        app
        .add_systems(
            Startup,
            initialize_game_ui
        )
        .add_systems(
            OnEnter(GameState::InGame),
            start_game_ui
        )
        .add_systems(
            Update,
            (
                game_ui_click,
                icon_bar_click,
                // Relabels the bar whenever the menu changes.
                update_game_ui
                .run_if(bevy::ecs::schedule::common_conditions::resource_changed::<MenuState>),
            ).run_if(in_state(GameState::InGame))
        )
        // .add_startup_system(initialize_game_ui)
        // .add_system_set(
        //     SystemSet::on_enter(GameState::InGame)
        //         .with_system(start_game_ui),
        // )
        // // .add_startup_system(start_game_ui)
        // .add_system_set(
        //     SystemSet::on_update(GameState::InGame)
        //         .with_system(game_ui_click),
        // )
        ;
    }
}

pub fn initialize_game_ui(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            left: Val::Px(0.0),
            bottom: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Px(32.0),
            ..Default::default()
        },
        BackgroundColor(Color::srgba(0.65, 0.65, 0.65, 0.65)),
    ))
    .with_children(|parent| {
        // Add Icon
        for i in 0..ICON_ACTIONS.len() {
            parent.spawn((
                Button,
                ImageNode::new(asset_server.load(format!("i-{}.png",i))),
                Node {
                    position_type: PositionType::Absolute,
                    left: Val::Px(32.0 * i as f32),
                    top: Val::Px(0.0),
                    width: Val::Px(32.0),
                    height: Val::Px(32.0),
                    ..default()
                },
                IconSlot(i),
            ));
        }
    });
}

/// Which icon in the bottom bar this is. Order is fixed by the assets:
/// i-0 question mark, i-1 axe, i-2 wand, i-3 curved arrow, i-4 leaf, i-5 boots, i-6 save disk.
#[derive(Component)]
pub struct IconSlot(pub usize);

/// What each icon selects. `None` is a drawn placeholder that does nothing when clicked:
/// the question mark and the save disk have no implementation behind them.
const ICON_ACTIONS: [Option<SelectableType>; 7] = [
    None,                               // i-0 question mark
    Some(SelectableType::Choppable),    // i-1 axe
    Some(SelectableType::Zoning),       // i-2 wand
    Some(SelectableType::Unzoning),     // i-3 curved arrow
    Some(SelectableType::Foragable),    // i-4 leaf
    Some(SelectableType::Carryable),    // i-5 boots
    None,                               // i-6 save disk
];

/// Tint multiplied into each icon image. The icon art is opaque, so the tint has to be on
/// the image itself; a node background would sit behind it and never show.
const ICON_NORMAL: Color = Color::WHITE;
const ICON_HOVERED: Color = Color::srgb(0.70, 0.70, 0.70);
const ICON_PRESSED: Color = Color::srgb(0.40, 0.85, 0.40);

/// Sets the selection mode for the icon bar and owns the icons' tint.
/// `button_system` is gated on `GameState::MainMenu`, so it never sees these.
pub fn icon_bar_click(
    mut icons: Query<(&Interaction, &IconSlot, &mut ImageNode), Changed<Interaction>>,
    mut dragging: ResMut<Dragging>,
) {
    for (interaction, slot, mut image) in icons.iter_mut() {
        image.color = match *interaction {
            Interaction::Pressed => ICON_PRESSED,
            Interaction::Hovered => ICON_HOVERED,
            Interaction::None => ICON_NORMAL,
        };
        if *interaction != Interaction::Pressed {
            continue;
        }
        if let Some(Some(action)) = ICON_ACTIONS.get(slot.0) {
            dragging.looking_for = *action;
        }
    }
}

/// Which slot along the bar a button occupies. A slot's screen position is fixed; only its
/// label and visibility change, which is what `game_ui_click`'s `(cursor.x - 100) / 100`
/// index maths relies on.
#[derive(Component)]
pub struct ButtonSlot(pub usize);

/// Label sets per menu. Index order matches `MenuStates::to_index()`:
/// Home 0, Tasks 1, Farm 2, Zone 3, Build 4.
const MENU_LABELS: [&[&str]; 5] = [
    &["TASKS", "FARM", "BUILD", "ZONE"],
    &["BACK", "CLEAR", "CHOP", "FORAGE", "CARRY", "HUNT", "MINE"],
    &["BACK", "NOTHING", "CABBAGE", "PINE", "OAK", "CEDAR"],
    &["BACK", "NOTHING", "FISHING", "STORAGE", "MEETING", "AVOID"],
    &["BACK", "NOTHING", "WALL", "BED", "TABLE", "CHAIR"],
];

/// The widest menu decides how many button entities exist.
const BUTTON_SLOTS: usize = 7;

fn menu_labels(state: &MenuStates) -> &'static [&'static str] {
    // An out-of-range index falls back to Home, so this never needs to write to MenuState.
    MENU_LABELS.get(state.to_index()).copied().unwrap_or(MENU_LABELS[0])
}

/// Spawns the button bar exactly once. Buttons are never despawned, so their `Interaction`
/// state survives menu switches.
pub fn start_game_ui(
    mut commands: Commands,
    font: Res<MyFont>,
    menu_state: Res<MenuState>,
    existing: Query<Entity, With<InGameButton>>,
) {
    if !existing.is_empty() {
        return;
    }
    let labels = menu_labels(&menu_state.state);
    for i in 0..BUTTON_SLOTS {
        let label = labels.get(i).copied().unwrap_or("");
        let visibility = if i < labels.len() {
            Visibility::Inherited
        } else {
            Visibility::Hidden
        };
        commands.spawn((
            Button,
            Node {
                position_type: PositionType::Absolute,
                left: Val::Px(100.0 + 100.0 * i as f32),
                bottom: Val::Px(30.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                width: Val::Px(84.0),
                height: Val::Px(64.0),
                ..default()
            },
            BackgroundColor(Color::srgba(0.65, 0.65, 0.85, 0.65)),
            InGameButton,
            ButtonSlot(i),
            visibility,
        )).with_children(|parent| {
            parent.spawn((
                Text::new(label),
                TextFont { font: font.0.clone().into(), font_size: FontSize::Px(18.0), ..default() },
                TextColor(Color::WHITE),
                TextLayout::justify(Justify::Center),
            ));
        })
        ;
    }
}

/// Relabels the buttons for the current menu. Slots past the end of that menu are hidden.
pub fn update_game_ui(
    menu_state: Res<MenuState>,
    mut buttons: Query<(&ButtonSlot, &mut Visibility, &Children), With<InGameButton>>,
    mut texts: Query<&mut Text>,
) {
    let labels = menu_labels(&menu_state.state);
    for (slot, mut visibility, children) in buttons.iter_mut() {
        match labels.get(slot.0) {
            Some(label) => {
                if *visibility != Visibility::Inherited {
                    *visibility = Visibility::Inherited;
                }
                if let Some(child) = children.first() {
                    if let Ok(mut text) = texts.get_mut(*child) {
                        let want = label.to_string();
                        if **text != want {
                            **text = want;
                        }
                    }
                }
            }
            None => {
                if *visibility != Visibility::Hidden {
                    *visibility = Visibility::Hidden;
                }
            }
        }
    }
}

pub fn game_ui_click(
    mouse_button_input: Res<ButtonInput<MouseButton>>,
    mut windows: Query<&mut Window>,
    mut menu_state: ResMut<MenuState>,
    mut dragging: ResMut<Dragging>,
) {
    if mouse_button_input.just_pressed(MouseButton::Left) {
        let window = windows.single_mut().unwrap();
        let wc = window.cursor_position();
        if let Some(wc) = wc {
            let y = window.height() - wc.y;
            if y > 30.0 && y < 92.0 {
                let button_index = (wc.x as i32 - 100) / 100;
                match menu_state.state {
                    MenuStates::Home => {
                        match button_index {
                            0 => { menu_state.state = MenuStates::Tasks },
                            1 => { menu_state.state = MenuStates::Farm },
                            2 => { menu_state.state = MenuStates::Build },
                            3 => { menu_state.state = MenuStates::Zone },
                            _ => { },
                        }
                    }
                    MenuStates::Tasks => { // chop, forage, carry, hunt, mine
                        match button_index {
                            0 => {
                                dragging.looking_for = SelectableType::Nothing;
                                menu_state.state = MenuStates::Home;
                            },
                            1 => {
                                dragging.looking_for = SelectableType::Unselecting;
                            },
                            2 => {
                                dragging.looking_for = SelectableType::Choppable;
                            },
                            3 => {
                                dragging.looking_for = SelectableType::Foragable;
                            },
                            4 => {
                                dragging.looking_for = SelectableType::Carryable;
                            },
                            5 => {
                                dragging.looking_for = SelectableType::Huntable;
                            },
                            6 => {
                                dragging.looking_for = SelectableType::Mineable;
                            },
                            _ => { },
                        }
                    }
                    MenuStates::Farm => {
                        match button_index {
                            0 => {
                                dragging.looking_for = SelectableType::Nothing;
                                menu_state.state = MenuStates::Home;
                            },
                            1 => {
                                dragging.looking_for = SelectableType::Unzoning;
                            },
                            2 => {
                                dragging.looking_for = SelectableType::Zoning;
                                dragging.zone_type = ZoneType::Farm;
                                dragging.item_type = ItemType::Cabbage;
                            },
                            3 => {
                                dragging.looking_for = SelectableType::Zoning;
                                dragging.zone_type = ZoneType::Farm;
                                dragging.item_type = ItemType::PineTree;
                            },
                            4 => {
                                dragging.looking_for = SelectableType::Zoning;
                                dragging.zone_type = ZoneType::Farm;
                                dragging.item_type = ItemType::OakTree;
                            },
                            5 => {
                                dragging.looking_for = SelectableType::Zoning;
                                dragging.zone_type = ZoneType::Farm;
                                dragging.item_type = ItemType::CedarTree;
                            },
                            _ => { },
                        }
                    }
                    MenuStates::Build => {
                        match button_index {
                            1 => {
                                dragging.looking_for = SelectableType::Unzoning;
                            },
                            2 => {
                                dragging.looking_for = SelectableType::Zoning;
                                dragging.zone_type = ZoneType::Construction;
                                dragging.item_type = ItemType::WallWood;
                            },
                            _ => {
                                dragging.looking_for = SelectableType::Nothing;
                                menu_state.state = MenuStates::Home;
                            },
                        }
                    }
                    MenuStates::Zone => {
                        match button_index {
                            3 => {
                                dragging.looking_for = SelectableType::Zoning;
                                dragging.zone_type = ZoneType::Storage;
                            }
                            5 => {
                                dragging.looking_for = SelectableType::Zoning;
                                dragging.zone_type = ZoneType::Avoid;
                            },
                            _ => {
                                dragging.looking_for = SelectableType::Nothing;
                                menu_state.state = MenuStates::Home;
                            },
                        }
                    }
                }
                // The bar relabels itself: mutating menu_state above trips the
                // resource_changed condition on update_game_ui.
            }
        }
    }
}