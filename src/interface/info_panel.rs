use crate::prelude::*;

// Create plugin.
pub struct InfoPanelPlugin;

impl Plugin for InfoPanelPlugin {
    fn build(&self, app: &mut App) {
        app
        .add_systems(
            Update,
            (
                show_info_panel
                .run_if(bevy::ecs::schedule::common_conditions::resource_changed::<InfoPanelInformation>),
                info_system,
            )
        )
        ;
    }
}

pub fn show_info_panel(
    mut commands: Commands,
    font: Res<MyFont>,
    object_info: Res<InfoPanelInformation>,
    roots: Query<Entity, With<InfoPanelRoot>>,
) {
    // Despawn the one container. Despawn recurses in bevy 0.16+, so the lines go with
    // it and there is no surplus to reconcile and nothing left orphaned.
    for root in roots.iter() {
        commands.entity(root).despawn();
    }
    commands.spawn_scene(info_panel_scene(
        object_info.name.clone(),
        object_info.info.clone(),
        font.0.clone(),
    ));
}

/// One absolutely positioned line of the info panel, measured from the top.
/// The scene itself comes from the shared text_line helper in text_system.
fn info_line(text: String, font: Handle<Font>, font_size: FontSize, top: f32) -> impl Scene {
    crate::text_system::text_line(
        text,
        font,
        font_size,
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(top),
            left: Val::Px(15.0),
            ..default()
        },
    )
}

/// The whole panel: a zero-sized container at the origin so the absolutely positioned
/// children land at exactly the same screen coordinates they did when they were roots.
/// 20px on the body lines is bevy 0.19's TextFont default made explicit, so this
/// renders identically to the version that inherited it.
fn info_panel_scene(name: String, lines: Vec<String>, font: Handle<Font>) -> impl Scene {
    let mut children = vec![info_line(name, font.clone(), FontSize::Px(24.0), 15.0)];
    children.extend(lines.into_iter().enumerate().map(|(i, line)| {
        info_line(line, font.clone(), FontSize::Px(20.0), 45.0 + (i as f32 * 20.0))
    }));
    // Full width so the absolutely positioned children resolve their width against the
    // viewport and size to content instead of wrapping, which is what they did back when
    // each line was its own root node. Zero height so this container cannot sit over the
    // button bar and swallow its Interaction.
    let root = Node {
        position_type: PositionType::Absolute,
        top: Val::Px(0.0),
        left: Val::Px(0.0),
        width: Val::Percent(100.0),
        height: Val::Px(0.0),
        ..default()
    };
    bsn! {
        InfoPanelRoot
        template_value(root)
        Children [{children}]
    }
}

pub fn info_system(
    mut commands: Commands,
    mut people: Query<(Entity, &Position, &Brain, &PhysicalBody, Option<&HasName>), With<ClickedOn>>,
    mut info_panel: ResMut<InfoPanelInformation>,
) {
    if let Some((_, position, brain, physical_body, has_name)) = people.iter_mut().last() {
        // Build the new values first, then only write through ResMut when something
        // actually differs. Writing unconditionally marks the resource changed every
        // frame, which defeats the resource_changed run condition on show_info_panel.
        let new_name = match has_name {
            Some(has_name) => has_name.name.clone(),
            None => String::from(""),
        };
        let mut new_info = vec![];
        new_info.push(format!("Position: {}, {}", position.x, position.y));
        new_info.extend_from_slice(&physical_body.info_panel_needs());
        new_info.extend_from_slice(&brain.info_panel());
        let new_needs = physical_body.info_panel_needs();
        let new_attributes = physical_body.info_panel_attributes();
        let new_skills = physical_body.info_panel_skills();

        if info_panel.name != new_name { info_panel.name = new_name; }
        if info_panel.info != new_info { info_panel.info = new_info; }
        if info_panel.needs != new_needs { info_panel.needs = new_needs; }
        if info_panel.attributes != new_attributes { info_panel.attributes = new_attributes; }
        if info_panel.skills != new_skills { info_panel.skills = new_skills; }
    }
    let count = people.iter().count();
    for (index, (entity, _, _, _, _)) in people.iter_mut().enumerate() {
        if index < count - 1 {
            commands.entity(entity).remove::<ClickedOn>();
        }
    }
}

/// Marks the single container entity that owns every info panel line.
/// Default + Clone let bsn! treat it as a component template.
#[derive(Component, Default, Clone)]
pub struct InfoPanelRoot;