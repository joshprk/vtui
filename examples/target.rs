use ratatui::style::Style;
use vtui::{events::KeyPress, prelude::*};

#[component]
fn App(c: Component) {
    let counter = c.state(|| 0);

    c.render(move |canvas| {
        canvas
            .buffer_mut()
            .set_string(0, 0, "Hello world", Style::default());

        canvas.buffer_mut().set_string(
            0,
            1,
            format!("Counter: {}", *counter.read()),
            Style::default(),
        );
    });

    c.listen::<KeyPress>(move |event| {
        if event.key == KeyCode::Esc || event.key == KeyCode::Char('q') {
            event.request_shutdown();
        }

        if event.key == KeyCode::Char('a') {
            counter.set(|count| *count += 1);
        }
    });
}

fn main() {
    vtui::launch(App);
}
