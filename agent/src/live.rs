// The model's answer as it is written (streaming), and Esc to stop it.
//
// The GPT writes its reply one token at a time. Instead of waiting for the whole reply, the agent
// installs a *sink* around one model call (`stream`): every time the reply grows, the GPT
// interpreter (tools.rs) calls `emit` with the words so far, and the sink shows them (in the
// full-screen frame, as a live block under the conversation that is replaced as it grows). The
// same call watches a cancel flag, set by Esc in the "Thinking…" spinner (activity.rs): `emit`
// returns `false` and generation stops where it is.
//
// The sink is thread-local: the agent and the model run on the main thread, and the spinner
// thread only touches the cancel flag. Without a sink (tests, piped input) `emit` does nothing
// and generation runs to the end.

use std::cell::{Cell, RefCell};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

type Sink = Box<dyn FnMut(&str)>;

thread_local! {
    static SINK: RefCell<Option<Sink>> = RefCell::new(None);
    static CANCEL: RefCell<Option<Arc<AtomicBool>>> = const { RefCell::new(None) };
    static STOPPED: Cell<bool> = const { Cell::new(false) };
}

/// Run `f` with `sink` receiving the answer as it grows and `cancel` able to stop it. Afterwards
/// the sink is removed again (even if `f` returns early).
pub fn stream<R>(sink: Sink, cancel: Arc<AtomicBool>, f: impl FnOnce() -> R) -> R {
    struct Reset;
    impl Drop for Reset {
        fn drop(&mut self) {
            SINK.with(|s| s.borrow_mut().take());
            CANCEL.with(|c| c.borrow_mut().take());
            STOPPED.with(|s| s.set(false));
        }
    }
    SINK.with(|s| *s.borrow_mut() = Some(sink));
    CANCEL.with(|c| *c.borrow_mut() = Some(cancel));
    STOPPED.with(|s| s.set(false));
    let _reset = Reset;
    f()
}

/// The answer so far (the model calls this after every token). Returns `false` when the user
/// pressed Esc: the model then stops writing.
pub fn emit(text: &str) -> bool {
    if CANCEL.with(|c| {
        c.borrow()
            .as_ref()
            .is_some_and(|c| c.load(Ordering::Relaxed))
    }) {
        STOPPED.with(|s| s.set(true));
        return false;
    }
    SINK.with(|s| {
        if let Some(sink) = s.borrow_mut().as_mut() {
            sink(text);
        }
    });
    true
}

/// Whether the answer being streamed was stopped with Esc (so it is unfinished, not wrong). Only
/// meaningful inside `stream`; false outside it.
pub fn was_stopped() -> bool {
    STOPPED.with(Cell::get)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::rc::Rc;

    #[test]
    fn test_stream_shows_and_stops() {
        let seen = Rc::new(RefCell::new(Vec::new()));
        let cancel = Arc::new(AtomicBool::new(false));
        let sink_seen = seen.clone();
        let flag = cancel.clone();
        let kept_going = stream(
            Box::new(move |t: &str| sink_seen.borrow_mut().push(t.to_string())),
            cancel.clone(),
            || {
                let a = emit("grep");
                let b = emit("grep finds");
                flag.store(true, Ordering::Relaxed); // Esc
                let c = emit("grep finds text");
                (a, b, c, was_stopped())
            },
        );
        assert_eq!(kept_going, (true, true, false, true));
        assert_eq!(*seen.borrow(), ["grep", "grep finds"]);
        assert!(!was_stopped(), "reset when the stream ends");
        // Outside a stream: nothing is shown and nothing stops.
        assert!(emit("x"));
        assert_eq!(seen.borrow().len(), 2);
    }
}
