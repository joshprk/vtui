use ratatui::widgets::Paragraph;
use vtui::{Region, events::KeyPress, prelude::*};

#[component]
fn App(c: Component) {
    let counter = c.state(|| 0);
    let message = c.state(String::new);

    let channel = c.channel::<String>(move |event| {
        message.set(|text| *text = event.data.clone());
        counter.set(|count| *count += 1);
    });

    c.render(move |canvas| {
        let width = canvas.region().width;
        let row = |y| Region {
            x: 0,
            y,
            width,
            height: 1,
        };

        canvas.widget(row(0), Paragraph::new("Hello world"));
        canvas.widget(
            row(1),
            Paragraph::new(format!("Counter: {}", *counter.read())),
        );
        canvas.widget(
            row(2),
            Paragraph::new(format!("Message: {}", *message.read())),
        );
    });

    c.listen::<KeyPress>(move |event| {
        if event.key == KeyCode::Esc || event.key == KeyCode::Char('q') {
            event.request_shutdown();
        }

        if event.key == KeyCode::Char('a') {
            channel.spawn(|sender| {
                sender.send("Hello from a thread".to_string()).unwrap();
            });
        }
    });
}

fn main() {
    vtui::launch(App);
}
