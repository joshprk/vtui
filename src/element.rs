use core::{any::Any, cell::RefCell, ops::Deref};

use ratatui::buffer::Buffer;
use tiny_fn::tiny_fn;

use crate::{
    identity::Identity, layout::Region, runtime::{Context, Event},
};

tiny_fn! {
    pub struct Listener = FnOnce(context: &mut Context);
}

pub trait Element: Clone {
    fn run(self, c: Component);
}

pub struct Component<'a> {
    ui: RefCell<Ui<'a>>,
}

impl<'a> Component<'a> {
    pub fn id(&self) -> Identity {
        self.ui.borrow_mut().id
    }

    pub fn compose(self, callback: impl FnOnce(&mut Ui) + 'a) {
        callback(&mut self.ui.into_inner());
    }

    pub fn render(&self, callback: impl Fn(&mut Canvas) + 'a) {
        if let Pass::Render { buffer, region } = &mut self.ui.borrow_mut().pass {
            callback(&mut Canvas {
                buffer,
                region: *region,
            });
        }
    }

    pub fn listen<E: Event>(&self, callback: impl FnOnce(&mut EventData<E>) + 'a) {
        if let Pass::Update { event, deferred } = &mut self.ui.borrow_mut().pass {
            let Some(event) = (*event as &dyn Any).downcast_ref::<E>() else {
                return;
            };

            let listener = Listener::new(|context| {
                callback(&mut EventData { context, event });
            });

            deferred.replace(listener);
        }
    }
}

pub struct Canvas<'a> {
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

impl<E: Event> EventData<'_, E> {
    pub fn request_shutdown(&mut self) {
        self.context.request_shutdown();
    }
}

impl<E: Event> Deref for EventData<'_, E> {
    type Target = E;

    fn deref(&self) -> &Self::Target {
        self.event
    }
}

pub struct Ui<'a> {
    context: &'a mut Context,
    pass: Pass<'a>,
    id: Identity,
}

impl<'a> Ui<'a> {
    pub(crate) fn root(context: &'a mut Context, pass: Pass<'a>) -> Self {
        Self {
            context,
            pass,
            id: Identity::root(),
        }
    }

    #[track_caller]
    pub fn element<T: Element>(&mut self, element: T) {
        element.run(Component {
            ui: RefCell::new(Ui {
                context: self.context,
                pass: self.pass.child(),
                id: Identity::element::<T>(self.id),
            }),
        });
    }
}

impl Drop for Ui<'_> {
    fn drop(&mut self) {
        if std::thread::panicking() {
            return;
        }

        if let Pass::Update { deferred, .. } = &mut self.pass {
            let Some(callback) = core::mem::take(deferred) else {
                return;
            };

            callback.call(self.context);
        }
    }
}

pub enum Pass<'a> {
    Render {
        buffer: &'a mut Buffer,
        region: Region,
    },
    Update {
        event: &'a dyn Event,
        deferred: Option<Listener<'a>>,
    },
}

impl Pass<'_> {
    pub fn child(&mut self) -> Pass<'_> {
        match self {
            Self::Render { buffer, region } => Pass::Render {
                buffer,
                region: *region,
            },
            Self::Update { event, .. } => Pass::Update {
                event: *event,
                deferred: None,
            },
        }
    }
}
