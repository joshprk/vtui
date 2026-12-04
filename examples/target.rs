use vtui::prelude::*;

#[component]
fn App(c: Component) {
    c.render(|canvas| {});
    c.compose(|ui| {});
}

fn main() {
    vtui::launch(App);
}
