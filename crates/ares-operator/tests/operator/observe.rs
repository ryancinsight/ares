//! Only this test thread contributes events. Neither callback allocates.
use mnemosyne::counting::{AllocationDelta, measure};
use std::{cell::Cell, ffi::c_void, sync::Once};
#[derive(Clone, Copy, Default)]
struct Events {
    requests: [(usize, usize); 3],
    releases: [usize; 3],
    acquired: usize,
    freed: usize,
}
thread_local! { static EVENTS: Cell<Events> = Cell::new(Events::default()); }
extern "C" fn acquire(p: *mut c_void, size: usize) {
    let _ = EVENTS.try_with(|cell| {
        let mut e = cell.get();
        if let Some(slot) = e.requests.get_mut(e.acquired) {
            *slot = (p.addr(), size);
        }
        e.acquired = e.acquired.saturating_add(1);
        cell.set(e);
    });
}
extern "C" fn release(p: *mut c_void, _: usize) {
    let _ = EVENTS.try_with(|cell| {
        let mut e = cell.get();
        if let Some(slot) = e.releases.get_mut(e.freed) {
            *slot = p.addr();
        }
        e.freed = e.freed.saturating_add(1);
        cell.set(e);
    });
}
pub fn verify<T, const N: usize>(
    released: usize,
    mut sizes: [usize; N],
    construct: impl FnOnce() -> T,
) {
    let _trace = tracing::subscriber::set_default(
        tracing_subscriber::fmt()
            .with_test_writer()
            .without_time()
            .with_span_events(tracing_subscriber::fmt::format::FmtSpan::FULL)
            .finish(),
    );
    tracing::info_span!("arrange").in_scope(|| {
        reset();
    });
    let (live, host) = tracing::info_span!("act").in_scope(|| {
        measure(|| {
            let value = construct();
            let live = EVENTS.get();
            drop(value);
            live
        })
    });
    let mut events = EVENTS.get();
    tracing::info_span!("assert").in_scope(|| {
        assert_eq!((live.acquired, live.freed), (N, released));
        assert_eq!((events.acquired, events.freed), (N, N));
        assert_eq!(host, AllocationDelta::default());
        let mut actual = live.requests.map(|(_, size)| size);
        actual[..N].sort_unstable();
        sizes.sort_unstable();
        assert_eq!(actual[..N], sizes);
        let mut addresses = live.requests.map(|(ptr, _)| ptr);
        addresses[..N].sort_unstable();
        events.releases[..N].sort_unstable();
        assert!(addresses[..N].iter().all(|p| *p != 0));
        assert!(addresses[..N].windows(2).all(|w| w[0] != w[1]));
        assert_eq!(addresses[..N], events.releases[..N]);
    });
}

fn reset() {
    static INSTALL: Once = Once::new();
    INSTALL.call_once(|| {
        mnemosyne::register_alloc_hook(Some(acquire));
        mnemosyne::register_free_hook(Some(release));
    });
    EVENTS.set(Events::default());
}
