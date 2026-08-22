use super::prelude::*;

pub fn names_system(
    mut commands: Commands,
    query: Query<(Entity, &HasName), Without<HasNameShown>>,
    asset_server: Res<AssetServer>
) {
    for (entity, has_name) in query.iter() {
        //if (has_name.with_children)
        //has_name.name = "Bob".to_string();
        let font = asset_server.load("fonts/FiraSans-Medium.ttf");
        let child = commands.spawn((
            Text2d::new(has_name.name.clone()),
            TextFont { font: font.clone().into(), font_size: FontSize::Px(18.0), ..default() },
            TextColor(Color::WHITE),
            TextLayout::justify(Justify::Center),
            TextName
        ))
        .insert(Transform::from_xyz(0.0, 30.0, 100.0))
        .insert(IsName)
        .id()
        ;
        commands.entity(entity).add_children(&[child]);
        //commands.entity(entity).remove::<HasName>();
        commands.entity(entity).insert(HasNameShown);
    }
}