// SPDX-License-Identifier: MPL-2.0

use masonry::app::RenderRoot;
use masonry::core::{NewWidget, PropertySet, Widget as _, WidgetTag};
use masonry::kurbo::{Rect, Size};
use masonry::layout::AsUnit as _;
use masonry::peniko::Color;
use masonry::properties::types::CrossAxisAlignment;
use masonry::properties::{Background, Padding};
use masonry::widgets::{Button, Checkbox, Flex, Label, TextArea, TextInput};

pub const AUTHORED: Size = Size::new(480.0, 320.0);
pub const WIDE: Size = Size::new(720.0, 480.0);
pub const MINIMUM: Size = Size::new(260.0, 200.0);

pub struct Form {
    pub root: WidgetTag<Flex>,
    pub prompt: WidgetTag<Label>,
    pub input: WidgetTag<TextInput>,
    pub text: WidgetTag<TextArea<true>>,
    pub remember: WidgetTag<Checkbox>,
    pub connect: WidgetTag<Button>,
    pub status: WidgetTag<Label>,
}

impl Form {
    pub fn new() -> Self {
        Self {
            root: WidgetTag::unique(),
            prompt: WidgetTag::unique(),
            input: WidgetTag::unique(),
            text: WidgetTag::unique(),
            remember: WidgetTag::unique(),
            connect: WidgetTag::unique(),
            status: WidgetTag::unique(),
        }
    }

    pub fn build(&self) -> NewWidget<Flex> {
        let input =
            TextInput::from_text_area(TextArea::new_editable("").prepare().with_tag(self.text))
                .with_placeholder("Username");
        let buttons = Flex::row()
            .cross_axis_alignment(CrossAxisAlignment::Center)
            .with(
                Checkbox::new(false, "Remember username")
                    .prepare()
                    .with_tag(self.remember),
                1.0,
            )
            .with_fixed_spacer(8.px())
            .with_fixed(
                Button::with_text("Connect")
                    .prepare()
                    .with_tag(self.connect),
            );

        Flex::column()
            .cross_axis_alignment(CrossAxisAlignment::Stretch)
            .with_fixed(Label::new("Username").prepare().with_tag(self.prompt))
            .with_fixed_spacer(8.px())
            .with_fixed(input.prepare().with_tag(self.input))
            .with_fixed_spacer(8.px())
            .with_fixed(buttons.prepare())
            .with_fixed_spacer(8.px())
            .with_fixed(Label::new("Ready").prepare().with_tag(self.status))
            .prepare()
            .with_tag(self.root)
            .with_props(
                PropertySet::new()
                    .with(Padding::all(16.px()))
                    .with(Background::Color(Color::from_rgb8(34, 45, 61))),
            )
    }

    pub fn username(&self, root: &RenderRoot) -> String {
        root.get_widget_with_tag(self.text)
            .unwrap()
            .text()
            .to_string()
    }

    pub fn set_status(&self, root: &mut RenderRoot, text: String) {
        root.edit_widget_with_tag(self.status, |mut label| {
            Label::set_text(&mut label, text);
        });
    }

    pub fn bounds(&self, root: &RenderRoot) -> [(&'static str, Rect); 6] {
        macro_rules! entry {
            ($key:literal, $tag:ident) => {{
                let widget = root.get_widget_with_tag(self.$tag).unwrap();
                let ctx = widget.ctx();
                (
                    $key,
                    ctx.window_transform().transform_rect_bbox(ctx.border_box()),
                )
            }};
        }
        [
            entry!("prompt", prompt),
            entry!("username_input", input),
            entry!("remember_check", remember),
            entry!("connect_button", connect),
            entry!("status_label", status),
            entry!("form", root),
        ]
    }
}
