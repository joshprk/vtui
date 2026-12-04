use vtui::{events::Tick, prelude::*};

#[component]
fn App(c: Component) {
    c.render(|canvas| {});

    c.listen::<Tick>(|event| {});

    c.compose(|ui| {});
}

fn main() {
    vtui::launch(App);
}
