# SPDX-License-Identifier: MPL-2.0
"""Prepare an isolated M0-03 workspace from the locked crates.io sources."""

import argparse
import json
import os
from pathlib import Path
import shutil
import subprocess


def replace(path, before, after):
    source = path.read_text(encoding="utf-8")
    if source.count(before) != 1:
        raise ValueError(f"{path}: expected one occurrence of {before!r}")
    path.write_text(source.replace(before, after, 1), encoding="utf-8")


def copy_crate(cache, output, name, version, revision):
    candidates = list(cache.glob(f"*/{name}-{version}"))
    sources = [
        path for path in candidates
        if json.loads((path / ".cargo_vcs_info.json").read_text(encoding="utf-8"))
        ["git"]["sha1"] == revision
    ]
    if not sources:
        raise RuntimeError(f"Run the locked spike build first to cache {name} {version} ({revision})")
    return shutil.copytree(sources[0], output / name)


def add_label_association(masonry, project):
    area = masonry / "src/widgets/text_area.rs"
    replace(area, "    placeholder: ArcStr,", "    placeholder: ArcStr,\n    labelled_by: Option<WidgetId>,")
    replace(area, '            placeholder: "".into(),',
            '            placeholder: "".into(),\n            labelled_by: None,')
    signature = "    /// Check if this text area holds nothing"
    replace(area, signature, """    /// Associate the editable node with a visible label's stable widget ID.
    pub fn with_labelled_by(mut self, label: WidgetId) -> Self {
        self.labelled_by = Some(label);
        self
    }

    /// Replace the label relation, or clear it with `None`.
    pub fn set_labelled_by(this: &mut WidgetMut<'_, Self>, label: Option<WidgetId>) {
        if this.widget.labelled_by != label {
            this.widget.labelled_by = label;
            this.ctx.request_accessibility_update();
        }
    }

""" + signature)
    replace(area, "        if !self.placeholder.is_empty() {\n            node.set_placeholder",
            """        if let Some(label) = self.labelled_by {
            node.set_labelled_by(vec![label.into()]);
        }
        if !self.placeholder.is_empty() {
            node.set_placeholder""")

    form = project / "src/form.rs"
    replace(form, "    pub fn build(&self) -> NewWidget<Flex> {",
            '    pub fn build(&self) -> NewWidget<Flex> {\n'
            '        let prompt = Label::new("Username").prepare().with_tag(self.prompt);')
    replace(form, 'TextArea::new_editable("").prepare()',
            'TextArea::new_editable("").with_labelled_by(prompt.id()).prepare()')
    replace(form, '.with_fixed(Label::new("Username").prepare().with_tag(self.prompt))',
            '.with_fixed(prompt)')
    replace(form, '    pub fn bounds(&self, root: &RenderRoot)',
            '''    pub fn set_probe_prompt(&self, root: &mut RenderRoot, checked: bool) {
        let label = if checked { "Account name" } else { "Username" };
        root.edit_widget_with_tag(self.prompt, |mut widget| Label::set_text(&mut widget, label));
    }

    pub fn bounds(&self, root: &RenderRoot)''')
    replace(project / "src/native.rs", '            println!("remember {}", checked.0);',
            '            self.form.set_probe_prompt(root, checked.0);\n'
            '            println!("remember {}", checked.0);')


def add_offscreen_query(accesskit, notifications):
    node = accesskit / "src/node.rs"
    replace(node, "impl NodeWrapper<'_> {\n    fn control_type",
            """impl NodeWrapper<'_> {
    fn is_offscreen(&self) -> bool {
        is_offscreen(self.node)
    }

    fn control_type""")
    replace(node, "    (UIA_IsEnabledPropertyId, is_enabled),",
            "    (UIA_IsEnabledPropertyId, is_enabled),\n"
            "    (UIA_IsOffscreenPropertyId, is_offscreen),")
    replace(node, "fn enqueue_property_change(",
            """// Axis-aligned bounds and rectangular clipping ancestors.
pub(crate) fn is_offscreen(node: &NodeRef<'_>) -> bool {
    let Some(mut visible) = node.bounding_box() else {
        return false;
    };
    let mut ancestor = node.parent();
    while let Some(parent) = ancestor {
        if parent.clips_children() && let Some(clip) = parent.bounding_box() {
            visible = visible.intersect(clip);
        }
        ancestor = parent.parent();
    }
    visible.is_empty()
}

fn enqueue_property_change(""")
    if notifications:
        add_offscreen_notifications(accesskit, node)


def add_offscreen_notifications(accesskit, node):
    # Keep query-only mode for the historical reproduction. The follow-up
    # uses one notification path for both direct and inherited changes.
    replace(node, "\nfn enqueue_property_change(", "\npub(crate) fn enqueue_property_change(")
    # Remove only the generic event comparison for IsOffscreen, so that
    # an explicitly updated descendant cannot enqueue the same event twice.
    replace(node, "                match property_id {\n                    $($id => {",
            "                match property_id {\n"
            "                    UIA_IsOffscreenPropertyId => self.is_offscreen().into(),\n"
            "                    $($id => {")
    replace(node, "    (UIA_IsOffscreenPropertyId, is_offscreen),\n", "")

    adapter = accesskit / "src/adapter.rs"
    replace(adapter, "    node::{NodeWrapper, PlatformNode},",
            "    node::{NodeWrapper, PlatformNode, enqueue_property_change, is_offscreen},")
    replace(adapter, "    text_changed: HashSet<FullNodeId>,",
            """    text_changed: HashSet<FullNodeId>,
    old_offscreen: HashMap<FullNodeId, bool>,
    visited_visibility_subtrees: HashSet<FullNodeId>,""")
    replace(adapter, "            text_changed: HashSet::new(),",
            """            text_changed: HashSet::new(),
            old_offscreen: HashMap::new(),
            visited_visibility_subtrees: HashSet::new(),""")
    replace(adapter, "    fn enqueue_selection_changes(&mut self, tree: &Tree) {",
            """    fn remember_visibility(&mut self, node: &NodeRef<'_>) {
        if filter(node) == FilterResult::Include {
            self.old_offscreen.entry(node.id()).or_insert_with(|| is_offscreen(node));
        }
    }

    fn remember_visibility_subtree(&mut self, root: NodeRef<'_>) {
        let mut pending = vec![root];
        while let Some(node) = pending.pop() {
            if !self.visited_visibility_subtrees.insert(node.id()) {
                continue;
            }
            self.remember_visibility(&node);
            pending.extend(node.children());
        }
    }

    fn enqueue_visibility_changes(&mut self, tree: &Tree) {
        let state = tree.state();
        for (id, old) in self.old_offscreen.drain() {
            let Some(node) = state.node_by_id(id).filter(|node| filter(node) == FilterResult::Include) else {
                continue;
            };
            let new = is_offscreen(&node);
            if old != new {
                let element = self.context.get_or_create_platform_node(id).into_interface();
                enqueue_property_change(&mut self.queue, &element, UIA_IsOffscreenPropertyId,
                                        old.into(), new.into());
            }
        }
    }

    fn enqueue_selection_changes(&mut self, tree: &Tree) {""")
    replace(adapter, "    fn node_updated(&mut self, old_node: &NodeRef, new_node: &NodeRef) {",
            """    fn node_updated(&mut self, old_node: &NodeRef, new_node: &NodeRef) {
        let old_clip = old_node.clips_children().then(|| old_node.raw_bounds());
        let new_clip = new_node.clips_children().then(|| new_node.raw_bounds());
        if old_clip != new_clip
            || old_node.direct_transform() != new_node.direct_transform()
            || old_node.parent_id() != new_node.parent_id()
            || !old_node.child_ids().eq(new_node.child_ids())
        {
            self.remember_visibility_subtree(*old_node);
        } else {
            self.remember_visibility(old_node);
        }
""")
    replace(adapter, "                handler.enqueue_selection_changes(&tree);",
            "                handler.enqueue_visibility_changes(&tree);\n"
            "                handler.enqueue_selection_changes(&tree);")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="new directory for copied source and local lockfile")
    parser.add_argument("--notifications", action="store_true", help="include the descendant event correction")
    parser.add_argument("--target", default="x86_64-pc-windows-msvc", help="Cargo metadata target")
    args = parser.parse_args()
    output = args.output.resolve()
    cargo = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    cache = cargo / "registry/src"
    here = Path(__file__).resolve().parent
    spike = here.parents[1]

    output.mkdir(parents=True)
    masonry = copy_crate(cache, output, "masonry", "0.5.0", "f6fd36d7086ec0bbb434dc39ffe66d000a42c753")
    accesskit = copy_crate(cache, output, "accesskit_windows", "0.35.3", "6d0a5fef47a2b4a4395b8689eb6db9d35874f7f8")
    project = output / "probe"
    shutil.copytree(spike / "src", project / "src")
    shutil.copytree(spike / "examples", project / "examples")
    shutil.copy2(spike / "Cargo.lock", project)
    source = (spike / "Cargo.toml").read_text(encoding="utf-8")
    (project / "Cargo.toml").write_text(
        source + '\n[patch.crates-io]\nmasonry = { path = "../masonry" }\n'
        'accesskit_windows = { path = "../accesskit_windows" }\n'
        '\n[workspace]\n',
        encoding="utf-8",
    )
    add_label_association(masonry, project)
    add_offscreen_query(accesskit, args.notifications)
    shutil.copy2(here / "candidate_tests.rs", project / "src/m0_03.rs")
    with (project / "src/main.rs").open("a", encoding="utf-8") as main_source:
        main_source.write("\n#[cfg(test)]\nmod m0_03;\n")
    subprocess.run(["cargo", "metadata", "--offline", "--format-version", "1",
                    "--filter-platform", args.target], cwd=project,
                   stdout=subprocess.DEVNULL, check=True)
    print(project / "Cargo.toml")


if __name__ == "__main__":
    main()
