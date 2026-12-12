//! Wave 9 scene-graph edits: node/prefab mutations behind the
//! typed `Edit` enum. Every mutation runs on the (materialized)
//! single-scene project view, so `InScene`/`ByUid` wrapping and
//! undo/audit through the session work unchanged. Locked nodes
//! refuse mutation (unlock via `SetNodeFlags` first).

use std::collections::{HashMap, HashSet};

use rm_core::{
    NodeComponent, NodeKind, PrefabDef, PrefabOverride, Project, SceneNode, Transform, Vec3,
    CURRENT_FORMAT_VERSION,
};

use crate::{fresh_uid, Edit, EditorError};

fn err(message: impl Into<String>) -> EditorError {
    EditorError::Edit(message.into())
}

fn bump_v4(project: &mut Project) {
    if project.format_version < CURRENT_FORMAT_VERSION {
        project.format_version = CURRENT_FORMAT_VERSION;
    }
}

/// Resolve a node by UID or unique name.
pub(crate) fn node_index(project: &Project, uid_or_name: &str) -> Result<usize, EditorError> {
    project
        .nodes
        .iter()
        .position(|n| (!n.uid.is_empty() && n.uid == uid_or_name) || n.name == uid_or_name)
        .ok_or_else(|| err(format!("unknown node '{uid_or_name}'")))
}

fn ensure_unlocked(node: &SceneNode) -> Result<(), EditorError> {
    if node.locked {
        return Err(err(format!(
            "node '{}' is locked; unlock it before editing",
            node.name
        )));
    }
    Ok(())
}

fn unique_node_name(project: &Project, base: &str) -> String {
    if !project.nodes.iter().any(|n| n.name == base) {
        return base.to_string();
    }
    for n in 2.. {
        let candidate = format!("{base} {n}");
        if !project.nodes.iter().any(|node| node.name == candidate) {
            return candidate;
        }
    }
    unreachable!("infinite name space")
}

/// Indices of the subtree rooted at `root` (root first),
/// resolving parents by UID or name.
fn subtree_indices(nodes: &[SceneNode], root: usize) -> Vec<usize> {
    let identity_to_index: HashMap<&str, usize> = nodes
        .iter()
        .enumerate()
        .flat_map(|(i, n)| [(n.name.as_str(), i), (n.uid.as_str(), i)])
        .filter(|(key, _)| !key.is_empty())
        .collect();
    let mut children: HashMap<usize, Vec<usize>> = HashMap::new();
    for (i, node) in nodes.iter().enumerate() {
        if let Some(parent) = &node.parent {
            if let Some(&parent_index) = identity_to_index.get(parent.as_str()) {
                children.entry(parent_index).or_default().push(i);
            }
        }
    }
    let mut out = Vec::new();
    let mut stack = vec![root];
    let mut seen = HashSet::new();
    while let Some(current) = stack.pop() {
        if !seen.insert(current) {
            continue;
        }
        out.push(current);
        if let Some(kids) = children.get(&current) {
            for &kid in kids.iter().rev() {
                stack.push(kid);
            }
        }
    }
    out
}

/// Apply a Wave 9 edit. Returns `None` when the edit is not a
/// world edit (the main `apply_edit` match handles it).
pub(crate) fn apply_world_edit(
    project: &mut Project,
    edit: &Edit,
) -> Option<Result<(), EditorError>> {
    let result = match edit {
        Edit::AddNode { node } => add_node(project, (**node).clone()),
        Edit::DeleteNode { uid, cascade } => delete_node(project, uid, *cascade),
        Edit::DuplicateNode { uid } => duplicate_node(project, uid),
        Edit::SetNodeTransform {
            uid,
            transform,
            pivot,
        } => set_transform(project, uid, *transform, *pivot),
        Edit::ReparentNode { uid, parent, order } => reparent(project, uid, parent.clone(), *order),
        Edit::GroupNodes { uids, name } => group_nodes(project, uids, name),
        Edit::UngroupNode { uid } => ungroup(project, uid),
        Edit::SetNodeFlags {
            uid,
            visible,
            selectable,
            locked,
            render_enabled,
        } => set_flags(
            project,
            uid,
            *visible,
            *selectable,
            *locked,
            *render_enabled,
        ),
        Edit::TagNode { uid, tag, present } => tag_node(project, uid, tag, *present),
        Edit::SetNodeLayers { uid, layers } => set_layers(project, uid, layers),
        Edit::SetNodeMetadata { uid, key, value } => set_metadata(project, uid, key, value.clone()),
        Edit::RenameNode { uid, name } => rename(project, uid, name),
        Edit::SetNodeComponent { uid, component } => set_component(project, uid, component.clone()),
        Edit::RemoveNodeComponent {
            uid,
            component_kind,
        } => remove_component(project, uid, component_kind),
        Edit::InstantiatePrefab {
            prefab,
            name,
            parent,
            transform,
            overrides,
        } => instantiate(
            project,
            prefab,
            name,
            parent.clone(),
            *transform,
            overrides.clone(),
        ),
        Edit::AddSceneRefNode {
            name,
            target_scene,
            parent,
            transform,
            time_offset_frames,
        } => add_scene_ref(
            project,
            name,
            target_scene,
            parent.clone(),
            *transform,
            *time_offset_frames,
        ),
        Edit::AddPrefab { prefab } => add_prefab(project, prefab.clone()),
        Edit::DeletePrefab { id } => delete_prefab(project, id),
        Edit::SetActiveLayers { layers } => {
            bump_v4(project);
            project.active_layers = layers.clone();
            Ok(())
        }
        _ => return None,
    };
    Some(result)
}

fn add_node(project: &mut Project, mut node: SceneNode) -> Result<(), EditorError> {
    if project.nodes.iter().any(|n| n.name == node.name) {
        return Err(err(format!("duplicate node name '{}'", node.name)));
    }
    bump_v4(project);
    if node.uid.is_empty() {
        node.uid = fresh_uid(
            project,
            "node",
            &format!("{}:{}", node.kind.as_str(), node.name),
        );
    }
    project.nodes.push(node);
    Ok(())
}

fn delete_node(project: &mut Project, uid: &str, cascade: bool) -> Result<(), EditorError> {
    let index = node_index(project, uid)?;
    ensure_unlocked(&project.nodes[index])?;
    let subtree = subtree_indices(&project.nodes, index);
    if cascade {
        let doomed: HashSet<usize> = subtree.into_iter().collect();
        let mut kept = Vec::new();
        for (i, node) in project.nodes.drain(..).enumerate() {
            if !doomed.contains(&i) {
                kept.push(node);
            }
        }
        project.nodes = kept;
    } else {
        // Children move up to the deleted node's parent.
        let parent = project.nodes[index].parent.clone();
        let identity = project.nodes[index].identity().to_string();
        let name = project.nodes[index].name.clone();
        for node in &mut project.nodes {
            if let Some(p) = &node.parent {
                if p == &identity || p == &name {
                    node.parent = parent.clone();
                }
            }
        }
        project.nodes.remove(index);
    }
    Ok(())
}

fn duplicate_node(project: &mut Project, uid: &str) -> Result<(), EditorError> {
    let index = node_index(project, uid)?;
    let subtree = subtree_indices(&project.nodes, index);
    let root_name = project.nodes[index].name.clone();
    let copy_root_name = unique_node_name(project, &format!("{root_name} copy"));
    // Fresh UIDs for every copied node; internal parent links
    // remap, the root keeps its original parent.
    let mut remap: HashMap<String, String> = HashMap::new();
    let mut copies: Vec<SceneNode> = Vec::new();
    for &i in &subtree {
        let mut copy = project.nodes[i].clone();
        let new_uid = fresh_uid(
            project,
            "node",
            &format!("copy:{}:{}", copy.kind.as_str(), copy.name),
        );
        // fresh_uid checks the pre-copy project; copied siblings
        // may mint the same seed twice, so uniquify locally too.
        let mut candidate = new_uid;
        let mut n = 2;
        while remap.values().any(|v| v == &candidate) {
            candidate = rm_core::stable_uid(
                "node",
                &format!("copy:{}:{}#{n}", copy.kind.as_str(), copy.name),
            );
            n += 1;
        }
        remap.insert(copy.identity().to_string(), candidate.clone());
        if !copy.uid.is_empty() {
            remap.insert(copy.uid.clone(), candidate.clone());
        }
        remap.insert(copy.name.clone(), candidate.clone());
        copy.uid = candidate;
        copies.push(copy);
    }
    for (offset, copy) in copies.iter_mut().enumerate() {
        if offset == 0 {
            copy.name = copy_root_name.clone();
        } else {
            copy.name = unique_node_name(project, &format!("{} copy", copy.name));
            if let Some(parent) = &copy.parent {
                if let Some(new_parent) = remap.get(parent) {
                    copy.parent = Some(new_parent.clone());
                }
            }
        }
    }
    project.nodes.extend(copies);
    Ok(())
}

fn set_transform(
    project: &mut Project,
    uid: &str,
    transform: Transform,
    pivot: Option<Vec3>,
) -> Result<(), EditorError> {
    let index = node_index(project, uid)?;
    ensure_unlocked(&project.nodes[index])?;
    project.nodes[index].transform = transform;
    if let Some(pivot) = pivot {
        project.nodes[index].pivot = pivot;
    }
    Ok(())
}

fn reparent(
    project: &mut Project,
    uid: &str,
    parent: Option<String>,
    order: Option<i32>,
) -> Result<(), EditorError> {
    let index = node_index(project, uid)?;
    ensure_unlocked(&project.nodes[index])?;
    // Resolve the new parent to its UID; cycles are rejected by
    // validation on commit (stable [world_cycle] code).
    let parent_uid = match &parent {
        Some(reference) => {
            let parent_index = node_index(project, reference)?;
            Some(project.nodes[parent_index].identity().to_string())
        }
        None => None,
    };
    project.nodes[index].parent = parent_uid;
    if let Some(order) = order {
        project.nodes[index].order = order;
    }
    Ok(())
}

fn group_nodes(project: &mut Project, uids: &[String], name: &str) -> Result<(), EditorError> {
    if uids.is_empty() {
        return Err(err("group_nodes needs at least one node"));
    }
    let mut indices = Vec::new();
    for uid in uids {
        let index = node_index(project, uid)?;
        ensure_unlocked(&project.nodes[index])?;
        if !indices.contains(&index) {
            indices.push(index);
        }
    }
    // Refuse ancestor+descendant selections: grouping would
    // silently flatten the descendant out of its parent.
    for &index in &indices {
        let subtree = subtree_indices(&project.nodes, index);
        if subtree.iter().any(|&i| i != index && indices.contains(&i)) {
            return Err(err("cannot group a node together with its own descendant"));
        }
    }
    let group_name = unique_node_name(project, name);
    // Common parent when every selected node shares one.
    let first_parent = project.nodes[indices[0]].parent.clone();
    let common_parent = if indices
        .iter()
        .all(|&i| project.nodes[i].parent == first_parent)
    {
        first_parent
    } else {
        None
    };
    bump_v4(project);
    let group_uid = fresh_uid(project, "node", &format!("group:{group_name}"));
    let mut group = SceneNode::new(&group_name, NodeKind::Group);
    group.uid = group_uid.clone();
    group.parent = common_parent;
    project.nodes.push(group);
    for &index in &indices {
        project.nodes[index].parent = Some(group_uid.clone());
    }
    Ok(())
}

fn ungroup(project: &mut Project, uid: &str) -> Result<(), EditorError> {
    let index = node_index(project, uid)?;
    ensure_unlocked(&project.nodes[index])?;
    if !matches!(project.nodes[index].kind, NodeKind::Group) {
        return Err(err(format!(
            "node '{}' is a {}, not a group",
            project.nodes[index].name,
            project.nodes[index].kind.as_str()
        )));
    }
    let parent = project.nodes[index].parent.clone();
    let identity = project.nodes[index].identity().to_string();
    let name = project.nodes[index].name.clone();
    for node in &mut project.nodes {
        if let Some(p) = &node.parent {
            if p == &identity || p == &name {
                node.parent = parent.clone();
            }
        }
    }
    project.nodes.remove(index);
    Ok(())
}

fn set_flags(
    project: &mut Project,
    uid: &str,
    visible: Option<bool>,
    selectable: Option<bool>,
    locked: Option<bool>,
    render_enabled: Option<bool>,
) -> Result<(), EditorError> {
    let index = node_index(project, uid)?;
    let node = &mut project.nodes[index];
    // Unlocking is always allowed; other flag changes on a
    // locked node are refused.
    if node.locked && locked != Some(false) {
        return Err(err(format!(
            "node '{}' is locked; unlock it before editing",
            node.name
        )));
    }
    if let Some(value) = visible {
        node.visible = value;
    }
    if let Some(value) = selectable {
        node.selectable = value;
    }
    if let Some(value) = locked {
        node.locked = value;
    }
    if let Some(value) = render_enabled {
        node.render_enabled = value;
    }
    Ok(())
}

fn tag_node(project: &mut Project, uid: &str, tag: &str, present: bool) -> Result<(), EditorError> {
    let index = node_index(project, uid)?;
    ensure_unlocked(&project.nodes[index])?;
    let tags = &mut project.nodes[index].tags;
    if present {
        if !tags.iter().any(|t| t == tag) {
            tags.push(tag.to_string());
        }
    } else {
        tags.retain(|t| t != tag);
    }
    Ok(())
}

fn set_layers(project: &mut Project, uid: &str, layers: &[String]) -> Result<(), EditorError> {
    let index = node_index(project, uid)?;
    ensure_unlocked(&project.nodes[index])?;
    project.nodes[index].layers = layers.to_vec();
    Ok(())
}

fn set_metadata(
    project: &mut Project,
    uid: &str,
    key: &str,
    value: Option<String>,
) -> Result<(), EditorError> {
    let index = node_index(project, uid)?;
    ensure_unlocked(&project.nodes[index])?;
    match value {
        Some(value) => {
            project.nodes[index].metadata.insert(key.to_string(), value);
        }
        None => {
            project.nodes[index].metadata.remove(key);
        }
    }
    Ok(())
}

fn rename(project: &mut Project, uid: &str, name: &str) -> Result<(), EditorError> {
    let index = node_index(project, uid)?;
    ensure_unlocked(&project.nodes[index])?;
    if project
        .nodes
        .iter()
        .enumerate()
        .any(|(i, n)| i != index && n.name == name)
    {
        return Err(err(format!("duplicate node name '{name}'")));
    }
    // Animation tracks and parent-by-name references follow the
    // rename when they used the old name.
    let old = project.nodes[index].name.clone();
    project.nodes[index].name = name.to_string();
    for track in &mut project.tracks {
        if track.target == old {
            track.target = name.to_string();
        }
    }
    for node in &mut project.nodes {
        if node.parent.as_deref() == Some(old.as_str()) {
            node.parent = Some(name.to_string());
        }
    }
    Ok(())
}

fn set_component(
    project: &mut Project,
    uid: &str,
    component: NodeComponent,
) -> Result<(), EditorError> {
    let index = node_index(project, uid)?;
    ensure_unlocked(&project.nodes[index])?;
    let components = &mut project.nodes[index].components;
    components.retain(|c| c.kind_str() != component.kind_str());
    components.push(component);
    Ok(())
}

fn remove_component(
    project: &mut Project,
    uid: &str,
    component_kind: &str,
) -> Result<(), EditorError> {
    let index = node_index(project, uid)?;
    ensure_unlocked(&project.nodes[index])?;
    let before = project.nodes[index].components.len();
    project.nodes[index]
        .components
        .retain(|c| c.kind_str() != component_kind);
    if project.nodes[index].components.len() == before {
        return Err(err(format!(
            "node '{}' has no '{component_kind}' component",
            project.nodes[index].name
        )));
    }
    Ok(())
}

fn instantiate(
    project: &mut Project,
    prefab: &str,
    name: &str,
    parent: Option<String>,
    transform: Transform,
    overrides: Vec<PrefabOverride>,
) -> Result<(), EditorError> {
    if rm_core::world::find_prefab(&project.prefabs, prefab).is_none() {
        return Err(err(format!(
            "[world_broken_reference] unknown prefab '{prefab}'"
        )));
    }
    let node_name = unique_node_name(project, name);
    bump_v4(project);
    let mut node = SceneNode::new(
        &node_name,
        NodeKind::PrefabInstance {
            prefab: prefab.to_string(),
            overrides,
        },
    );
    node.uid = fresh_uid(project, "node", &format!("prefab_instance:{node_name}"));
    node.transform = transform;
    node.parent = parent;
    project.nodes.push(node);
    Ok(())
}

fn add_scene_ref(
    project: &mut Project,
    name: &str,
    target_scene: &str,
    parent: Option<String>,
    transform: Transform,
    time_offset_frames: i64,
) -> Result<(), EditorError> {
    let node_name = unique_node_name(project, name);
    bump_v4(project);
    let mut node = SceneNode::new(
        &node_name,
        NodeKind::SceneRef {
            target_scene: target_scene.to_string(),
            time_offset_frames,
        },
    );
    node.uid = fresh_uid(project, "node", &format!("scene_ref:{node_name}"));
    node.transform = transform;
    node.parent = parent;
    project.nodes.push(node);
    Ok(())
}

fn add_prefab(project: &mut Project, mut prefab: PrefabDef) -> Result<(), EditorError> {
    if project.prefabs.iter().any(|p| p.id == prefab.id) {
        return Err(err(format!("duplicate prefab id '{}'", prefab.id)));
    }
    bump_v4(project);
    if prefab.uid.is_empty() {
        prefab.uid = fresh_uid(project, "prefab", &prefab.id);
    }
    // Template UIDs must be project-unique; mint fresh ones for
    // empties and collisions, remapping internal parents.
    let taken: HashSet<String> = project.all_uids().into_iter().map(str::to_string).collect();
    let mut remap: HashMap<String, String> = HashMap::new();
    for node in &mut prefab.nodes {
        if node.uid.is_empty() || taken.contains(&node.uid) {
            let old = node.identity().to_string();
            let mut candidate = fresh_uid(
                project,
                "node",
                &format!("prefab:{}/{}:{}", prefab.id, node.kind.as_str(), node.name),
            );
            let mut n = 2;
            while remap.values().any(|v| v == &candidate) {
                candidate = rm_core::stable_uid(
                    "node",
                    &format!(
                        "prefab:{}/{}:{}#{n}",
                        prefab.id,
                        node.kind.as_str(),
                        node.name
                    ),
                );
                n += 1;
            }
            remap.insert(old, candidate.clone());
            node.uid = candidate;
        }
    }
    for node in &mut prefab.nodes {
        if let Some(parent) = &node.parent {
            if let Some(new_parent) = remap.get(parent) {
                node.parent = Some(new_parent.clone());
            }
        }
    }
    project.prefabs.push(prefab);
    Ok(())
}

fn delete_prefab(project: &mut Project, id: &str) -> Result<(), EditorError> {
    let Some(index) = project
        .prefabs
        .iter()
        .position(|p| p.id == id || (!p.uid.is_empty() && p.uid == id))
    else {
        return Err(err(format!("unknown prefab '{id}'")));
    };
    let prefab_id = project.prefabs[index].id.clone();
    let prefab_uid = project.prefabs[index].uid.clone();
    let referenced = |nodes: &[SceneNode]| {
        nodes.iter().any(|node| {
            matches!(
                &node.kind,
                NodeKind::PrefabInstance { prefab, .. }
                    if prefab == &prefab_id || (!prefab_uid.is_empty() && prefab == &prefab_uid)
            )
        })
    };
    if referenced(&project.nodes)
        || project.scenes.iter().any(|scene| referenced(&scene.nodes))
        || project
            .prefabs
            .iter()
            .enumerate()
            .any(|(i, p)| i != index && referenced(&p.nodes))
    {
        return Err(err(format!(
            "prefab '{prefab_id}' still has instances; delete them first"
        )));
    }
    project.prefabs.remove(index);
    Ok(())
}
