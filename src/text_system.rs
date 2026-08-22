use super::prelude::*;

pub fn text_system(
    mut commands: Commands,
    font: Res<MyFont>,
    object_info: Res<SelectedObjectInformation>,
    roots: Query<Entity, With<ObjectTextRoot>>,
) {
    // Despawn the one container. Despawn recurses in bevy 0.16+, so the lines go with it.
    for root in roots.iter() {
        commands.entity(root).despawn();
    }
    commands.spawn_scene(object_text_scene(object_info.info.clone(), font.0.clone()));
}

/// One absolutely positioned line of UI text. Shared with the info panel.
///
/// The caller supplies the whole Node, because the two users anchor from opposite edges:
/// the info panel measures from the top, the hover text from the bottom.
///
/// TextFont's `font` field is the FontSource enum, and its generated template accepts
/// neither a path string nor a FontSource value, so TextFont is built through the
/// template() escape hatch rather than bsn! struct syntax.
pub fn text_line(text: String, font: Handle<Font>, font_size: FontSize, node: Node) -> impl Scene {
    let layout = TextLayout::justify(Justify::Left);
    bsn! {
        Text({text})
        template(move |_ctx| Ok(TextFont {
            font: font.clone().into(),
            font_size,
            ..default()
        }))
        template_value(layout)
        template_value(node)
    }
}

/// Hover text, anchored to the bottom left. The container is full width so children size
/// to content instead of wrapping, and zero height anchored at the bottom so `bottom: 45px`
/// on a child still measures from the viewport bottom the way it did when each line was
/// its own root node.
fn object_text_scene(lines: Vec<String>, font: Handle<Font>) -> impl Scene {
    let children: Vec<_> = lines
        .into_iter()
        .enumerate()
        .map(|(i, line)| {
            text_line(
                line,
                font.clone(),
                FontSize::Px(20.0),
                Node {
                    position_type: PositionType::Absolute,
                    bottom: Val::Px(45.0 + (i as f32 * 20.0)),
                    left: Val::Px(15.0),
                    ..default()
                },
            )
        })
        .collect();
    let root = Node {
        position_type: PositionType::Absolute,
        bottom: Val::Px(0.0),
        left: Val::Px(0.0),
        width: Val::Percent(100.0),
        height: Val::Px(0.0),
        ..default()
    };
    bsn! {
        ObjectTextRoot
        template_value(root)
        Children [{children}]
    }
}

/// Marks the single container entity that owns every hover text line.
#[derive(Component, Default, Clone)]
pub struct ObjectTextRoot;

#[derive(Component)]
struct AnimateTranslation;

#[derive(Component)]
struct AnimateRotation;

#[derive(Component)]
struct AnimateScale;

pub fn text_test(
    
) {
    
}