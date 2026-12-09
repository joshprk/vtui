# Todo

Planned features that aren't implemented yet.

## Hit testing

Mouse events carry terminal coordinates, and nothing routes them to the component under the
cursor. Apps have to work out which element was hit themselves, as `examples/files.rs` does for
list rows. Each component's last region is already stored by the runtime (`Record::last_region`),
which is a starting point.

## Scrolling

There are no scroll offsets. Apps slice their own content and track the viewport by hand. Offsets
should be simple to add to `Canvas::widget`: translate the region by the offset before it is
clipped.

## Channels

There is no way to do background work. Anything slow, such as reading a large file, blocks the UI
thread. Channels will let work run off-thread and send its results back to a component as events.
