use bevy::prelude::*;
use super::prelude::*;

// Make Plugin
pub struct ButtonPlugin;

impl Plugin for ButtonPlugin {
    fn build(&self, app: &mut App) {
        app
        .add_systems(
            Update,
            button_system
            .run_if(in_state(GameState::MainMenu))
        )
        // .add_system_set(
        //     SystemSet::on_update(GameState::MainMenu)
        //         .with_system(button_system),
        // )
        ;
    }
}


const NORMAL_BUTTON: Color = Color::srgb(0.15, 0.15, 0.15);
const HOVERED_BUTTON: Color = Color::srgb(0.25, 0.25, 0.25);
const PRESSED_BUTTON: Color = Color::srgb(0.35, 0.75, 0.35);

// This is for main menu buttons.
fn button_system(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor, &Children),
        (Changed<Interaction>, With<Button>),
    >,
    mut text_query: Query<&mut Text>,
    mut nextstate: ResMut<NextState<GameState>>,
) {
    for (interaction, mut color, children) in &mut interaction_query {
        let (label, new_color) = match *interaction {
            Interaction::Pressed => ("Press", PRESSED_BUTTON),
            Interaction::Hovered => ("Hover", HOVERED_BUTTON),
            Interaction::None => ("Button", NORMAL_BUTTON),
        };
        *color = new_color.into();
        if *interaction == Interaction::Pressed {
            nextstate.set(GameState::InGame);
        }
        // Not every button has a label child. The icon bar buttons have none, and
        // indexing children[0] here would panic on any such button.
        if let Some(mut text) = children.first().and_then(|child| text_query.get_mut(*child).ok()) {
            **text = label.to_string();
        }
    }
}