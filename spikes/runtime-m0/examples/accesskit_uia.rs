// SPDX-License-Identifier: MPL-2.0

//! Independent provider probe. Uses AccessKit and winit directly.

use accesskit::{Action, Affine, Node, NodeId, Rect, Role, TreeId, TreeInfo, TreeUpdate, Vec2};
use accesskit_winit::{Adapter, Event, WindowEvent as AccessEvent};
use winit::application::ApplicationHandler;
use winit::dpi::PhysicalSize;
use winit::event::WindowEvent;
use winit::event_loop::{ActiveEventLoop, EventLoop, EventLoopProxy};
use winit::window::{Window, WindowId};

fn clip(right: f64) -> Node {
    let mut clip = Node::new(Role::Group);
    clip.set_label(if right > 110. {
        "Widened viewport"
    } else {
        "Narrow viewport"
    });
    clip.set_bounds(Rect::new(10., 10., right, 100.));
    clip.set_children(vec![NodeId(9)]);
    clip.set_clips_children();
    clip
}

fn contents(pan: f64) -> Node {
    let mut contents = Node::new(Role::GenericContainer);
    contents.set_children(vec![NodeId(6), NodeId(7), NodeId(8)]);
    contents.set_transform(Affine::translate(Vec2::new(pan, 0.)));
    contents
}

// Only ancestors are sent during these steps. The last pan is an exact no-op.
const TRANSITIONS: [(f64, f64); 6] = [
    (150., 0.),
    (130., 0.),
    (180., 0.),
    (180., 45.),
    (180., 0.),
    (180., 0.),
];

fn initial_tree(right: f64) -> TreeUpdate {
    let mut root = Node::new(Role::Window);
    root.set_children(vec![NodeId(2), NodeId(3), NodeId(4), NodeId(5)]);
    let mut label = Node::new(Role::Label);
    label.set_value("Username");
    let mut placeholder = Node::new(Role::TextInput);
    placeholder.set_placeholder("Placeholder only");
    let mut named = Node::new(Role::TextInput);
    named.set_labelled_by(vec![NodeId(2)]);
    let button = |name, left, right| {
        let mut node = Node::new(Role::Button);
        node.set_label(name);
        node.set_bounds(Rect::new(left, 30., right, 60.));
        node.add_action(Action::Click);
        node
    };
    TreeUpdate {
        tree_id: TreeId::ROOT,
        nodes: vec![
            (NodeId(1), root),
            (NodeId(2), label),
            (NodeId(3), placeholder),
            (NodeId(4), named),
            (NodeId(5), clip(right)),
            (NodeId(6), button("Fully visible", 20., 50.)),
            (NodeId(7), button("Partially clipped", 90., 130.)),
            (NodeId(8), button("Fully clipped", 140., 170.)),
            (NodeId(9), contents(0.)),
        ],
        tree: Some(TreeInfo::new(NodeId(1))),
        focus: NodeId(1),
    }
}

struct Probe {
    proxy: EventLoopProxy<Event>,
    window: Option<(Window, Adapter)>,
    wide_clip: bool,
    transition: Option<usize>,
}

impl ApplicationHandler<Event> for Probe {
    fn resumed(&mut self, event_loop: &ActiveEventLoop) {
        if self.window.is_none() {
            let window = event_loop
                .create_window(
                    Window::default_attributes()
                        .with_title("AccessKit UIA probe")
                        .with_inner_size(PhysicalSize::new(360, 180))
                        .with_visible(false),
                )
                .unwrap();
            let adapter = Adapter::with_event_loop_proxy(event_loop, &window, self.proxy.clone());
            window.set_visible(true);
            self.window = Some((window, adapter));
        }
    }

    fn window_event(&mut self, event_loop: &ActiveEventLoop, _: WindowId, event: WindowEvent) {
        if let Some((window, adapter)) = &mut self.window {
            adapter.process_event(window, &event);
        }
        if matches!(event, WindowEvent::CloseRequested) {
            event_loop.exit();
        }
    }

    fn user_event(&mut self, _: &ActiveEventLoop, event: Event) {
        match event.window_event {
            AccessEvent::InitialTreeRequested => {
                self.window.as_mut().unwrap().1.update_if_active(|| {
                    initial_tree(if self.transition.is_some() {
                        180.
                    } else {
                        110.
                    })
                });
            }
            AccessEvent::ActionRequested(request) => {
                println!("{request:?}");
                if request.action == Action::Click && request.target_node == NodeId(8) {
                    let nodes = if let Some(step) = &mut self.transition {
                        let Some(&(right, pan)) = TRANSITIONS.get(*step) else {
                            return;
                        };
                        *step += 1;
                        vec![(NodeId(5), clip(right)), (NodeId(9), contents(pan))]
                    } else {
                        self.wide_clip = !self.wide_clip;
                        let right = if self.wide_clip { 180. } else { 110. };
                        println!("ancestor_clip right={right}");
                        vec![(NodeId(5), clip(right))]
                    };
                    self.window
                        .as_mut()
                        .unwrap()
                        .1
                        .update_if_active(|| TreeUpdate {
                            tree_id: TreeId::ROOT,
                            nodes,
                            tree: None,
                            focus: NodeId(1),
                        });
                    if let Some(step) = self.transition {
                        println!("transition {step}");
                    }
                }
            }
            AccessEvent::AccessibilityDeactivated => {}
        }
    }
}

fn main() -> Result<(), winit::error::EventLoopError> {
    let events = EventLoop::<Event>::with_user_event().build()?;
    let mut probe = Probe {
        proxy: events.create_proxy(),
        window: None,
        wide_clip: false,
        transition: std::env::args_os()
            .any(|arg| arg == "--transitions")
            .then_some(0),
    };
    events.run_app(&mut probe)
}
