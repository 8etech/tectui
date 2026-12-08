// SPDX-License-Identifier: MPL-2.0

//! Minimal published-Masonry reproduction for the unnamed Edit.

use masonry::core::Widget as _;
use masonry::dpi::LogicalSize;
use masonry::theme::default_property_set;
use masonry::widgets::{Flex, Label, TextInput};
use masonry_winit::app::{AppDriver, DriverCtx, NewWindow, WindowId};
use masonry_winit::winit::window::Window;

struct Driver;

impl AppDriver for Driver {
    fn on_action(
        &mut self,
        _: WindowId,
        _: &mut DriverCtx<'_>,
        _: masonry::core::WidgetId,
        _: masonry::core::ErasedAction,
    ) {
    }
}

fn main() -> Result<(), masonry_winit::winit::error::EventLoopError> {
    let form = Flex::column()
        .with_fixed(Label::new("Username").prepare())
        .with_fixed(TextInput::new("").with_placeholder("Username").prepare());
    let window = Window::default_attributes()
        .with_title("Masonry Username probe")
        .with_inner_size(LogicalSize::new(360.0, 180.0));
    masonry_winit::app::run(
        vec![NewWindow::new(window, form.prepare().erased())],
        Driver,
        default_property_set(),
    )
}
