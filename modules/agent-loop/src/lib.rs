//! The reasoning and tool loop, as a kernel module (ARCHITECTURE-NEXT.md §4).
//!
//! Ported from `ext/rad-orchestrator` across AWU 979-984. This is the first
//! unit: the event intake, and nothing else. The extension still runs the turn;
//! what changes here is that the transport's events also reach a module, over
//! `post`, so the path is real and tested before any decision-making moves onto
//! it.
//!
//! **Events arrive by `post`, never by `call`.** §3.6.2 gives the structural
//! reason, and `tests/kernel_lock_order_tests.rs` gives the measured one: the
//! kernel holds a module's lock across a nested call, so a second thread
//! calling in while the event-loop thread calls out deadlocks beneath the cycle
//! check. `post` only touches the queue, and the event-loop thread drains it
//! (AWU 978).
#![deny(clippy::pedantic)]

mod digest;
mod intake;
mod messages;

use rad_sdk::Error;

#[derive(serde::Deserialize)]
pub struct EventReq {
    /// The transport's event, as JSON text — the same bytes
    /// `RasCoreEvent::LlmConnectorEvent` carries to the extension.
    pub event: String,
}

#[derive(serde::Serialize)]
pub struct EventRes {
    pub absorbed: bool,
}

#[derive(serde::Deserialize)]
pub struct TurnReq {}

#[derive(serde::Deserialize, Default)]
pub struct MessagesReq {
    /// The DAG, when a caller has one to hand.
    ///
    /// Omitted, the module asks the kernel for it. Both exist on purpose: the
    /// kernel is the real source, and the explicit form is what
    /// `tests/agent_loop_parity_tests.rs` needs to compare against a DAG as it
    /// was at a past instant rather than as it is now.
    #[serde(default)]
    pub dag: Option<serde_json::Value>,
}

/// A malformed event is reported, not swallowed.
///
/// It arrives by `post`, so nothing reads this error — `post` cannot report
/// delivery by design (§3.6.2), and the host logs what the drain returns. That
/// log line is the only evidence a turn went wrong at the wire level, which is
/// why the message names the offending bytes.
fn event(req: EventReq) -> Result<EventRes, Error> {
    let EventReq { event } = req;
    intake::absorb(&event).map_err(Error::invalid)?;
    Ok(EventRes { absorbed: true })
}

/// The turn accumulated so far. Read by the tests now, and by the loop itself
/// once AWU 981 moves the state machine across.
fn turn(_req: TurnReq) -> serde_json::Value {
    intake::snapshot()
}

/// Starts a fresh turn, discarding whatever the last one left.
fn turn_start(_req: TurnReq) -> serde_json::Value {
    intake::reset();
    intake::snapshot()
}

/// The message list a request would be built from: the DAG walked into
/// messages, orphaned tool replies dropped, and the system prompt in front.
///
/// The filter runs here and must run again after compaction — count-based
/// windowing is positional and can split an `assistant`/`tool` pair across the
/// boundary, creating an orphan that was not there before.
fn messages(req: MessagesReq) -> Result<serde_json::Value, Error> {
    let raw = if let Some(dag) = req.dag {
        dag
    } else {
        let reply = crate::dispatch::call("kernel", "kernel.dag", "{}")
            .map_err(|e| Error::io(format!("kernel.dag: {e}")))?;
        serde_json::from_str(&reply)
            .map_err(|e| Error::invalid(format!("kernel.dag returned no dag: {e}")))?
    };
    let dag: messages::Dag =
        serde_json::from_value(raw).map_err(|e| Error::invalid(format!("bad dag: {e}")))?;

    let filtered = messages::filter_orphaned_tool_messages(messages::traverse(&dag));

    // The digest goes on the *system* message, and that placement is the whole
    // point: `load_messages_from_dag` splits the system message out before
    // compaction and re-attaches it afterwards, so it is the one part of the
    // request no windowing can drop. A digest attached anywhere else would be
    // the first thing discarded when history grows.
    let mut system = messages::system_prompt();
    if let Some(addendum) = digest::build_digest_addendum(&filtered) {
        system.push_str(&addendum);
    }

    let mut out = vec![serde_json::json!({ "role": "system", "content": system })];
    for msg in filtered {
        out.push(serde_json::to_value(msg).map_err(|e| Error::invalid(e.to_string()))?);
    }
    Ok(serde_json::Value::Array(out))
}

rad_sdk::module! {
    wit: "../../wit/kernel/kernel.wit",
    name: "agent-loop",
    version: env!("CARGO_PKG_VERSION"),
    methods: {
        "agent.event" => event,
        "agent.turn" => rad_sdk::infallible(turn),
        "agent.turn.start" => rad_sdk::infallible(turn_start),
        "agent.messages" => messages,
    }
}
