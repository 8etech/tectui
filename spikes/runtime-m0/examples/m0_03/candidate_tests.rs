// SPDX-License-Identifier: MPL-2.0

use masonry::accesskit::Role;
use masonry::theme::default_property_set;
use masonry::widgets::{Flex, TextArea};
use masonry_testing::TestHarness;

use crate::canvas::Canvas;
use crate::form::Form;
use crate::shell::Shell;

fn verify_name_lifecycle(harness: &mut TestHarness<Flex>, form: &Form) {
    let label_id = harness.get_widget(form.prompt).id();
    let edit_id = harness.get_widget(form.text).id();
    harness.redraw();

    for (checked, expected) in [
        (false, "Username"),
        (true, "Account name"),
        (false, "Username"),
    ] {
        form.set_probe_prompt(harness.render_root(), checked);
        harness.redraw();
        let edit = harness
            .access_node(form.text)
            .expect("editable accessibility node");
        assert_eq!(edit.role(), Role::TextInput);
        assert!(edit.labelled_by().next().is_some());
        assert_eq!(edit.label().as_deref(), Some(expected));
        assert_eq!(harness.get_widget(form.text).id(), edit_id);
    }

    harness.edit_widget(form.text, |mut edit| {
        TextArea::set_labelled_by(&mut edit, None)
    });
    harness.redraw();
    let edit = harness.access_node(form.text).unwrap();
    assert!(edit.labelled_by().next().is_none());
    assert!(edit.label().is_none());
    harness.edit_widget(form.text, |mut edit| {
        TextArea::set_labelled_by(&mut edit, Some(label_id))
    });
    harness.redraw();
    assert_eq!(
        harness.access_node(form.text).unwrap().label().as_deref(),
        Some("Username"),
    );
    assert_eq!(harness.get_widget(form.text).id(), edit_id);
}

#[test]
fn standalone_edit_relation_tracks_label_replacement_and_clearing() {
    let form = Form::new();
    let mut harness =
        TestHarness::create_with_size(default_property_set(), form.build(), (480, 320));
    verify_name_lifecycle(&mut harness, &form);
}

#[test]
fn hosted_edit_relation_tracks_label_replacement_and_clearing() {
    let form = Form::new();
    let shell = Shell::new();
    let mut harness =
        TestHarness::create_with_size(default_property_set(), shell.build(&form), (1060, 650));
    harness.edit_widget(shell.canvas, |mut canvas| {
        Canvas::set_preview(&mut canvas, true)
    });
    verify_name_lifecycle(&mut harness, &form);
}
