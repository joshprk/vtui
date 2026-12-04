use vtui::{events::MouseDown, prelude::*};

#[component]
fn App(c: Component) {
    c.compose(|ui| {
        let label = String::from("Click me");
        ui.element(Button { label });
    });
}

#[component]
fn Button(c: Component, label: String) {
    c.listen::<MouseDown>(|evt| {
        evt.request_shutdown();
    });

    c.compose(|_| {})
}

fn main() {
    vtui::launch(App);
}
