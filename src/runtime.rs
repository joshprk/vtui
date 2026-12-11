use core::{any::Any, time::Duration};
use std::{
    cell::Cell,
    sync::mpsc::{Receiver, SendError, SyncSender, sync_channel},
    time::Instant,
};

use bumpalo::Bump;
use ratatui::backend::Backend;

use crate::{
    drivers::Driver,
    element::{Element, Pass},
};

const MAX_BUS_BOUND: usize = 1024;
const UPDATE_BUDGET_MS: u64 = 16;

type Message = Box<dyn Event>;

pub trait Event: Any + Send {}

pub struct Runtime<T: Element> {
    bus: Receiver<Message>,
    bump: Bump,
    context: Context,
    root: T,
}

impl<T: Element + Clone> Runtime<T> {
    pub fn new(root: T) -> Self {
        let (tx, rx) = sync_channel(MAX_BUS_BOUND);
        let handle = RuntimeHandle(tx);

        Self {
            bus: rx,
            bump: Bump::default(),
            context: Context::from(handle),
            root,
        }
    }

    pub fn handle(&self) -> &RuntimeHandle {
        &self.context.handle
    }

    pub fn render<D: Driver>(
        &mut self,
        driver: &mut D,
    ) -> Result<(), <D::Backend as Backend>::Error> {
        driver.terminal().draw(|frame| {
            let root = self.root.clone();
            Pass::Render {
                context: &self.context,
                buffer: frame.buffer_mut().into(),
            }
            .run(root);
        })?;

        Ok(())
    }

    pub fn update(&mut self) {
        let deadline = Instant::now() + Duration::from_millis(UPDATE_BUDGET_MS);
        let event = self.bus.recv().unwrap();

        self.event(event.as_ref());

        loop {
            let budget = deadline.saturating_duration_since(Instant::now());

            if budget.is_zero() {
                break;
            }

            if let Some(event) = self.bus.recv_timeout(budget).ok() {
                self.event(event.as_ref());
            } else {
                break;
            }
        }
    }

    pub fn should_exit(&self) -> bool {
        self.context.exit_requested
    }

    pub(crate) fn event(&mut self, event: &dyn Event) {
        let root = self.root.clone();
        let pass = Pass::Update {
            context: (&mut self.context).into(),
            event,
            bump: &self.bump,
            deferred: Cell::new(None),
        };

        pass.run(root);
        pass.execute();

        self.bump.reset();
    }
}

#[derive(Clone)]
pub struct RuntimeHandle(SyncSender<Message>);

impl RuntimeHandle {
    pub fn send(&self, event: Message) -> Result<(), SendError<Message>> {
        self.0.send(event)
    }
}

pub struct Context {
    handle: RuntimeHandle,
    exit_requested: bool,
}

impl From<RuntimeHandle> for Context {
    fn from(handle: RuntimeHandle) -> Self {
        Self {
            handle,
            exit_requested: false,
        }
    }
}

impl Context {
    pub fn request_shutdown(&mut self) {
        self.exit_requested = true;
    }
}
