use ratatui::style::Style;
use vtui::{events::KeyPress, prelude::*};

#[component]
fn App(c: Component) {
    c.render(|canvas| {
        canvas
            .buffer_mut()
            .set_string(0, 0, "Hello world", Style::default());
    });

    c.listen::<KeyPress>(|event| {
        if event.key == KeyCode::Esc || event.key == KeyCode::Char('q') {
            event.request_shutdown();
        }
    });
}

fn main() {
    vtui::launch(App);
}
