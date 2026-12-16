//! Property tests for the CRDT sync engine (`tasky_cli::sync`).
//!
//! Most properties run random histories on three replicas. Each step is a local
//! write (add, edit, complete, prioritize, categorize, remove, restore, subtask
//! add or remove) or a sync from one replica to another. Wall-clock times are
//! drawn from a small range, so stamps often share a millisecond across
//! devices and time often goes backwards.

use proptest::prelude::*;
use tasky_cli::sync::{Clock, DeviceId, Hlc, Lww, State, TaskUid, merge};
use tasky_cli::{Priority, TaskyError};

const DEVICES: [&str; 3] = ["dev-a", "dev-b", "dev-c"];

#[derive(Debug, Clone)]
enum Action {
    Add(u8),
    Edit { pick: usize, text: u8 },
    Complete { pick: usize, done: bool },
    Prioritize { pick: usize, level: u8 },
    Categorize { pick: usize, category: Option<u8> },
    Remove { pick: usize },
    Restore { pick: usize },
    AddSubtask { pick: usize, text: u8 },
    RemoveSubtask { pick: usize, index: usize },
    SyncFrom(usize),
}

#[derive(Debug, Clone)]
struct Step {
    replica: usize,
    now_ms: u64,
    action: Action,
}

fn action() -> impl Strategy<Value = Action> {
    prop_oneof![
        3 => (0u8..4).prop_map(Action::Add),
        2 => (any::<usize>(), 0u8..4).prop_map(|(pick, text)| Action::Edit { pick, text }),
        2 => (any::<usize>(), any::<bool>()).prop_map(|(pick, done)| Action::Complete { pick, done }),
        1 => (any::<usize>(), 0u8..4).prop_map(|(pick, level)| Action::Prioritize { pick, level }),
        1 => (any::<usize>(), proptest::option::of(0u8..3))
            .prop_map(|(pick, category)| Action::Categorize { pick, category }),
        2 => any::<usize>().prop_map(|pick| Action::Remove { pick }),
        1 => any::<usize>().prop_map(|pick| Action::Restore { pick }),
        2 => (any::<usize>(), 0u8..3).prop_map(|(pick, text)| Action::AddSubtask { pick, text }),
        1 => (any::<usize>(), 0usize..3)
            .prop_map(|(pick, index)| Action::RemoveSubtask { pick, index }),
        3 => (0..DEVICES.len()).prop_map(Action::SyncFrom),
    ]
}

fn history() -> impl Strategy<Value = Vec<Step>> {
    let step = (0..DEVICES.len(), 0u64..40, action()).prop_map(|(replica, now_ms, action)| Step {
        replica,
        now_ms,
        action,
    });
    prop::collection::vec(step, 0..48)
}

struct Replica {
    state: State,
    clock: Clock,
}

/// The outcome of running a history.
struct Run {
    /// Each replica's state at the end.
    finals: Vec<State>,
    /// Every state any replica held, starting with the empty ones.
    snapshots: Vec<State>,
    /// (before, after) for every step, on the replica the step ran on.
    transitions: Vec<(State, State)>,
    /// Errors that following the protocol should never produce.
    unexpected: Vec<String>,
}

fn device(id: &str) -> DeviceId {
    DeviceId::new(id).expect("valid test device id")
}

fn pick(uids: &[TaskUid], pick: usize) -> Option<TaskUid> {
    (!uids.is_empty()).then(|| uids[pick % uids.len()].clone())
}

fn priority(level: u8) -> Priority {
    match level % 4 {
        0 => Priority::Low,
        1 => Priority::Medium,
        2 => Priority::High,
        _ => Priority::Critical,
    }
}

fn run(history: &[Step], allow_restore: bool) -> Run {
    let mut replicas: Vec<Replica> = DEVICES
        .iter()
        .map(|id| Replica {
            state: State::new(),
            clock: Clock::new(device(id)),
        })
        .collect();
    let mut snapshots: Vec<State> = replicas.iter().map(|r| r.state.clone()).collect();
    let mut transitions = Vec::new();
    let mut unexpected = Vec::new();

    for step in history {
        let before = replicas[step.replica].state.clone();
        let result = apply(&mut replicas, step, allow_restore);
        match result {
            Ok(())
            | Err(TaskyError::DuplicateSubtask(_))
            | Err(TaskyError::InvalidSubtaskIndex(_)) => {}
            Err(e) => unexpected.push(format!("{step:?}: {e}")),
        }
        let after = replicas[step.replica].state.clone();
        snapshots.push(after.clone());
        transitions.push((before, after));
    }

    Run {
        finals: replicas.into_iter().map(|r| r.state).collect(),
        snapshots,
        transitions,
        unexpected,
    }
}

fn apply(replicas: &mut [Replica], step: &Step, allow_restore: bool) -> Result<(), TaskyError> {
    if let Action::SyncFrom(from) = step.action {
        let incoming = replicas[from].state.clone();
        let replica = &mut replicas[step.replica];
        replica.state = merge(&replica.state, &incoming);
        if let Some(max) = replica.state.max_stamp().cloned() {
            replica.clock.observe(&max, step.now_ms)?;
        }
        return Ok(());
    }

    let replica = &mut replicas[step.replica];
    let live: Vec<TaskUid> = replica.state.live().map(|r| r.uid().clone()).collect();
    let removed: Vec<TaskUid> = replica
        .state
        .records()
        .filter(|r| r.is_deleted())
        .map(|r| r.uid().clone())
        .collect();
    let stamp = replica.clock.tick(step.now_ms)?;
    let state = &mut replica.state;

    match &step.action {
        Action::Add(text) => state
            .add_task(&format!("task {text}"), None, stamp)
            .map(drop),
        Action::Edit { pick: p, text } => match pick(&live, *p) {
            Some(uid) => state.set_text(&uid, &format!("edit {text}"), stamp),
            None => Ok(()),
        },
        Action::Complete { pick: p, done } => match pick(&live, *p) {
            Some(uid) => state.set_done(&uid, *done, stamp),
            None => Ok(()),
        },
        Action::Prioritize { pick: p, level } => match pick(&live, *p) {
            Some(uid) => state.set_priority(&uid, priority(*level), stamp),
            None => Ok(()),
        },
        Action::Categorize { pick: p, category } => match pick(&live, *p) {
            Some(uid) => state.set_category(&uid, category.map(|c| format!("cat {c}")), stamp),
            None => Ok(()),
        },
        Action::Remove { pick: p } => match pick(&live, *p) {
            Some(uid) => state.remove(&uid, stamp),
            None => Ok(()),
        },
        Action::Restore { pick: p } => match pick(&removed, *p) {
            Some(uid) if allow_restore => state.restore(&uid, stamp),
            _ => Ok(()),
        },
        Action::AddSubtask { pick: p, text } => match pick(&live, *p) {
            Some(uid) => state.add_subtask(&uid, &format!("sub {text}"), stamp),
            None => Ok(()),
        },
        Action::RemoveSubtask { pick: p, index } => match pick(&live, *p) {
            Some(uid) => state.remove_subtask(&uid, *index),
            None => Ok(()),
        },
        Action::SyncFrom(_) => Ok(()),
    }
}

fn merge_all<'a>(states: impl IntoIterator<Item = &'a State>) -> State {
    states
        .into_iter()
        .fold(State::new(), |acc, state| merge(&acc, state))
}

fn permutations(n: usize) -> Vec<Vec<usize>> {
    if n == 0 {
        return vec![vec![]];
    }
    let mut out = Vec::new();
    for rest in permutations(n - 1) {
        for at in 0..=rest.len() {
            let mut p = rest.clone();
            p.insert(at, n - 1);
            out.push(p);
        }
    }
    out
}

fn small_hlc() -> impl Strategy<Value = Hlc> {
    (0u64..3, 0u32..2, prop::sample::select(vec!["a", "b", "c"]))
        .prop_map(|(ms, logical, id)| Hlc::new(ms, logical, device(id)))
}

fn small_lww() -> impl Strategy<Value = Lww<u8>> {
    (0u8..3, small_hlc()).prop_map(|(value, stamp)| Lww::new(value, stamp))
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(512))]

    /// Following the protocol (observe after every merge) never yields a stale
    /// stamp, an unknown uid or a clock error.
    #[test]
    fn protocol_never_hits_unexpected_errors(h in history()) {
        let run = run(&h, true);
        prop_assert!(run.unexpected.is_empty(), "{:?}", run.unexpected);
    }

    /// merge(a, b) == merge(b, a) for any two states reachable by real histories.
    #[test]
    fn merge_is_commutative(h in history(), i in any::<usize>(), j in any::<usize>()) {
        let run = run(&h, true);
        let n = run.snapshots.len();
        let (a, b) = (&run.snapshots[i % n], &run.snapshots[j % n]);
        prop_assert_eq!(merge(a, b), merge(b, a));
    }

    /// merge(merge(a, b), c) == merge(a, merge(b, c)).
    #[test]
    fn merge_is_associative(
        h in history(),
        i in any::<usize>(),
        j in any::<usize>(),
        k in any::<usize>(),
    ) {
        let run = run(&h, true);
        let n = run.snapshots.len();
        let (a, b, c) = (&run.snapshots[i % n], &run.snapshots[j % n], &run.snapshots[k % n]);
        prop_assert_eq!(merge(&merge(a, b), c), merge(a, &merge(b, c)));
    }

    /// merge(a, a) == a, and merging the same state in again changes nothing.
    #[test]
    fn merge_is_idempotent(h in history(), j in any::<usize>()) {
        let run = run(&h, true);
        let b = &run.snapshots[j % run.snapshots.len()];
        for a in &run.snapshots {
            prop_assert_eq!(&merge(a, a), a);
            let ab = merge(a, b);
            prop_assert_eq!(merge(&ab, b), ab.clone());
            prop_assert_eq!(merge(&ab, a), ab);
        }
    }

    /// Merging with an empty replica returns the other replica unchanged.
    #[test]
    fn empty_state_is_the_identity(h in history()) {
        let run = run(&h, true);
        let empty = State::new();
        for a in &run.snapshots {
            prop_assert_eq!(&merge(a, &empty), a);
            prop_assert_eq!(&merge(&empty, a), a);
        }
    }

    /// Every step only moves a replica up the lattice: merge(before, after) == after.
    /// So an old snapshot arriving late can never undo a newer write.
    #[test]
    fn every_step_is_an_inflation(h in history()) {
        let run = run(&h, true);
        for (before, after) in &run.transitions {
            prop_assert_eq!(&merge(before, after), after);
        }
    }

    /// After concurrent adds, edits, completes and removes on three replicas,
    /// delivering their states in every order gives one identical state, and
    /// every replica shows the same tasks once each has received the others.
    #[test]
    fn replicas_converge_in_every_delivery_order(h in history()) {
        let run = run(&h, true);
        let expected = merge_all(&run.finals);
        for order in permutations(run.finals.len()) {
            let delivered = merge_all(order.iter().map(|&i| &run.finals[i]));
            prop_assert_eq!(&delivered, &expected);
        }
        for own in &run.finals {
            let mut replica = own.clone();
            for other in &run.finals {
                replica = merge(&replica, other);
            }
            prop_assert_eq!(&replica, &expected);
            let tasks = |s: &State| -> Vec<String> {
                s.to_tasks()
                    .expect("to_tasks")
                    .iter()
                    .map(|t| format!("{t:?}"))
                    .collect()
            };
            prop_assert_eq!(tasks(&replica), tasks(&expected));
        }
    }

    /// Delivering every intermediate snapshot, shuffled, with stale repeats
    /// afterwards, gives the same state as merging the final states.
    #[test]
    fn shuffled_and_repeated_delivery_converges(
        (finals, shuffled, repeats) in history().prop_flat_map(|h| {
            let run = run(&h, true);
            let len = run.snapshots.len();
            (
                Just(run.finals),
                Just(run.snapshots.clone()).prop_shuffle(),
                prop::sample::subsequence(run.snapshots, 0..=len),
            )
        })
    ) {
        let expected = merge_all(&finals);
        let delivered = merge_all(shuffled.iter().chain(repeats.iter()));
        prop_assert_eq!(delivered, expected);
    }

    /// Without restores, a task removed anywhere is removed in the converged
    /// state, whatever edits other replicas made concurrently (no resurrection,
    /// remove wins over edit).
    #[test]
    fn removal_is_never_undone_without_restore(h in history()) {
        let run = run(&h, false);
        let converged = merge_all(&run.finals);
        for snapshot in &run.snapshots {
            for record in snapshot.records().filter(|r| r.is_deleted()) {
                let merged = converged.get(record.uid());
                prop_assert!(merged.is_some_and(|r| r.is_deleted()));
            }
        }
    }

    /// Registers are a join even under misuse: equal stamps with different
    /// values still merge commutatively, associatively and idempotently.
    #[test]
    fn lww_register_is_a_semilattice(a in small_lww(), b in small_lww(), c in small_lww()) {
        prop_assert_eq!(a.merge(&b), b.merge(&a));
        prop_assert_eq!(a.merge(&b).merge(&c), a.merge(&b.merge(&c)));
        prop_assert_eq!(a.merge(&a), a.clone());
        let winner = a.merge(&b);
        prop_assert!(winner == a || winner == b);
    }

    /// The HLC order is total and consistent with equality: two stamps compare
    /// equal only if they are the same stamp, so stamps from different devices
    /// never tie.
    #[test]
    fn hlc_order_is_total(a in small_hlc(), b in small_hlc()) {
        prop_assert_eq!(a.cmp(&b) == std::cmp::Ordering::Equal, a == b);
        prop_assert_eq!(a.cmp(&b), b.cmp(&a).reverse());
        if a.device() != b.device() {
            prop_assert_ne!(a.cmp(&b), std::cmp::Ordering::Equal);
        }
    }

    /// A clock's stamps strictly increase whatever wall times it is given, and
    /// after observing a remote stamp every later stamp is greater than it.
    #[test]
    fn clock_stamps_strictly_increase(
        events in prop::collection::vec((0u64..50, proptest::option::of(small_hlc())), 1..40)
    ) {
        let mut clock = Clock::new(device("dev-a"));
        let mut previous: Option<Hlc> = None;
        let mut highest_remote: Option<Hlc> = None;
        for (now_ms, remote) in events {
            let issued = match &remote {
                Some(r) => clock.observe(r, now_ms).expect("observe"),
                None => clock.tick(now_ms).expect("tick"),
            };
            if let Some(prev) = &previous {
                prop_assert!(&issued > prev);
            }
            if let Some(r) = remote {
                highest_remote = highest_remote.max(Some(r));
            }
            if let Some(r) = &highest_remote {
                prop_assert!(&issued > r);
            }
            previous = Some(issued);
        }
    }
}
