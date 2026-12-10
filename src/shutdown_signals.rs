//! Ending the app when the system asks it to, as on logout or shutdown.
//!
//! The session sends SIGTERM (or SIGHUP) instead of using the window or the
//! tray's Quit. Left to its default, such a signal ends the process at once
//! and the databases stay open, so the next start checks the mail store for
//! damage. Here it ends the event loop instead, so the normal exit path runs
//! and closes them. A second signal ends the process straight away.

#[cfg(unix)]
pub(crate) fn quit_on_termination(runtime: &tokio::runtime::Runtime) {
    use tokio::signal::unix::{SignalKind, signal};

    let kinds = [
        SignalKind::terminate(),
        SignalKind::hangup(),
        SignalKind::interrupt(),
    ];
    let mut streams = Vec::new();
    {
        // Registering a handler needs the runtime's reactor.
        let _entered = runtime.enter();
        for kind in kinds {
            match signal(kind) {
                Ok(stream) => streams.push(stream),
                Err(error) => {
                    tracing::warn!(%error, "could not watch for a termination signal");
                }
            }
        }
    }
    if streams.is_empty() {
        return;
    }
    runtime.spawn(async move {
        wait_for_any(&mut streams).await;
        tracing::info!("termination signal received; closing");
        let _ = slint::invoke_from_event_loop(|| {
            let _ = slint::quit_event_loop();
        });
        wait_for_any(&mut streams).await;
        tracing::warn!("second termination signal; exiting at once");
        std::process::exit(1);
    });
}

#[cfg(unix)]
async fn wait_for_any(streams: &mut [tokio::signal::unix::Signal]) {
    std::future::poll_fn(|cx| {
        for stream in streams.iter_mut() {
            if stream.poll_recv(cx).is_ready() {
                return std::task::Poll::Ready(());
            }
        }
        std::task::Poll::Pending
    })
    .await;
}

#[cfg(not(unix))]
pub(crate) fn quit_on_termination(_runtime: &tokio::runtime::Runtime) {}
