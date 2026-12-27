//! A `Spec` as `layout.toml` text, so that `parse` reads back the same `Spec`.
use super::{
    Spec,
    placement::{Monitor, MonitorPlacement, Placement},
};
use crate::view::dock::Node;

pub(crate) fn write(spec: &Spec) -> String {
    let mut text = String::new();
    if let Some(root) = &spec.root {
        text += &format!("[root]\n{}\n", keys(root));
    }
    for dock in &spec.docks {
        if !text.is_empty() {
            text.push('\n');
        }
        text += "[[window]]\n";
        if dock.named {
            text += &format!("title = {}\n", toml::Value::String(dock.title.clone()));
        }
        text += &match &dock.placement {
            Placement::Desktop(rect) => format!("rect = [{}]\n", numbers(rect)),
            Placement::Monitor(placement) => {
                format!("monitor_placement = {}\n", monitor(placement))
            }
        };
        text += &format!("{}\n", keys(&dock.node));
    }
    text
}

/// The keys of the table that holds `node`.
fn keys(node: &Node) -> String {
    let children = |children: &[(Node, f32)], share: &str| {
        let lines: Vec<_> = children
            .iter()
            .map(|(child, size)| {
                let body = keys(child).replace('\n', "\n  ");
                format!("  {{ {share} = {size:?}, {body} }},\n")
            })
            .collect();
        format!("[\n{}]", lines.concat())
    };
    match node {
        Node::View(view) => format!("view = \"{}\"", view.name()),
        Node::Tabs(views) => {
            let tabs: Vec<_> = views
                .iter()
                .map(|view| format!("{{ view = \"{}\" }}", view.name()))
                .collect();
            format!("tabs = [{}]", tabs.join(", "))
        }
        Node::Row(list) => format!("row = {}", children(list, "width")),
        Node::Column(list) => format!("column = {}", children(list, "height")),
    }
}

fn monitor(placement: &MonitorPlacement) -> String {
    let monitor = match &placement.monitor {
        Monitor::Number(number) => number.to_string(),
        Monitor::Position(position) => {
            toml::Value::String(format!("{position:?}").to_lowercase()).to_string()
        }
    };
    format!(
        "{{ monitor = {monitor}, left_percent = {:?}, top_percent = {:?}, width_percent = {:?}, height_percent = {:?} }}",
        placement.left_percent,
        placement.top_percent,
        placement.width_percent,
        placement.height_percent
    )
}

fn numbers(values: &[f32]) -> String {
    let values: Vec<_> = values.iter().map(|value| format!("{value:?}")).collect();
    values.join(", ")
}

#[cfg(test)]
mod tests;
