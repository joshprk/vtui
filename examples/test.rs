use vtui::{events::KeyPress, prelude::*};

#[component]
fn Row(c: Component, y: u16, label: &'static str) {
    let id = c.id();
    c.render(move |canvas| {
        let buffer = canvas.buffer_mut();
        if let Some(cell) = buffer.cell((0, y)) {
            buffer.set_string(0, y, format!("{label:<14} {id:?}"), cell.style());
        }
    });
}

#[component]
fn App(c: Component) {
    c.listen::<KeyPress>(|event| {
        if event.key == KeyCode::Char('q') {
            event.request_shutdown();
        }
    });

    c.compose(|ui| {
        for (y, label) in [(0, "Unkeyed Ada"), (1, "Unkeyed Lin")] {
            ui.element(Row { y, label });
        }

        for (y, label) in [(3, "Keyed Ada"), (4, "Keyed Lin")] {
            ui.key(label).element(Row { y, label });
        }
    });
}

fn main() {
    vtui::launch(App);
}
