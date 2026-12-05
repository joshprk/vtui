use core::{any::Any, cell::RefCell, ops::Deref};

use ratatui::buffer::Buffer;

use crate::{
    layout::Region,
    runtime::{Context, Event},
};

pub trait Element: Clone {
    fn run(self, c: Component);
}

pub(crate) enum Pass<'a> {
    Render {
        buffer: &'a mut Buffer,
        region: Region,
    },
    Update {
        event: &'a dyn Event,
        deferred: Vec<Box<dyn FnOnce(&mut Context) + 'a>>,
    },
}

impl Pass<'_> {
    fn child(&mut self) -> Pass<'_> {
        match self {
            Self::Render { buffer, region } => Pass::Render {
                buffer,
                region: *region,
            },
            Self::Update { event, .. } => Pass::Update {
                event: *event,
                deferred: Default::default(),
            },
        }
    }
}

impl Drop for Ui<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }

        if let Pass::Update { deferred, .. } = &mut self.pass {
            for listener_fn in deferred.drain(..) {
                listener_fn(self.context);
            }
        }
    }
}

#[derive(Default)]
struct UiOptions {}

pub struct Ui<'a> {
    context: &'a mut Context,
    pass: Pass<'a>,
    options: UiOptions,
}

impl<'a> Ui<'a> {
    pub(crate) fn root(context: &'a mut Context, pass: Pass<'a>) -> Self {
        Self {
            context,
            pass,
            options: UiOptions::default(),
        }
    }

    pub(crate) fn run(self, element: impl Element) {
        let ui = RefCell::new(self);
        element.run(Component { ui });
    }

    pub fn reset(&mut self) -> &mut Self {
        self.options = UiOptions::default();
        self
    }

    #[track_caller]
    pub fn element<E: Element>(&mut self, element: E) {
        let options = std::mem::take(&mut self.options);
        Ui {
            context: self.context,
            pass: self.pass.child(),
            options: UiOptions::default(),
        }
        .run(element);
    }
}

pub struct Component<'a> {
    ui: RefCell<Ui<'a>>,
}

impl<'a> Component<'a> {
    pub fn compose(mut self, callback: impl FnOnce(&mut Ui) + 'a) {
        callback(self.ui.get_mut());
    }

    pub fn render(&self, callback: impl Fn(&mut Canvas) + 'a) {
        let ui = &mut *self.ui.borrow_mut();
        if let Pass::Render { buffer, region } = &mut ui.pass {
            callback(&mut Canvas {
                context: ui.context,
                buffer,
                region: *region,
            });
        }
    }

    pub fn listen<E: Event>(&self, callback: impl FnOnce(&mut EventData<E>) + 'a) {
        let ui = &mut *self.ui.borrow_mut();
        if let Pass::Update { event, deferred } = &mut ui.pass {
            let Some(event) = (*event as &dyn Any).downcast_ref::<E>() else {
                return;
            };

            deferred.push(Box::new(move |context: &mut Context| {
                callback(&mut EventData { context, event })
            }));
        }
    }
}

pub struct Canvas<'a> {
    context: &'a Context,
    buffer: &'a mut Buffer,
    region: Region,
}

impl Canvas<'_> {
    pub fn buffer_mut(&mut self) -> &mut Buffer {
        self.buffer
    }

    pub fn region(&self) -> Region {
        self.region
    }
}

pub struct EventData<'a, E: Event> {
    context: &'a mut Context,
    event: &'a E,
}

impl<'a, E: Event> EventData<'a, E> {
    pub fn request_shutdown(&mut self) {
        self.context.request_shutdown();
    }
}

impl<'a, E: Event> Deref for EventData<'a, E> {
    type Target = E;

    fn deref(&self) -> &Self::Target {
        self.event
    }
}
