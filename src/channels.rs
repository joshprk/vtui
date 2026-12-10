use core::{marker::PhantomData, panic::Location};
use std::ops::Deref;

use crate::{
    identity::Identity,
    runtime::{Event, RuntimeHandle},
};

/// A way to send messages of type `T` to the component that created it, from any thread.
///
/// Created by `Component::channel`, which also sets up the callback that receives the messages.
pub struct Channel<T: Send + 'static> {
    handle: RuntimeHandle,
    component_id: Identity,
    location: &'static Location<'static>,
    _marker: PhantomData<fn() -> T>,
}

impl<T: Send + 'static> Clone for Channel<T> {
    fn clone(&self) -> Self {
        Self {
            handle: self.handle.clone(),
            component_id: self.component_id,
            location: self.location,
            _marker: PhantomData,
        }
    }
}

impl<T: Send + 'static> Channel<T> {
    pub(crate) fn new(
        handle: RuntimeHandle,
        component_id: Identity,
        location: &'static Location<'static>,
    ) -> Self {
        Self {
            handle,
            component_id,
            location,
            _marker: PhantomData,
        }
    }

    /// Runs `callback` on a new thread, with a sender for this channel.
    pub fn spawn(&self, callback: impl FnOnce(ChannelSender<T>) + Send + 'static) {
        let sender = ChannelSender(self.clone());
        std::thread::spawn(move || {
            callback(sender);
        });
    }
}

pub struct ChannelSender<T: Send + 'static>(Channel<T>);

impl<T: Send + 'static> Clone for ChannelSender<T> {
    fn clone(&self) -> Self {
        Self(self.0.clone())
    }
}

impl<T: Send + 'static> ChannelSender<T> {
    pub fn send(&self, message: T) -> Result<(), ChannelError> {
        self.0
            .handle
            .send(Box::new(ChannelRecv {
                component_id: self.0.component_id,
                location: self.0.location,
                data: message,
            }))
            .map_err(|_| ChannelError)
    }
}

pub struct ChannelRecv<T: Send + 'static> {
    component_id: Identity,
    location: &'static Location<'static>,
    data: T,
}

impl<T: Send + 'static> ChannelRecv<T> {
    /// Whether this message was sent through the channel made by `component_id` at `location`.
    pub(crate) fn is_for(
        &self,
        component_id: Identity,
        location: &'static Location<'static>,
    ) -> bool {
        self.component_id == component_id && self.location == location
    }
}

impl<T: Send + 'static> Event for ChannelRecv<T> {}

impl<T: Send + 'static> Deref for ChannelRecv<T> {
    type Target = T;

    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

pub struct ChannelError;

#[cfg(test)]
mod tests {
    use std::{cell::RefCell, rc::Rc};

    use super::*;
    use crate::{prelude::*, runtime::Runtime, tests::click};

    type Log = Rc<RefCell<Vec<(&'static str, String)>>>;
    type Channels = Rc<RefCell<Option<(Channel<String>, Channel<String>)>>>;

    // Two channels of the same type in one component, so only the component id and call site
    // tell their messages apart.
    #[component]
    fn Pair(c: Component, log: Log, channels: Channels) {
        let first_log = log.clone();
        let first = c
            .channel::<String>(move |msg| first_log.borrow_mut().push(("first", (***msg).clone())));
        let second =
            c.channel::<String>(move |msg| log.borrow_mut().push(("second", (***msg).clone())));
        channels.borrow_mut().replace((first, second));
    }

    #[test]
    fn a_message_reaches_only_the_channel_it_was_sent_on() {
        let log = Log::default();
        let channels = Channels::default();
        let mut runtime = Runtime::new(Pair {
            log: log.clone(),
            channels: channels.clone(),
        });

        runtime.event(&click());
        let (first, second) = channels.borrow().clone().unwrap();

        ChannelSender(first).send("a".into()).ok().unwrap();
        ChannelSender(second).send("b".into()).ok().unwrap();
        runtime.update();

        assert_eq!(
            *log.borrow(),
            [("first", "a".to_string()), ("second", "b".to_string())]
        );
    }
}
