// SPDX-License-Identifier: MPL-2.0

use masonry::accesskit::{Node, Role};
use masonry::core::{
    AccessCtx, ChildrenIds, EventCtx, LayoutCtx, MeasureCtx, NewWidget, NoAction, PaintCtx,
    PointerButton, PointerEvent, PropertiesMut, PropertiesRef, RegisterCtx, Widget, WidgetMut,
    WidgetPod,
};
use masonry::imaging::Painter;
use masonry::kurbo::{Affine, Axis, Point, Rect, Size, Stroke, Vec2};
use masonry::layout::{AsUnit as _, LenReq, Length};
use masonry::peniko::Color;
use masonry::widgets::Flex;

use crate::form::{AUTHORED, MINIMUM};

#[derive(Clone, Copy, Debug)]
pub enum Gesture {
    Select(Point),
    Pan(Vec2),
}

pub struct Canvas {
    form: WidgetPod<Flex>,
    overlay: WidgetPod<Overlay>,
    runtime_size: Size,
    preview: bool,
}

impl Canvas {
    pub fn new(form: NewWidget<Flex>) -> Self {
        Self {
            form: form
                .with_transform(view_transform(1.0, Vec2::ZERO))
                .disabled(true)
                .to_pod(),
            overlay: Overlay::default().prepare().to_pod(),
            runtime_size: AUTHORED,
            preview: false,
        }
    }

    pub fn set_preview(this: &mut WidgetMut<'_, Self>, preview: bool) {
        this.widget.preview = preview;
        this.ctx
            .get_mut(&mut this.widget.form)
            .ctx
            .set_disabled(!preview);
        this.ctx.set_stashed(&mut this.widget.overlay, preview);
        this.ctx.request_accessibility_update();
        this.ctx.request_layout();
    }

    pub fn set_size(this: &mut WidgetMut<'_, Self>, runtime_size: Size) {
        this.widget.runtime_size = runtime_size;
        this.ctx.request_layout();
    }

    pub fn set_camera(this: &mut WidgetMut<'_, Self>, zoom: f64, pan: Vec2) {
        this.ctx
            .get_mut(&mut this.widget.form)
            .set_transform(view_transform(zoom, pan));
    }

    pub fn set_outline(this: &mut WidgetMut<'_, Self>, viewport_rect: Option<Rect>) {
        let mut overlay = this.ctx.get_mut(&mut this.widget.overlay);
        overlay.widget.outline = viewport_rect;
        overlay.ctx.request_paint_only();
    }
}

fn view_transform(zoom: f64, pan: Vec2) -> Affine {
    Affine::scale(zoom).then_translate(Vec2::new(20.0, 24.0) + pan)
}

impl Widget for Canvas {
    type Action = NoAction;

    fn register_children(&mut self, ctx: &mut RegisterCtx<'_>) {
        ctx.register_child(&mut self.form);
        ctx.register_child(&mut self.overlay);
    }

    fn measure(
        &mut self,
        _: &mut MeasureCtx<'_>,
        _: &PropertiesRef<'_>,
        axis: Axis,
        request: LenReq,
        _: Option<Length>,
    ) -> Length {
        match request {
            LenReq::MinContent => 120.px(),
            LenReq::MaxContent => self.runtime_size.get_coord(axis).px(),
            LenReq::FitContent(length) => length,
        }
    }

    fn layout(&mut self, ctx: &mut LayoutCtx<'_>, _: &PropertiesRef<'_>, size: Size) {
        ctx.set_clip_path(size.to_rect());
        let runtime_size = Size::new(
            self.runtime_size.width.max(MINIMUM.width),
            self.runtime_size.height.max(MINIMUM.height),
        );
        ctx.run_layout(&mut self.form, runtime_size);
        ctx.place_child(&mut self.form, Point::ORIGIN);
        if !ctx.child_is_stashed(&self.overlay) {
            ctx.run_layout(&mut self.overlay, size);
            ctx.place_child(&mut self.overlay, Point::ORIGIN);
        }
    }

    fn paint(&mut self, ctx: &mut PaintCtx<'_>, _: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        painter
            .fill(ctx.border_box(), Color::from_rgb8(22, 29, 38))
            .draw();
    }

    fn accessibility_role(&self) -> Role {
        Role::Group
    }

    fn accessibility(&mut self, _: &mut AccessCtx<'_>, _: &PropertiesRef<'_>, node: &mut Node) {
        node.set_label("Form viewport");
        node.set_clips_children();
        if !self.preview {
            node.set_hidden();
        }
    }

    fn children_ids(&self) -> ChildrenIds {
        [self.form.id(), self.overlay.id()].into_iter().collect()
    }
}

#[derive(Default)]
struct Overlay {
    outline: Option<Rect>,
    last_pan: Option<Point>,
}

impl Widget for Overlay {
    type Action = Gesture;

    fn on_pointer_event(
        &mut self,
        ctx: &mut EventCtx<'_>,
        _: &mut PropertiesMut<'_>,
        event: &PointerEvent,
    ) {
        match event {
            PointerEvent::Down(event) if event.button == Some(PointerButton::Primary) => {
                let local = ctx.local_position(event.state.position);
                ctx.submit_action::<Gesture>(Gesture::Select(ctx.window_transform() * local));
                ctx.set_handled();
            }
            PointerEvent::Down(event) if event.button == Some(PointerButton::Secondary) => {
                self.last_pan = Some(ctx.local_position(event.state.position));
                ctx.capture_pointer();
                ctx.set_handled();
            }
            PointerEvent::Move(event) if self.last_pan.is_some() => {
                let local = ctx.local_position(event.current.position);
                let previous = self.last_pan.replace(local).unwrap();
                ctx.submit_action::<Gesture>(Gesture::Pan(local - previous));
                ctx.set_handled();
            }
            PointerEvent::Up(_) | PointerEvent::Cancel(_) => {
                self.last_pan = None;
            }
            _ => {}
        }
    }

    fn register_children(&mut self, _: &mut RegisterCtx<'_>) {}

    fn measure(
        &mut self,
        _: &mut MeasureCtx<'_>,
        _: &PropertiesRef<'_>,
        _: Axis,
        _: LenReq,
        _: Option<Length>,
    ) -> Length {
        0.px()
    }

    fn layout(&mut self, _: &mut LayoutCtx<'_>, _: &PropertiesRef<'_>, _: Size) {}

    fn paint(&mut self, _: &mut PaintCtx<'_>, _: &PropertiesRef<'_>, painter: &mut Painter<'_>) {
        if let Some(rect) = self.outline {
            painter
                .stroke(rect, &Stroke::new(2.0), Color::from_rgb8(93, 215, 255))
                .draw();
        }
    }

    fn accessibility_role(&self) -> Role {
        Role::GenericContainer
    }

    fn accessibility(&mut self, _: &mut AccessCtx<'_>, _: &PropertiesRef<'_>, node: &mut Node) {
        node.set_hidden();
    }

    fn children_ids(&self) -> ChildrenIds {
        ChildrenIds::new()
    }
}
