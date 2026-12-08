# SPDX-License-Identifier: MPL-2.0
"""Build a disposable label-association probe from published Masonry 0.5.0."""

import argparse
import os
from pathlib import Path
import shutil
import subprocess


def replace_once(text, before, after):
    if text.count(before) != 1:
        raise ValueError(f"Expected one occurrence of {before!r}")
    return text.replace(before, after, 1)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("output", type=Path, help="new directory for disposable sources and build")
    args = parser.parse_args()
    output = args.output.resolve()
    cargo = Path(os.environ.get("CARGO_HOME", Path.home() / ".cargo"))
    (published,) = (cargo / "registry" / "src").glob("*/masonry-0.5.0")
    spike = Path(__file__).resolve().parents[1]

    output.mkdir(parents=True)
    masonry = output / "masonry"
    project = output / "probe"
    shutil.copytree(published, masonry)
    shutil.copytree(spike / "src", project / "src")
    shutil.copy2(spike / "Cargo.lock", project)
    manifest = (spike / "Cargo.toml").read_text(encoding="utf-8")
    (project / "Cargo.toml").write_text(
        manifest + '\n[patch.crates-io]\nmasonry = { path = "../masonry" }\n',
        encoding="utf-8",
    )

    area = masonry / "src" / "widgets" / "text_area.rs"
    source = area.read_text(encoding="utf-8")
    source = replace_once(
        source, "    placeholder: ArcStr,",
        "    placeholder: ArcStr,\n    labelled_by: Option<WidgetId>,",
    )
    source = replace_once(
        source, '            placeholder: "".into(),',
        '            placeholder: "".into(),\n            labelled_by: None,',
    )
    source = replace_once(
        source, "    /// Check if this text area holds nothing",
        "    /// Set the semantic label for this probe.\n"
        "    pub fn with_labelled_by(mut self, label: WidgetId) -> Self {\n"
        "        self.labelled_by = Some(label);\n"
        "        self\n"
        "    }\n\n"
        "    /// Check if this text area holds nothing",
    )
    source = replace_once(
        source, "        if !self.placeholder.is_empty() {\n            node.set_placeholder",
        "        if let Some(label) = self.labelled_by {\n"
        "            node.set_labelled_by(vec![label.into()]);\n"
        "        }\n"
        "        if !self.placeholder.is_empty() {\n            node.set_placeholder",
    )
    area.write_text(source, encoding="utf-8")

    form = project / "src" / "form.rs"
    source = form.read_text(encoding="utf-8")
    source = replace_once(
        source, "    pub fn build(&self) -> NewWidget<Flex> {",
        '    pub fn build(&self) -> NewWidget<Flex> {\n'
        '        let prompt = Label::new("Username").prepare().with_tag(self.prompt);',
    )
    source = replace_once(
        source, 'TextArea::new_editable("").prepare()',
        'TextArea::new_editable("").with_labelled_by(prompt.id()).prepare()',
    )
    source = replace_once(
        source, '.with_fixed(Label::new("Username").prepare().with_tag(self.prompt))',
        '.with_fixed(prompt)',
    )
    form.write_text(source, encoding="utf-8")
    subprocess.run(["cargo", "build", "--release", "--offline"], cwd=project, check=True)
    print(project / "target" / "release")


if __name__ == "__main__":
    main()
