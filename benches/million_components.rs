use std::{cell::Cell, hint::black_box, time::Instant};

use ratatui::{buffer::Buffer, layout::Rect};
use vtui::events::{MouseHover, Resize};

// Exercise the private traversal implementation without starting a terminal or event queue.
#[allow(dead_code)]
#[path = "../src/element.rs"]
mod element;
#[allow(dead_code)]
#[path = "../src/layout.rs"]
mod layout;

mod runtime {
    pub trait Event: std::any::Any + Send {}
    impl Event for vtui::events::MouseHover {}
    impl Event for vtui::events::Resize {}

    pub struct Context;
    impl Context {
        pub fn request_shutdown(&mut self) {
            unreachable!("benchmark listeners never request shutdown")
        }
    }
}

use element::{Component, Element, Pass, Ui};
use runtime::{Context, Event};

const COMPONENTS: usize = 1_000_000;
const TARGET_NS: f64 = 5.0;

thread_local! {
    static VISITS: Cell<usize> = const { Cell::new(0) };
    static CALLBACKS: Cell<usize> = const { Cell::new(0) };
}

#[derive(Clone)]
struct Root;

impl Element for Root {
    fn run(self, c: Component) {
        c.compose(|ui| {
            for i in 1..COMPONENTS {
                ui.element(Leaf(i));
            }
        });
    }
}

#[derive(Clone)]
struct Leaf(usize);

impl Element for Leaf {
    fn run(self, c: Component) {
        let i = black_box(self.0);
        VISITS.set(VISITS.get() + 1);
        c.render(move |canvas| {
            black_box((i, canvas.region()));
            CALLBACKS.set(CALLBACKS.get() + 1);
        });
        c.listen::<MouseHover>(move |e| {
            black_box((i, e.x, e.y));
            CALLBACKS.set(CALLBACKS.get() + 1);
        });
    }
}

fn main() {
    let iterations = if std::env::args().any(|arg| arg == "--bench") {
        34
    } else {
        1
    };
    let mut context = Context;
    let mut buffer = Buffer::empty(Rect::new(0, 0, 80, 24));
    let hover = MouseHover { x: 17, y: 9 };
    let resize = Resize {
        width: 80,
        height: 24,
    };

    println!("{COMPONENTS} components; target {TARGET_NS} ns/component");
    println!(
        "{:<16} {:>10} {:>10} {:>14} {:>10}",
        "pass", "p50 ms", "p95 ms", "p50 ns/comp", "vs target"
    );
    for (name, event, expected) in [
        ("render", None, COMPONENTS - 1),
        ("update (miss)", Some(&resize as &dyn Event), 0),
        ("update (hit)", Some(&hover as &dyn Event), COMPONENTS - 1),
    ] {
        let mut samples = Vec::new();
        for iteration in 0..iterations {
            let pass = match event {
                Some(event) => Pass::Update {
                    event,
                    deferred: Vec::new(),
                },
                None => Pass::Render {
                    region: buffer.area.into(),
                    buffer: &mut buffer,
                },
            };
            let start = Instant::now();
            Ui::root(&mut context, black_box(pass)).run(Root);
            let elapsed = start.elapsed();
            assert_eq!(VISITS.replace(0), COMPONENTS - 1);
            assert_eq!(CALLBACKS.replace(0), expected);
            if iteration >= 3 || iterations == 1 {
                samples.push(elapsed);
            }
        }
        samples.sort_unstable();
        let p50 = samples[samples.len() / 2].as_secs_f64();
        let p95 = samples[(samples.len() * 95).div_ceil(100) - 1].as_secs_f64();
        let ns = p50 * 1e9 / COMPONENTS as f64;
        println!(
            "{name:<16} {:>10.3} {:>10.3} {ns:>14.2} {:>9.2}x",
            p50 * 1e3,
            p95 * 1e3,
            ns / TARGET_NS
        );
    }
}
