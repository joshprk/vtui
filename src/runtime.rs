use core::{any::Any, time::Duration};
use std::{
    sync::mpsc::{Receiver, SendError, SyncSender, sync_channel},
    time::Instant,
};

use ratatui::backend::Backend;

use crate::{
    drivers::Driver,
    element::{Element, Pass, Ui},
    identity::{Identity, IdentityMap},
    layout::Region,
    state::{State, StateIdentity, StateOwner},
};

const MAX_BUS_BOUND: usize = 1024;
const UPDATE_BUDGET_MS: u64 = 16;

type Message = Box<dyn Event>;

pub trait Event: Any + Send {}

pub struct Runtime<T: Element + Clone> {
    bus: Receiver<Message>,
    context: Context,
    root: T,
}

impl<T: Element + Clone> Runtime<T> {
    pub fn new(root: T) -> Self {
        let (tx, rx) = sync_channel(MAX_BUS_BOUND);
        let handle = RuntimeHandle(tx);

        Self {
            bus: rx,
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
            let buffer = frame.buffer_mut();
            let region = buffer.area.into();
            let ui = Ui::root(&mut self.context, Pass::Render { buffer, region });
            ui.run(self.root.clone());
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

    pub fn event(&mut self, event: &dyn Event) {
        self.context.increment_epoch();

        Ui::root(
            &mut self.context,
            Pass::Update {
                event,
                deferred: None,
            },
        )
        .run(self.root.clone());

        self.context.sweep();
    }

    pub fn should_exit(&self) -> bool {
        self.context.exit_requested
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
    records: IdentityMap<Record>,
    epoch: u64,
}

impl From<RuntimeHandle> for Context {
    fn from(handle: RuntimeHandle) -> Self {
        Self {
            handle,
            exit_requested: false,
            records: IdentityMap::default(),
            epoch: 0,
        }
    }
}

impl Context {
    pub fn request_shutdown(&mut self) {
        self.exit_requested = true;
    }

    /// Starts a new epoch. Only updates start one, so a render pass stamps the
    /// previous epoch and can never keep a record alive through the next sweep.
    pub(crate) fn increment_epoch(&mut self) {
        self.epoch += 1;
    }

    /// Returns the state of component `id` in `slot`. The component's
    /// record already exists, because `materialize` runs before its body.
    pub(crate) fn state<'a, T: 'static>(
        &mut self,
        id: Identity,
        slot: StateIdentity,
        init: impl FnOnce() -> T,
    ) -> State<'a, T> {
        let record = self
            .records
            .get_mut(&id)
            .expect("a component's record is created before its body runs");
        record.state.state(slot, init)
    }

    /// Marks the component as having run this epoch, creating its record the
    /// first time it runs.
    pub(crate) fn materialize(&mut self, id: Identity) {
        let epoch = self.epoch;
        let record = self.records.entry(id).or_insert_with(|| Record::new(epoch));
        record.epoch = epoch;
    }

    /// Returns the region component `id` was given in its last render pass.
    pub(crate) fn last_region(&self, id: Identity) -> Option<Region> {
        self.records.get(&id)?.last_region
    }

    /// Records the region component `id` was given in its last render pass.
    pub(crate) fn set_last_region(&mut self, id: Identity, region: Region) {
        if let Some(record) = self.records.get_mut(&id) {
            record.last_region = Some(region);
        }
    }

    /// Drops the record of every component that did not run this epoch.
    pub(crate) fn sweep(&mut self) {
        let epoch = self.epoch;
        self.records.retain(|_, record| record.epoch == epoch);
    }
}

/// Everything the runtime retains for one component between passes.
pub struct Record {
    /// The epoch this component last ran in.
    epoch: u64,
    state: StateOwner,
    /// The region this component had in its last render pass.
    last_region: Option<Region>,
}

impl Record {
    /// Creates a record that counts as having run in `epoch`, the context's
    /// current one, so the next sweep keeps it.
    fn new(epoch: u64) -> Self {
        Self {
            epoch,
            state: StateOwner::default(),
            last_region: None,
        }
    }
}
