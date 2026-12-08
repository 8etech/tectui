// SPDX-License-Identifier: MPL-2.0

use std::error::Error;
use std::time::Instant;

use masonry::core::{ErasedAction, WidgetId};
use masonry::dpi::LogicalSize;
use masonry::theme::default_property_set;
use masonry::widgets::{ButtonPress, Checkbox, CheckboxToggled};
use masonry_winit::app::{
    AppDriver, DriverCtx, EventLoop, MasonryState, MasonryUserEvent, NewWindow, WgpuContext,
    WindowId,
};
use masonry_winit::winit::application::ApplicationHandler;
use masonry_winit::winit::event::{DeviceEvent, DeviceId, StartCause, WindowEvent};
use masonry_winit::winit::event_loop::{ActiveEventLoop, ControlFlow};
use masonry_winit::winit::raw_window_handle::{HasDisplayHandle, RawDisplayHandle};
use masonry_winit::winit::window::{Window, WindowId as HandleId};

use crate::canvas::Gesture;
use crate::form::{AUTHORED, Form, MINIMUM};
use crate::shell::Shell;

struct Driver {
    form: Form,
    shell: Option<Shell>,
    count: u32,
}

impl AppDriver for Driver {
    fn on_wgpu_ready(&mut self, wgpu: &WgpuContext<'_>) {
        let adapter = wgpu.adapter.get_info();
        println!(
            "adapter {:?} backend={:?} driver={:?}",
            adapter.name, adapter.backend, adapter.driver
        );
    }

    fn on_action(
        &mut self,
        window: WindowId,
        ctx: &mut DriverCtx<'_>,
        id: WidgetId,
        action: ErasedAction,
    ) {
        let root = ctx.render_root(window);
        if let Some(shell) = &mut self.shell {
            if let Some(gesture) = action.downcast_ref::<Gesture>() {
                shell.gesture(root, &self.form, *gesture);
                return;
            }
            if action.is::<ButtonPress>() && shell.button(root, &self.form, id) {
                return;
            }
            if !shell.preview {
                println!("design_blocked action={action:?}");
                return;
            }
        }
        if action.is::<ButtonPress>()
            && root.get_widget_with_tag(self.form.connect).unwrap().id() == id
        {
            self.count += 1;
            let username = self.form.username(root);
            self.form
                .set_status(root, format!("Submitted {username:?}"));
            let destination = if self.shell.is_some() {
                "preview_mock"
            } else {
                "standalone_fixture"
            };
            let utf8 = username
                .as_bytes()
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect::<String>();
            println!(
                "connect destination={destination} count={} utf8={utf8} text={username:?}",
                self.count
            );
        }
        if let Some(checked) = action.downcast_ref::<CheckboxToggled>() {
            root.edit_widget_with_tag(self.form.remember, |mut checkbox| {
                Checkbox::set_checked(&mut checkbox, checked.0);
            });
            println!("remember {}", checked.0);
        }
    }
}

struct Runner {
    state: MasonryState,
    driver: Driver,
    start: Instant,
    frames: u64,
    geometry: String,
    frame_state: String,
}

impl ApplicationHandler<MasonryUserEvent> for Runner {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        self.state.handle_resumed(event_loop, &mut self.driver);
    }

    fn suspended(&mut self, event_loop: &ActiveEventLoop) {
        self.state.handle_suspended(event_loop);
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, id: HandleId, event: WindowEvent) {
        let redraw = matches!(event, WindowEvent::RedrawRequested);
        match &event {
            WindowEvent::Ime(event) => println!("os_ime {event:?}"),
            WindowEvent::ScaleFactorChanged { scale_factor, .. } => println!("dpi {scale_factor}"),
            WindowEvent::Resized(size) => {
                println!("physical_resize {}x{}", size.width, size.height)
            }
            WindowEvent::Focused(focused) => println!("os_focus {focused}"),
            WindowEvent::MouseInput { state, button, .. } => {
                println!("os_pointer_button {state:?} {button:?}")
            }
            WindowEvent::CursorMoved { position, .. } => {
                println!("os_pointer_position {} {}", position.x, position.y)
            }
            _ => {}
        }
        let before = Instant::now();
        self.state
            .handle_window_event(event_loop, id, event, &mut self.driver);
        if redraw {
            self.frames += 1;
            println!(
                "redraw {} elapsed_ms={} handler_us={}",
                self.frames,
                self.start.elapsed().as_millis(),
                before.elapsed().as_micros()
            );
            if let Some(root) = self.state.roots().next()
                && root.get_widget_with_tag(self.driver.form.root).is_some()
            {
                let viewport = self.driver.shell.as_ref().map(|shell| {
                    let canvas = root.get_widget_with_tag(shell.canvas).unwrap();
                    let cx = canvas.ctx();
                    cx.window_transform().transform_rect_bbox(cx.border_box())
                });
                if let Some(clip) = viewport {
                    let bounds = self.driver.form.bounds(root)[3].1;
                    println!(
                        "connect_geometry unclipped={bounds:?} visible={:?}",
                        bounds.intersect(clip)
                    );
                }
                let geometry = format!(
                    "geometry scale={} viewport={viewport:?} {:?}",
                    root.scale_factor(),
                    self.driver.form.bounds(root)
                );
                if geometry != self.geometry {
                    println!("{geometry}");
                    self.geometry = geometry;
                }
                let physical = root.size();
                let scale = root.scale_factor();
                let logical = physical.to_logical::<f64>(scale);
                let (mode, zoom, pan) = self.driver.shell.as_ref().map_or(
                    ("standalone", 1.0, masonry::kurbo::Vec2::ZERO),
                    |shell| {
                        (
                            if shell.preview { "preview" } else { "design" },
                            shell.zoom,
                            shell.pan,
                        )
                    },
                );
                let frame_state = format!(
                    "frame_state mode={mode} logical={}x{} physical={}x{} scale={scale} zoom={zoom} pan={},{} focus={:?} actions={}",
                    logical.width,
                    logical.height,
                    physical.width,
                    physical.height,
                    pan.x,
                    pan.y,
                    root.focused_widget(),
                    self.driver.count,
                );
                if frame_state != self.frame_state {
                    println!("{frame_state}");
                    self.frame_state = frame_state;
                }
            }
        }
    }

    fn device_event(&mut self, event_loop: &ActiveEventLoop, id: DeviceId, event: DeviceEvent) {
        self.state
            .handle_device_event(event_loop, id, event, &mut self.driver);
    }

    fn user_event(&mut self, event_loop: &ActiveEventLoop, event: MasonryUserEvent) {
        if let MasonryUserEvent::AccessKit(_, event) = &event {
            println!("os_access {event:?}");
        }
        self.state
            .handle_user_event(event_loop, event, &mut self.driver);
    }

    fn about_to_wait(&mut self, event_loop: &ActiveEventLoop) {
        self.state.handle_about_to_wait(event_loop);
        event_loop.set_control_flow(
            self.state
                .next_timer_wakeup()
                .map_or(ControlFlow::Wait, ControlFlow::WaitUntil),
        );
    }

    fn new_events(&mut self, event_loop: &ActiveEventLoop, cause: StartCause) {
        self.state
            .handle_new_events(event_loop, cause, &mut self.driver);
    }

    fn exiting(&mut self, event_loop: &ActiveEventLoop) {
        self.state.handle_exiting(event_loop);
    }

    fn memory_warning(&mut self, event_loop: &ActiveEventLoop) {
        self.state.handle_memory_warning(event_loop);
    }
}

pub fn run(hosted: bool) -> Result<(), Box<dyn Error>> {
    let form = Form::new();
    let shell = hosted.then(Shell::new);
    let root = match &shell {
        Some(shell) => shell.build(&form),
        None => form.build(),
    };
    let (title, size, minimum) = if hosted {
        ("TectUI M0 - Hosted", (1060.0, 650.0), (650.0, 300.0))
    } else {
        (
            "TectUI M0 - Standalone",
            (AUTHORED.width, AUTHORED.height),
            (MINIMUM.width, MINIMUM.height),
        )
    };
    let attributes = Window::default_attributes()
        .with_title(title)
        .with_resizable(true)
        .with_inner_size(LogicalSize::<f64>::from(size))
        .with_min_inner_size(LogicalSize::<f64>::from(minimum));
    let event_loop = EventLoop::with_user_event().build()?;
    let backend = match event_loop.display_handle()?.as_raw() {
        RawDisplayHandle::Windows(_) => "windows",
        RawDisplayHandle::Wayland(_) => "wayland",
        RawDisplayHandle::Xlib(_) | RawDisplayHandle::Xcb(_) => "x11",
        RawDisplayHandle::AppKit(_) => "macos",
        _ => "other",
    };
    println!("platform_backend={backend}");
    let mut runner = Runner {
        state: MasonryState::new::<imaging_vello::VelloRenderer>(
            event_loop.create_proxy(),
            event_loop.owned_display_handle(),
            vec![NewWindow::new(attributes, root.erased())],
            default_property_set(),
        ),
        driver: Driver {
            form,
            shell,
            count: 0,
        },
        start: Instant::now(),
        frames: 0,
        geometry: String::new(),
        frame_state: String::new(),
    };
    println!("started {title}");
    event_loop.run_app(&mut runner)?;
    Ok(())
}
