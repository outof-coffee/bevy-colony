use crate::prelude::*;

pub fn on_pause(
    mut commands: Commands,
) {
    // Insert a transparent gray overlay to darken the screen.
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            left: Val::Px(0.0),
            bottom: Val::Px(0.0),
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            ..Default::default()
        },
        BackgroundColor(Color::srgba(0.75, 0.55, 0.55, 0.35)),
    ))
    .insert(PauseOverlay);
}

pub fn on_unpause(
    mut commands: Commands,
    query: Query<Entity, With<PauseOverlay>>,
) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}