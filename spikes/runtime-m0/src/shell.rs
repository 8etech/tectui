// SPDX-License-Identifier: MPL-2.0

use masonry::app::RenderRoot;
use masonry::core::{NewWidget, PropertySet, Widget as _, WidgetId, WidgetTag};
use masonry::kurbo::{Size, Vec2};
use masonry::layout::AsUnit as _;
use masonry::properties::Padding;
use masonry::properties::types::CrossAxisAlignment;
use masonry::widgets::{Button, Flex, Label, SizedBox};

use crate::canvas::{Canvas, Gesture};
use crate::form::{AUTHORED, Form, WIDE};

pub struct Shell {
    pub canvas: WidgetTag<Canvas>,
    pub preview: bool,
    pub zoom: f64,
    pub pan: Vec2,
    pub size: Size,
    pub selected: Option<&'static str>,
    tools: WidgetTag<Label>,
    mode: WidgetTag<Label>,
    inspector: WidgetTag<Label>,
    design: WidgetTag<Button>,
    preview_button: WidgetTag<Button>,
    home: WidgetTag<Button>,
    view: WidgetTag<Button>,
    zoom_button: WidgetTag<Button>,
    size_button: WidgetTag<Button>,
    reset: WidgetTag<Button>,
    nodes: [WidgetTag<Button>; 5],
}

const NODES: [(&str, &str); 5] = [
    ("prompt", "Username label"),
    ("username_input", "Username input"),
    ("remember_check", "Remember checkbox"),
    ("connect_button", "Connect button"),
    ("status_label", "Status label"),
];

impl Shell {
    pub fn new() -> Self {
        Self {
            canvas: WidgetTag::unique(),
            preview: false,
            zoom: 1.0,
            pan: Vec2::ZERO,
            size: AUTHORED,
            selected: None,
            tools: WidgetTag::unique(),
            mode: WidgetTag::unique(),
            inspector: WidgetTag::unique(),
            design: WidgetTag::unique(),
            preview_button: WidgetTag::unique(),
            home: WidgetTag::unique(),
            view: WidgetTag::unique(),
            zoom_button: WidgetTag::unique(),
            size_button: WidgetTag::unique(),
            reset: WidgetTag::unique(),
            nodes: std::array::from_fn(|_| WidgetTag::unique()),
        }
    }

    pub fn build(&self, form: &Form) -> NewWidget<Flex> {
        let button = |text, tag| Button::with_text(text).prepare().with_tag(tag);
        let ribbon = Flex::row()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .with_fixed(button("Home", self.home))
            .with_fixed(button("View", self.view))
            .with_fixed_spacer(20.px())
            .with_fixed(button("Design", self.design))
            .with_fixed(button("Preview", self.preview_button))
            .with_fixed_spacer(12.px())
            .with_fixed(Label::new("Design mode").prepare().with_tag(self.mode));
        let context = Flex::row()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .with_fixed(
                Label::new("Home tools: select a form object")
                    .prepare()
                    .with_tag(self.tools),
            )
            .with_spacer(1.0)
            .with_fixed(button("Toggle zoom", self.zoom_button))
            .with_fixed(button("Resize form", self.size_button))
            .with_fixed(button("Reset camera", self.reset));

        let mut hierarchy = Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(Label::new("Hierarchy").prepare())
            .with_fixed(Label::new("Connection Form").prepare());
        for ((_, title), tag) in NODES.into_iter().zip(self.nodes) {
            hierarchy = hierarchy.with_fixed(button(title, tag));
        }
        let inspector = Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(Label::new("Property inspector").prepare())
            .with_fixed(
                Label::new("No selection")
                    .prepare()
                    .with_tag(self.inspector),
            );
        let body = Flex::row()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(SizedBox::new(hierarchy.prepare()).width(148.px()).prepare())
            .with(
                Canvas::new(form.build()).prepare().with_tag(self.canvas),
                1.0,
            )
            .with_fixed(SizedBox::new(inspector.prepare()).width(180.px()).prepare());
        Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(ribbon.prepare())
            .with_fixed(context.prepare())
            .with_fixed_spacer(8.px())
            .with(body.prepare(), 1.0)
            .prepare()
            .with_props(PropertySet::new().with(Padding::all(8.px())))
    }

    pub fn button(&mut self, root: &mut RenderRoot, form: &Form, source: WidgetId) -> bool {
        let is = |tag: WidgetTag<Button>| {
            root.get_widget_with_tag(tag)
                .is_some_and(|widget| widget.id() == source)
        };
        if is(self.design) || is(self.preview_button) {
            let preview = is(self.preview_button);
            self.set_mode(root, preview);
        } else if is(self.zoom_button) {
            self.zoom = if self.zoom == 1.0 { 1.25 } else { 1.0 };
            self.camera(root);
        } else if is(self.reset) {
            self.zoom = 1.0;
            self.pan = Vec2::ZERO;
            self.camera(root);
        } else if is(self.size_button) {
            self.size = if self.size == AUTHORED {
                WIDE
            } else {
                AUTHORED
            };
            root.edit_widget_with_tag(self.canvas, |mut canvas| {
                Canvas::set_size(&mut canvas, self.size)
            });
        } else if is(self.home) || is(self.view) {
            let text = if is(self.home) {
                "Home tools: select a form object"
            } else {
                "View tools: zoom, resize and pan"
            };
            Self::label(root, self.tools, text);
        } else if let Some(index) = self.nodes.iter().position(|&tag| is(tag)) {
            self.selected = Some(NODES[index].0);
        } else {
            return false;
        }
        self.refresh(root, form);
        true
    }

    pub fn set_mode(&mut self, root: &mut RenderRoot, preview: bool) {
        self.preview = preview;
        root.edit_widget_with_tag(self.canvas, |mut canvas| {
            Canvas::set_preview(&mut canvas, preview)
        });
        let focus = root
            .get_widget_with_tag(if preview {
                self.preview_button
            } else {
                self.design
            })
            .map(|widget| widget.id());
        root.focus_on(focus);
        Self::label(
            root,
            self.mode,
            if preview {
                "Preview mode"
            } else {
                "Design mode"
            },
        );
        println!("mode {}", if preview { "preview" } else { "design" });
    }

    pub fn gesture(&mut self, root: &mut RenderRoot, form: &Form, gesture: Gesture) {
        if self.preview {
            return;
        }
        match gesture {
            Gesture::Select(point) => {
                self.selected = form
                    .bounds(root)
                    .into_iter()
                    .find(|(_, bounds)| bounds.contains(point))
                    .map(|(key, _)| key);
                println!("design_select point={point:?} key={:?}", self.selected);
            }
            Gesture::Pan(delta) => {
                self.pan += delta;
                self.camera(root);
            }
        }
        self.refresh(root, form);
    }

    fn camera(&self, root: &mut RenderRoot) {
        root.edit_widget_with_tag(self.canvas, |mut canvas| {
            Canvas::set_camera(&mut canvas, self.zoom, self.pan);
        });
        println!("camera zoom={} pan={:?}", self.zoom, self.pan);
    }

    fn refresh(&self, root: &mut RenderRoot, form: &Form) {
        let selected = form
            .bounds(root)
            .into_iter()
            .find(|(key, _)| Some(*key) == self.selected);
        let canvas = root.get_widget_with_tag(self.canvas).unwrap();
        let to_canvas = canvas.ctx().window_transform().inverse();
        root.edit_widget_with_tag(self.canvas, |mut canvas| {
            Canvas::set_outline(
                &mut canvas,
                selected.map(|(_, bounds)| to_canvas.transform_rect_bbox(bounds)),
            );
        });
        let details = selected.map_or_else(
            || "No selection".to_owned(),
            |(key, bounds)| {
                format!(
                    "{key}\n{:.1} × {:.1} logical",
                    bounds.width() / self.zoom,
                    bounds.height() / self.zoom
                )
            },
        );
        Self::label(root, self.inspector, &details);
    }

    fn label(root: &mut RenderRoot, tag: WidgetTag<Label>, text: &str) {
        root.edit_widget_with_tag(tag, |mut label| Label::set_text(&mut label, text));
    }
}
