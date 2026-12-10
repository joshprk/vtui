use core::{
    any::Any,
    cell::RefCell,
    hash::{Hash, Hasher},
    ops::Deref,
    panic::Location,
};

use ratatui::{buffer::Buffer, layout::Rect, widgets::Widget};
use rustc_hash::FxHasher;
use tiny_fn::tiny_fn;

use crate::{
    channels::{Channel, ChannelRecv},
    identity::Identity,
    layout::Region,
    runtime::{Context, Event, RuntimeHandle},
    state::{State, StateIdentity},
};

tiny_fn! {
    pub struct Listener = FnOnce(context: &mut Context);
}

pub trait Element {
    fn run<'a>(self, c: Component<'a>)
    where
        Self: 'a;
}

pub struct Component<'a> {
    ui: RefCell<Ui<'a>>,
}

impl<'a> Component<'a> {
    pub fn id(&self) -> Identity {
        self.ui.borrow_mut().id
    }

    #[track_caller]
    pub fn state<T: 'static>(&self, init: impl FnOnce() -> T) -> State<'a, T> {
        let mut ui = self.ui.borrow_mut();
        let id = ui.id;
        ui.context
            .state(id, StateIdentity::new::<T>(Location::caller()), init)
    }

    /// Creates a channel whose messages are passed to `on_message` on the UI thread.
    ///
    /// Call it on every pass, like `listen`: messages are matched by call site and component, so
    /// the callback only runs for messages sent through the returned channel.
    #[track_caller]
    pub fn channel<T: Send + 'static>(
        &self,
        on_message: impl FnOnce(&mut EventData<ChannelRecv<T>>) + 'a,
    ) -> Channel<T> {
        let id = self.id();
        let location = Location::caller();

        // `listen` keeps only one listener per pass, so a channel must not register for
        // messages that belong to another one.
        if self
            .event::<ChannelRecv<T>>()
            .is_some_and(|message| message.is_for(id, location))
        {
            self.listen(on_message);
        }

        Channel::new(self.handle(), id, location)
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

    pub(crate) fn handle(&self) -> RuntimeHandle {
        self.ui.borrow_mut().context.handle().clone()
    }

    /// Returns the event of this update pass if it is an `E`.
    pub(crate) fn event<E: Event>(&self) -> Option<&'a E> {
        match &self.ui.borrow().pass {
            Pass::Update { event, .. } => (*event as &dyn Any).downcast_ref::<E>(),
            Pass::Render { .. } => None,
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

    /// Renders a [ratatui] widget into a region in virtual space.
    ///
    /// The widget is opaque: it replaces every cell of the region, so a widget
    /// drawn later fully covers one drawn earlier. It is laid out against the
    /// whole region and then clipped to the canvas region and the buffer. A
    /// region that is entirely clipped away allocates nothing.
    ///
    /// Regions larger than `u16::MAX` on a side are truncated to that size.
    pub fn widget(&mut self, region: Region, widget: impl Widget) {
        let region = Region {
            width: region.width.min(u16::MAX as i32),
            height: region.height.min(u16::MAX as i32),
            ..region
        };

        // `region` is the widget's footprint in virtual space. Anything that
        // moves widgets around, such as scroll offsets, should translate it
        // here, before clipping.
        let visible = region
            .intersection(self.region)
            .intersection(self.buffer.area.into());

        if visible.width == 0 || visible.height == 0 {
            return;
        }

        if visible == region {
            let area = Rect::new(
                region.x as u16,
                region.y as u16,
                region.width as u16,
                region.height as u16,
            );

            for position in area.positions() {
                self.buffer[position].reset();
            }

            widget.render(area, self.buffer);
            return;
        }

        // Partially visible: render the whole widget off to the side, then copy
        // the visible part. Rendering at the unclipped size keeps the layout
        // the same no matter how much of it shows.
        let area = Rect::new(0, 0, region.width as u16, region.height as u16);
        let mut scratch = Buffer::empty(area);
        widget.render(area, &mut scratch);

        for y in visible.top()..visible.bottom() {
            for x in visible.left()..visible.right() {
                self.buffer[(x as u16, y as u16)]
                    .clone_from(&scratch[((x - region.x) as u16, (y - region.y) as u16)]);
            }
        }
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
    options: UiOptions,
}

impl<'a> Ui<'a> {
    pub(crate) fn root(context: &'a mut Context, pass: Pass<'a>) -> Self {
        Self {
            context,
            pass,
            id: Identity::root(),
            options: UiOptions::default(),
        }
    }

    pub(crate) fn run(self, element: impl Element + 'a) {
        self.context.materialize(self.id);

        if let Pass::Render { region, .. } = &self.pass {
            self.context.set_last_region(self.id, *region);
        }

        element.run(Component {
            ui: RefCell::new(self),
        });
    }

    #[track_caller]
    pub fn element<'s, T: Element + 's>(&'s mut self, element: T) {
        Ui {
            context: self.context,
            pass: self.pass.child(&self.options),
            id: match self.options.key {
                Some(key) => Identity::keyed::<T>(key, self.id),
                None => Identity::element::<T>(self.id),
            },
            options: UiOptions::default(),
        }
        .run(element);

        self.reset();
    }

    pub fn reset(&mut self) -> &mut Self {
        self.options = UiOptions::default();
        self
    }

    pub fn key(&mut self, key: impl Hash) -> &mut Self {
        let mut hasher = FxHasher::default();
        key.hash(&mut hasher);
        self.options.key = Some(hasher.finish());
        self
    }

    /// Returns the region the next element will get: the one set by `absolute` or `relative`,
    /// else this component's own. An update pass has no region of its own, so it reports the one
    /// from the last render, or an empty one before the first render.
    pub fn region(&self) -> Region {
        if let Some(region) = self.options.region {
            return region;
        }

        match &self.pass {
            Pass::Render { region, .. } => *region,
            Pass::Update { .. } => self
                .context
                .last_region(self.id)
                .unwrap_or_else(Region::zeroed),
        }
    }

    pub fn absolute(&mut self, region: Region) -> &mut Self {
        if matches!(self.pass, Pass::Render { .. }) {
            self.options.region = Some(region);
        }
        self
    }

    pub fn relative(&mut self, region: Region) -> &mut Self {
        if let Pass::Render { region: parent, .. } = &self.pass {
            let child = region.offset(parent.x, parent.y);
            self.options.region = Some(child);
        }
        self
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

#[derive(Default)]
struct UiOptions {
    key: Option<u64>,
    region: Option<Region>,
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
    fn child(&mut self, options: &UiOptions) -> Pass<'_> {
        match self {
            Self::Render { buffer, region } => Pass::Render {
                buffer,
                region: match options.region {
                    Some(region) => region,
                    None => *region,
                },
            },
            Self::Update { event, .. } => Pass::Update {
                event: *event,
                deferred: None,
            },
        }
    }
}
