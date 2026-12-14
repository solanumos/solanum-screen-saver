use std::fs;

use solanum_common::sway::{Fallible, Node, NodeType, Sway};

const LOCKS: [&str; 2] = ["swaylock", "solanum-lock"];

fn children(node: &Node) -> impl Iterator<Item = &Node> {
    node.nodes.iter().chain(&node.floating_nodes)
}

fn full(node: &Node, mode: u8) -> bool {
    children(node).any(|child| child.fullscreen_mode == Some(mode) || full(child, mode))
}

fn named<'a>(node: &'a Node, name: &str) -> Option<&'a Node> {
    if node.node_type == NodeType::Workspace && node.name.as_deref() == Some(name) {
        return Some(node);
    }
    children(node).find_map(|child| named(child, name))
}

pub fn full_screen() -> Fallible<bool> {
    let mut sway = Sway::connect()?;
    let tree = sway.tree()?;
    let mut shown = sway.workspaces()?.into_iter().filter(|space| space.visible);
    Ok(full(&tree, 2)
        || shown.any(|space| named(&tree, &space.name).is_some_and(|node| full(node, 1))))
}

fn owner(status: &str) -> Option<u32> {
    let ids = status.lines().find_map(|line| line.strip_prefix("Uid:"))?;
    ids.split_whitespace().nth(1)?.parse().ok()
}

pub fn locked() -> bool {
    let me = unsafe { libc::geteuid() };
    let Ok(entries) = fs::read_dir("/proc") else {
        return false;
    };
    entries.flatten().any(|entry| {
        let folder = entry.path();
        let process = entry.file_name();
        process
            .to_str()
            .is_some_and(|name| name.bytes().all(|byte| byte.is_ascii_digit()))
            && fs::read_to_string(folder.join("comm"))
                .is_ok_and(|comm| LOCKS.contains(&comm.trim_end()))
            && fs::read_to_string(folder.join("status"))
                .ok()
                .as_deref()
                .and_then(owner)
                == Some(me)
    })
}
