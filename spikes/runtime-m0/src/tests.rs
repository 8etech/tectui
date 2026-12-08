// SPDX-License-Identifier: MPL-2.0

use masonry::accesskit::Role;
use masonry::core::{Ime, PointerButton, TextEvent, WindowEvent};
use masonry::dpi::PhysicalSize;
use masonry::kurbo::{Point, Rect, Vec2};
use masonry::theme::default_property_set;
use masonry::widgets::{ButtonPress, Flex, TextArea};
use masonry_testing::{TestHarness, TestHarnessParams};

use crate::canvas::{Canvas, Gesture};
use crate::form::{Form, MINIMUM, WIDE};
use crate::shell::Shell;

fn click(harness: &mut TestHarness<Flex>, point: Point) {
    harness.mouse_move(point);
    harness.mouse_button_press(Some(PointerButton::Primary));
    harness.mouse_button_release(Some(PointerButton::Primary));
}

fn close_rect(actual: Rect, expected: Rect) {
    for (actual, expected) in [
        (actual.x0, expected.x0),
        (actual.y0, expected.y0),
        (actual.x1, expected.x1),
        (actual.y1, expected.y1),
    ] {
        assert!((actual - expected).abs() < 0.01, "{actual} != {expected}");
    }
}

#[test]
fn matching_geometry_on_resize_and_camera_changes() {
    let form_a = Form::new();
    let form_b = Form::new();
    let shell = Shell::new();
    let mut standalone =
        TestHarness::create_with_size(default_property_set(), form_a.build(), (480, 320));
    let mut hosted = TestHarness::create_with(
        default_property_set(),
        shell.build(&form_b),
        TestHarnessParams::default()
            .with_size((1080, 650))
            .with_scale(1.5),
    );
    hosted.edit_widget(shell.canvas, |mut viewport| {
        Canvas::set_preview(&mut viewport, true);
        Canvas::set_camera(&mut viewport, 1.25, Vec2::new(17.0, -9.0));
    });

    for (width, height) in [(480_u32, 320_u32), (720, 480)] {
        if width == 720 {
            standalone.process_window_event(WindowEvent::Resize(PhysicalSize::new(width, height)));
            hosted.edit_widget(shell.canvas, |mut viewport| {
                Canvas::set_size(&mut viewport, WIDE)
            });
        }
        let normal = form_a.bounds(standalone.render_root());
        let transformed = form_b.bounds(hosted.render_root());
        let form = hosted.get_widget(form_b.root);
        let ctx = form.ctx();
        let inverse = ctx.window_transform().inverse();
        let border_origin = ctx.border_box().origin().to_vec2();
        for ((key_a, rect_a), (key_b, rect_b)) in normal.into_iter().zip(transformed) {
            assert_eq!(key_a, key_b);
            close_rect(inverse.transform_rect_bbox(rect_b) - border_origin, rect_a);
        }
        assert_eq!(form.ctx().border_box().size().width, f64::from(width));
        hosted.redraw();
        let bounds = hosted
            .access_node(form_b.connect)
            .unwrap()
            .bounding_box()
            .unwrap();
        let window_bounds = form_b.bounds(hosted.render_root())[3].1;
        close_rect(
            Rect::new(bounds.x0, bounds.y0, bounds.x1, bounds.y1),
            masonry::kurbo::Affine::scale(1.5).transform_rect_bbox(window_bounds),
        );
    }
    let image = hosted.render();
    assert_eq!(image.dimensions(), (1620, 975));
    hosted.edit_widget(shell.canvas, |mut viewport| {
        Canvas::set_size(&mut viewport, masonry::kurbo::Size::new(180.0, 100.0));
    });
    assert_eq!(
        hosted.get_widget(form_b.root).ctx().border_box().size(),
        MINIMUM
    );
}

#[test]
fn preview_raster_matches_standalone_at_the_same_size_and_scale() {
    let form_a = Form::new();
    let form_b = Form::new();
    let shell = Shell::new();
    let mut standalone =
        TestHarness::create_with_size(default_property_set(), form_a.build(), (480, 320));
    let mut hosted =
        TestHarness::create_with_size(default_property_set(), shell.build(&form_b), (1080, 650));
    hosted.edit_widget(shell.canvas, |mut viewport| {
        Canvas::set_preview(&mut viewport, true);
    });
    let origin = form_b.bounds(hosted.render_root())[5].1.origin();
    assert_eq!(origin.x.fract(), 0.0);
    assert_eq!(origin.y.fract(), 0.0);
    let expected = standalone.render();
    let actual = hosted.render();
    let mut maximum_delta = 0;
    let mut different_pixels = 0;
    for (x, y, pixel) in expected.enumerate_pixels() {
        let hosted_pixel = actual.get_pixel(origin.x as u32 + x, origin.y as u32 + y);
        different_pixels += usize::from(pixel != hosted_pixel);
        for (a, b) in pixel.0.into_iter().zip(hosted_pixel.0) {
            maximum_delta = maximum_delta.max(a.abs_diff(b));
        }
    }
    assert!(
        maximum_delta <= 2 && different_pixels <= 300,
        "{different_pixels} pixels different, maximum channel delta {maximum_delta}"
    );
}

#[test]
fn design_intercepts_and_preview_dispatches_transformed_pointer_actions() {
    let form = Form::new();
    let mut shell = Shell::new();
    let mut harness = TestHarness::create_with(
        default_property_set(),
        shell.build(&form),
        TestHarnessParams::default()
            .with_size((1080, 650))
            .with_scale(1.5),
    );
    harness.edit_widget(shell.canvas, |mut viewport| {
        Canvas::set_camera(&mut viewport, 1.25, Vec2::new(-30.0, 16.0));
    });
    let point = form.bounds(harness.render_root())[3].1.center();
    click(&mut harness, point);
    let (gesture, _) = harness.pop_action::<Gesture>().expect("Design gesture");
    shell.gesture(harness.render_root(), &form, gesture);
    assert_eq!(shell.selected, Some("connect_button"));
    assert!(harness.pop_action::<ButtonPress>().is_none());
    assert!(harness.get_widget(form.connect).ctx().is_disabled());

    harness.mouse_move(point);
    harness.mouse_button_press(Some(PointerButton::Secondary));
    let capture = harness.render_root().pointer_capture_target();
    assert!(capture.is_some());
    harness.mouse_move(point + Vec2::new(-8.0, -10.0));
    assert_eq!(harness.render_root().pointer_capture_target(), capture);
    assert!(matches!(
        harness.pop_action::<Gesture>().unwrap().0,
        Gesture::Pan(_)
    ));
    harness.mouse_button_release(Some(PointerButton::Secondary));
    assert_eq!(harness.render_root().pointer_capture_target(), None);

    shell.set_mode(harness.render_root(), true);
    let point = form.bounds(harness.render_root())[3].1.center();
    click(&mut harness, point);
    assert_eq!(
        harness.pop_action::<ButtonPress>().unwrap().1,
        harness.get_widget(form.connect).id()
    );
    assert!(harness.pop_action::<ButtonPress>().is_none());

    // Panning the button out through the canvas's left clip must not activate it.
    harness.edit_widget(shell.canvas, |mut viewport| {
        Canvas::set_camera(&mut viewport, 1.25, Vec2::new(-550.0, 16.0));
    });
    let point = form.bounds(harness.render_root())[3].1.center();
    let canvas = harness.get_widget(shell.canvas);
    assert!(
        point.x
            < canvas
                .ctx()
                .window_transform()
                .transform_rect_bbox(canvas.ctx().border_box())
                .x0
    );
    click(&mut harness, point);
    // The point may hit another shell button. Only the form action is forbidden.
    let connect_id = harness.get_widget(form.connect).id();
    while let Some((_, source)) = harness.pop_action::<ButtonPress>() {
        assert_ne!(source, connect_id);
    }
}

#[test]
fn focus_text_selection_and_accessibility_survive_an_unrelated_update() {
    let form = Form::new();
    let mut harness =
        TestHarness::create_with_size(default_property_set(), form.build(), (480, 320));
    harness.press_tab_key(false);
    let id = harness.get_widget(form.text).id();
    assert_eq!(harness.render_root().focused_widget(), Some(id));
    harness.press_tab_key(false);
    assert_eq!(
        harness.render_root().focused_widget(),
        Some(harness.get_widget(form.remember).id())
    );
    harness.press_tab_key(true);
    assert_eq!(harness.render_root().focused_widget(), Some(id));

    let text = "e\u{301}👩‍💻";
    harness.keyboard_type_chars(text);
    harness.edit_widget(form.text, |mut text_area| {
        TextArea::select_byte_range(&mut text_area, 0, "e\u{301}".len());
    });
    form.set_status(harness.render_root(), "Updated outside input".to_owned());
    assert_eq!(harness.get_widget(form.text).id(), id);
    assert_eq!(harness.render_root().focused_widget(), Some(id));
    assert_eq!(form.username(harness.render_root()), text);
    harness.keyboard_type_chars("X");
    assert_eq!(form.username(harness.render_root()), "X👩‍💻");
    harness.process_text_event(TextEvent::Ime(Ime::Preedit("か".to_owned(), Some((3, 3)))));
    assert_eq!(form.username(harness.render_root()), "X👩‍💻");
    harness.process_text_event(TextEvent::Ime(Ime::Preedit(String::new(), None)));
    harness.process_text_event(TextEvent::Ime(Ime::Commit("か".to_owned())));
    assert_eq!(form.username(harness.render_root()), "Xか👩‍💻");
    while harness
        .pop_action::<masonry::widgets::TextAction>()
        .is_some()
    {}

    let (_, access) = harness.redraw();
    let node = access
        .nodes
        .iter()
        .find(|(node, _)| node.0 == id.to_raw())
        .unwrap();
    assert_eq!(node.1.role(), Role::TextInput);
    assert_eq!(node.1.placeholder(), Some("Username"));
    assert_eq!(
        harness.access_node(form.remember).unwrap().role(),
        Role::CheckBox
    );
    assert_eq!(
        harness
            .access_node(form.connect)
            .unwrap()
            .label()
            .as_deref(),
        Some("Connect")
    );
    harness.accessibility_click_on(form.connect);
    harness.mouse_move((2.0, 2.0));
    assert_eq!(
        harness.pop_action::<ButtonPress>().unwrap().1,
        harness.get_widget(form.connect).id()
    );
}

#[test]
fn clipped_accessibility_keeps_semantics_and_distinguishes_visible_geometry() {
    let form = Form::new();
    let mut shell = Shell::new();
    let mut harness = TestHarness::create_with(
        default_property_set(),
        shell.build(&form),
        TestHarnessParams::default()
            .with_size((1080, 650))
            .with_scale(1.5),
    );
    shell.set_mode(harness.render_root(), true);
    let clip = harness.get_widget(shell.canvas);
    let clip = clip
        .ctx()
        .window_transform()
        .transform_rect_bbox(clip.ctx().border_box());
    let id = harness.get_widget(form.connect).id();

    harness.edit_widget(shell.canvas, |mut canvas| {
        Canvas::set_camera(&mut canvas, 1.25, Vec2::ZERO);
    });
    let zoomed = form.bounds(harness.render_root())[3].1;
    let cases = [
        (1.0, 0.0, 1.0),
        (1.25, 0.0, 1.0),
        (1.25, clip.x1 - zoomed.center().x, 0.5),
        (1.25, clip.x1 - zoomed.x0 + 12.0, 0.0),
    ];
    for (zoom, pan, visible_fraction) in cases {
        harness.edit_widget(shell.canvas, |mut canvas| {
            Canvas::set_camera(&mut canvas, zoom, Vec2::new(pan, 0.0));
        });
        harness.redraw();
        assert!(harness.access_node(shell.canvas).unwrap().clips_children());
        let connect = harness.access_node(form.connect).unwrap();
        let a11y = connect.bounding_box().unwrap();
        let (_, full) = form.bounds(harness.render_root())[3];
        let visible = full.intersect(clip);
        close_rect(
            Rect::new(a11y.x0, a11y.y0, a11y.x1, a11y.y1),
            masonry::kurbo::Affine::scale(1.5).transform_rect_bbox(full),
        );
        assert!((visible.width() / full.width() - visible_fraction).abs() < 0.06);
        assert_eq!(harness.get_widget(form.connect).id(), id);
        if visible.width() > 0.0 {
            click(&mut harness, visible.center());
            assert_eq!(harness.pop_action::<ButtonPress>().unwrap().1, id);
        } else {
            click(&mut harness, full.center());
            while let Some((_, source)) = harness.pop_action::<ButtonPress>() {
                assert_ne!(source, id);
            }
        }
    }
    harness.focus_on(form.remember);
    harness.press_tab_key(false);
    assert_eq!(harness.render_root().focused_widget(), Some(id));
    harness.accessibility_click_on(form.connect);
    harness.mouse_move((2.0, 2.0));
    assert_eq!(harness.pop_action::<ButtonPress>().unwrap().1, id);
}

#[test]
fn synthetic_preedit_is_excluded_from_value_and_focus_returns_to_shell() {
    let form = Form::new();
    let mut shell = Shell::new();
    let mut harness = TestHarness::create_with(
        default_property_set(),
        shell.build(&form),
        TestHarnessParams::default()
            .with_size((1080, 650))
            .with_scale(1.5),
    );
    shell.set_mode(harness.render_root(), true);
    harness.focus_on(form.text);
    harness.keyboard_type_chars("seed");
    let caret = harness.ime_rect();
    assert!(caret.1.height > 0.0);
    harness.edit_widget(shell.canvas, |mut canvas| {
        Canvas::set_camera(&mut canvas, 1.25, Vec2::new(14.0, 5.0));
    });
    let moved_caret = harness.ime_rect();
    assert!(moved_caret.0.x > caret.0.x);
    assert!(moved_caret.1.height > caret.1.height);

    harness.process_text_event(TextEvent::Ime(Ime::Preedit("に".to_owned(), Some((3, 3)))));
    assert_eq!(form.username(harness.render_root()), "seed");
    harness.process_text_event(TextEvent::Ime(Ime::Preedit(String::new(), None)));
    assert_eq!(form.username(harness.render_root()), "seed");
    harness.process_text_event(TextEvent::Ime(Ime::Preedit("か".to_owned(), Some((3, 3)))));
    let text_id = harness.get_widget(form.text).id();
    shell.set_mode(harness.render_root(), false);
    assert_ne!(harness.render_root().focused_widget(), Some(text_id));
    assert_eq!(form.username(harness.render_root()), "seed");
}
