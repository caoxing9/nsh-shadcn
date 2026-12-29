use std::collections::BTreeMap;

use nsh_core::{MountBatch, MountItem, ViewKind};
use nsh_core::{Accessibility, AccessibilityRole, EventKind, NodeId, PointerEvents};

#[derive(Default)]
struct Seen {
    kind: Option<ViewKind>,
    parent: Option<NodeId>,
    children: Vec<NodeId>,
    presses: bool,
    accessibility: Accessibility,
    label: Option<String>,
    text: Option<String>,
    placeholder: Option<String>,
    untouchable: bool,
}

#[derive(Default)]
pub struct Views(BTreeMap<NodeId, Seen>);

impl Views {
    pub fn apply(&mut self, batch: &MountBatch) {
        for item in &batch.items {
            match item {
                MountItem::Create { id, kind } => {
                    self.0.insert(*id, Seen { kind: Some(*kind), ..Seen::default() });
                }
                MountItem::Insert { parent, child, .. } => {
                    self.detach(*child);
                    self.0.entry(*parent).or_default().children.push(*child);
                    self.0.entry(*child).or_default().parent = Some(*parent);
                }
                MountItem::Remove { id } => self.detach(*id),
                MountItem::Delete { id } => {
                    self.detach(*id);
                    self.0.remove(id);
                }
                MountItem::Events { id, events } => {
                    self.0.entry(*id).or_default().presses = events.contains(EventKind::Press);
                }
                MountItem::ViewProps { id, props } => {
                    let view = self.0.entry(*id).or_default();
                    view.accessibility = props.accessibility.clone();
                    view.untouchable = props.pointer_events == PointerEvents::None;
                }
                MountItem::AccessibilityLabel { id, label } => {
                    self.0.entry(*id).or_default().label = label.as_ref().map(|l| l.to_string());
                }
                MountItem::Text { id, text, .. } => {
                    self.0.entry(*id).or_default().text = Some(text.text.to_string());
                }
                MountItem::Input { id, config } => {
                    self.0.entry(*id).or_default().placeholder = Some(config.placeholder.to_string());
                }
                _ => {}
            }
        }
    }

    fn detach(&mut self, id: NodeId) {
        let parent = self.0.get_mut(&id).and_then(|view| view.parent.take());
        if let Some(parent) = parent.and_then(|parent| self.0.get_mut(&parent)) {
            parent.children.retain(|child| *child != id);
        }
    }

    pub fn problems(&self) -> Vec<String> {
        self.0
            .iter()
            .filter(|(_, view)| view.parent.is_some() && !self.hidden(view))
            .filter_map(|(_, view)| self.problem(view))
            .collect()
    }

    fn problem(&self, view: &Seen) -> Option<String> {
        let role = view.accessibility.role;
        if view.kind == Some(ViewKind::Input) {
            let placeholder = view.placeholder.as_deref().unwrap_or_default();
            return (self.own_name(view).is_empty() && placeholder.is_empty())
                .then(|| "an input without a name or a placeholder".to_owned());
        }
        if !view.presses || view.accessibility.accessible == Some(false) {
            return None;
        }
        let name = self.name(view);
        if self.is_backdrop(view, &name) {
            return None;
        }
        if role == AccessibilityRole::None {
            return Some(format!("a pressable view without a role: {name:?}"));
        }
        name.is_empty().then(|| format!("a {role:?} without a name"))
    }

    fn is_backdrop(&self, view: &Seen, name: &str) -> bool {
        view.accessibility.role == AccessibilityRole::None && view.children.is_empty() && name.is_empty()
    }

    fn hidden(&self, view: &Seen) -> bool {
        view.accessibility.hidden
            || view.untouchable
            || view
                .parent
                .and_then(|parent| self.0.get(&parent))
                .is_some_and(|parent| self.hidden(parent))
    }

    fn own_name(&self, view: &Seen) -> String {
        view.label
            .clone()
            .or_else(|| view.accessibility.label.as_ref().map(|l| l.to_string()))
            .unwrap_or_default()
            .trim()
            .to_owned()
    }

    fn name(&self, view: &Seen) -> String {
        let own = self.own_name(view);
        if !own.is_empty() {
            return own;
        }
        let mut words = Vec::new();
        self.collect_text(view, &mut words);
        words.join(" ").trim().to_owned()
    }

    fn collect_text(&self, view: &Seen, words: &mut Vec<String>) {
        if view.accessibility.hidden {
            return;
        }
        words.extend(view.text.clone());
        for child in view.children.iter().filter_map(|id| self.0.get(id)) {
            let own = self.own_name(child);
            if own.is_empty() {
                self.collect_text(child, words);
            } else {
                words.push(own);
            }
        }
    }
}
