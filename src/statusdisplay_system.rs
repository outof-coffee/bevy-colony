use crate::prelude::*;

/// Writes the rotating status text into the label `names_system` already attached to each
/// unit. It no longer despawns or spawns anything: the label is owned by `names_system` and
/// lives as long as its unit, so this only mutates the `Text2d` it finds.
pub fn status_display_system (
    mut query: Query<(Entity, &HasName, &mut PhysicalBody, &Brain)>,
    mut labels: Query<(&ChildOf, &mut Text2d), With<TextName>>,
) {
    // Work out what each unit should say first, then write it into that unit's label.
    // Two passes because the status text is computed from the parent but written to a child.
    let mut wanted: HashMap<Entity, String> = HashMap::new();
    for (entity, has_name, mut physical_body, brain) in query.iter_mut() {
        // Pick the text value to show.
        //let y = commands.entity(entity).log_components();//::<HasName>();
        //let mut text_value = "FIRE".to_string();
        let mut vec_statuses: Vec<String> = vec![];
        vec_statuses.push(has_name.name.clone());
        if let Some(n) = &physical_body.needs_food {
            if n.current < 5.0 {
                vec_statuses.push("HUNGRY".to_string());
            }
        }
        if let Some(n) = &physical_body.needs_entertainment {
            if n.current < 5.0 {
                vec_statuses.push("BORED".to_string());
            }
        }
        if let Some(n) = &physical_body.needs_sleep {
            if n.current < 5.0 {
                vec_statuses.push("TIRED".to_string());
            }
        }
        if let Some(Task::Sleeping) = brain.task {
            vec_statuses.push("ZZZ...".to_string());
        }
        // for child in children {
        //     commands.entity(entity).remove_children(&[*child]);
        //     commands.entity(*child).despawn();
        // }
        if physical_body.index >= vec_statuses.len() {
            physical_body.index = 0;
        }
        let chosen_text = vec_statuses[physical_body.index].clone();
        physical_body.index += 1;
        wanted.insert(entity, chosen_text);
    }

    // NOW SHOW THE TEXT, by mutating the existing label rather than replacing it.
    for (child_of, mut text) in labels.iter_mut() {
        if let Some(chosen_text) = wanted.get(&child_of.parent()) {
            if text.0 != *chosen_text {
                text.0 = chosen_text.clone();
            }
        }
    }
}
