//! Conflict-free replicated task state for multi-device sync.
//!
//! This module is the first slice of issue #122. It is pure: it performs no
//! I/O and no networking, and it never reads the system clock. The caller
//! passes wall-clock time in as milliseconds, so every function here is
//! deterministic. The design, its invariants and its trade-offs are recorded
//! in `docs/adr/0001-crdt-sync.md`.
//!
//! The pieces, from the bottom up:
//!
//! - [`Hlc`]: a hybrid logical clock stamp with a total order.
//! - [`Clock`]: issues fresh [`Hlc`] stamps for one device.
//! - [`Lww`]: a last-writer-wins register ordered by [`Hlc`].
//! - [`SubtaskSet`]: an add-wins observed-remove set of subtask strings.
//! - [`TaskRecord`]: one task, keyed by a globally unique [`TaskUid`].
//! - [`State`]: one replica. [`merge`] is its join.

use crate::task::{Priority, Task, TaskyError, TaskyResult, validate_text};
use chrono::{DateTime, Utc};
use std::cmp::Ordering;
use std::collections::{BTreeMap, BTreeSet};
use std::fmt;
use std::str::FromStr;

/// Maximum length of a [`DeviceId`], in bytes.
pub const MAX_DEVICE_ID_LEN: usize = 64;

/// Identifies one device (replica).
///
/// It is the final tie-break in [`Hlc`] ordering, so every device taking part
/// in sync must have a distinct, stable id.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct DeviceId(String);

impl DeviceId {
    /// Validate a device id: 1 to 64 ASCII letters, digits, `-` or `_`.
    pub fn new(id: &str) -> TaskyResult<Self> {
        let valid = !id.is_empty()
            && id.len() <= MAX_DEVICE_ID_LEN
            && id
                .chars()
                .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_');
        if valid {
            Ok(Self(id.to_string()))
        } else {
            Err(TaskyError::InvalidSyncId(id.to_string()))
        }
    }

    /// The id as a string slice.
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl fmt::Display for DeviceId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.0)
    }
}

/// A hybrid logical clock stamp.
///
/// Stamps are ordered by physical milliseconds, then the logical counter, then
/// the device id. Device ids are distinct, so stamps from different devices
/// never compare equal and the order is total.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct Hlc {
    physical_ms: u64,
    logical: u32,
    device: DeviceId,
}

impl Hlc {
    /// Build a stamp from its parts.
    pub fn new(physical_ms: u64, logical: u32, device: DeviceId) -> Self {
        Self {
            physical_ms,
            logical,
            device,
        }
    }

    /// Wall-clock milliseconds since the Unix epoch.
    pub fn physical_ms(&self) -> u64 {
        self.physical_ms
    }

    /// Counter that orders events within one millisecond.
    pub fn logical(&self) -> u32 {
        self.logical
    }

    /// The device that issued this stamp.
    pub fn device(&self) -> &DeviceId {
        &self.device
    }
}

impl Ord for Hlc {
    fn cmp(&self, other: &Self) -> Ordering {
        self.physical_ms
            .cmp(&other.physical_ms)
            .then(self.logical.cmp(&other.logical))
            // Final tie-break: makes the order total across devices.
            .then_with(|| self.device.cmp(&other.device))
    }
}

impl PartialOrd for Hlc {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

/// Issues [`Hlc`] stamps for one device.
///
/// The caller supplies the current wall-clock time in milliseconds; the clock
/// never reads it. Issued stamps strictly increase, even if `now_ms` goes
/// backwards. Persist [`Clock::last`] with the replica and pass it to
/// [`Clock::resume`] after a restart, or stamps may repeat.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Clock {
    last: Hlc,
}

impl Clock {
    /// A fresh clock for `device` that has issued nothing yet.
    pub fn new(device: DeviceId) -> Self {
        Self {
            last: Hlc::new(0, 0, device),
        }
    }

    /// Continue from the last stamp a clock issued before a restart.
    pub fn resume(last: Hlc) -> Self {
        Self { last }
    }

    /// The device this clock issues stamps for.
    pub fn device(&self) -> &DeviceId {
        &self.last.device
    }

    /// The most recent stamp this clock issued or observed.
    pub fn last(&self) -> &Hlc {
        &self.last
    }

    /// Issue a stamp for a local write, greater than every earlier stamp.
    pub fn tick(&mut self, now_ms: u64) -> TaskyResult<Hlc> {
        let physical = self.last.physical_ms.max(now_ms);
        let logical = if physical == self.last.physical_ms {
            bump(self.last.logical)?
        } else {
            0
        };
        Ok(self.advance(physical, logical))
    }

    /// Fold in a stamp seen in remote state and issue a stamp greater than
    /// both it and every earlier local stamp.
    pub fn observe(&mut self, remote: &Hlc, now_ms: u64) -> TaskyResult<Hlc> {
        let physical = self.last.physical_ms.max(remote.physical_ms).max(now_ms);
        let logical = match (
            physical == self.last.physical_ms,
            physical == remote.physical_ms,
        ) {
            (true, true) => bump(self.last.logical.max(remote.logical))?,
            (true, false) => bump(self.last.logical)?,
            (false, true) => bump(remote.logical)?,
            (false, false) => 0,
        };
        Ok(self.advance(physical, logical))
    }

    fn advance(&mut self, physical_ms: u64, logical: u32) -> Hlc {
        self.last = Hlc::new(physical_ms, logical, self.last.device.clone());
        self.last.clone()
    }
}

fn bump(logical: u32) -> TaskyResult<u32> {
    logical.checked_add(1).ok_or(TaskyError::ClockOverflow)
}

/// A last-writer-wins register.
///
/// The write with the greater [`Hlc`] wins. If two writes carry an identical
/// stamp (which a correct clock never produces) the greater value wins, so
/// [`Lww::merge`] stays a join even when a device misbehaves.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Lww<T> {
    value: T,
    stamp: Hlc,
}

impl<T: Ord + Clone> Lww<T> {
    /// A register holding `value`, written at `stamp`.
    pub fn new(value: T, stamp: Hlc) -> Self {
        Self { value, stamp }
    }

    /// The current value.
    pub fn value(&self) -> &T {
        &self.value
    }

    /// The stamp of the write that produced the current value.
    pub fn stamp(&self) -> &Hlc {
        &self.stamp
    }

    /// Write `value` at `stamp`. Has no effect if the current write wins.
    pub fn set(&mut self, value: T, stamp: Hlc) {
        let candidate = Self::new(value, stamp);
        if candidate.beats(self) {
            *self = candidate;
        }
    }

    /// Join two registers: the winning write of the two.
    pub fn merge(&self, other: &Self) -> Self {
        if other.beats(self) {
            other.clone()
        } else {
            self.clone()
        }
    }

    fn beats(&self, other: &Self) -> bool {
        (&self.stamp, &self.value) > (&other.stamp, &other.value)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
struct Tags {
    added: BTreeSet<Hlc>,
    removed: BTreeSet<Hlc>,
}

impl Tags {
    /// The earliest add tag that no remove has observed.
    fn first_live(&self) -> Option<&Hlc> {
        self.added.iter().find(|tag| !self.removed.contains(tag))
    }
}

/// The subtasks of one task: an add-wins observed-remove set of strings.
///
/// Each add tags its string with a fresh stamp. A remove hides only the tags it
/// has observed, so an add concurrent with a remove survives it. Visible order
/// is by each subtask's earliest live tag, then by text.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct SubtaskSet {
    entries: BTreeMap<String, Tags>,
}

impl SubtaskSet {
    /// An empty set.
    pub fn new() -> Self {
        Self::default()
    }

    /// Visible subtasks, in display order.
    pub fn items(&self) -> Vec<&str> {
        let mut live: Vec<(&Hlc, &str)> = self
            .entries
            .iter()
            .filter_map(|(text, tags)| tags.first_live().map(|tag| (tag, text.as_str())))
            .collect();
        live.sort();
        live.into_iter().map(|(_, text)| text).collect()
    }

    /// Whether `text` is currently visible.
    pub fn contains(&self, text: &str) -> bool {
        self.entries
            .get(text)
            .is_some_and(|tags| tags.first_live().is_some())
    }

    /// Add a validated subtask tagged with `tag`.
    pub fn insert(&mut self, text: &str, tag: Hlc) -> TaskyResult<()> {
        let text = validate_text(text)?;
        if self.contains(&text) {
            return Err(TaskyError::DuplicateSubtask(text));
        }
        self.insert_raw(text, tag);
        Ok(())
    }

    /// Hide the visible subtask at `index` (in [`SubtaskSet::items`] order).
    pub fn remove_at(&mut self, index: usize) -> TaskyResult<()> {
        let text = self
            .items()
            .get(index)
            .map(|text| text.to_string())
            .ok_or(TaskyError::InvalidSubtaskIndex(index))?;
        if let Some(tags) = self.entries.get_mut(&text) {
            let observed = tags.added.clone();
            tags.removed.extend(observed);
        }
        Ok(())
    }

    /// Join two sets: the union of their add tags and of their removed tags.
    pub fn merge(&self, other: &Self) -> Self {
        let mut out = self.clone();
        for (text, tags) in &other.entries {
            let entry = out.entries.entry(text.clone()).or_default();
            entry.added.extend(tags.added.iter().cloned());
            entry.removed.extend(tags.removed.iter().cloned());
        }
        out
    }

    fn insert_raw(&mut self, text: String, tag: Hlc) {
        self.entries.entry(text).or_default().added.insert(tag);
    }

    fn max_stamp(&self) -> Option<&Hlc> {
        self.entries
            .values()
            .flat_map(|tags| tags.added.iter().chain(tags.removed.iter()))
            .max()
    }
}

/// The globally unique identity of a task across devices.
///
/// It is the [`Hlc`] stamp of the write that created the task, so it needs no
/// randomness or coordination. It is separate from the local, sequential
/// `Task::id`. Its text form is `<physical_ms>-<logical>-<device>`.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct TaskUid(Hlc);

impl TaskUid {
    /// The stamp of the write that created the task.
    pub fn stamp(&self) -> &Hlc {
        &self.0
    }
}

impl fmt::Display for TaskUid {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "{}-{}-{}",
            self.0.physical_ms, self.0.logical, self.0.device
        )
    }
}

impl FromStr for TaskUid {
    type Err = TaskyError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let invalid = || TaskyError::InvalidSyncId(s.to_string());
        let mut parts = s.splitn(3, '-');
        let physical_ms = parts
            .next()
            .and_then(|p| p.parse::<u64>().ok())
            .ok_or_else(invalid)?;
        let logical = parts
            .next()
            .and_then(|p| p.parse::<u32>().ok())
            .ok_or_else(invalid)?;
        let device = parts
            .next()
            .ok_or_else(invalid)
            .and_then(|p| DeviceId::new(p).map_err(|_| invalid()))?;
        Ok(Self(Hlc::new(physical_ms, logical, device)))
    }
}

/// One task in a replica.
///
/// Every field is a separate [`Lww`] register, subtasks are a [`SubtaskSet`],
/// and removal is a tombstone: the `deleted` register. A removed record keeps
/// its fields, so it cannot be resurrected by a stale copy and can still be
/// restored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TaskRecord {
    uid: TaskUid,
    created_at: String,
    text: Lww<String>,
    done: Lww<bool>,
    priority: Lww<Priority>,
    category: Lww<Option<String>>,
    date_string: Lww<Option<String>>,
    subtasks: SubtaskSet,
    deleted: Lww<bool>,
}

impl TaskRecord {
    fn create(stamp: Hlc, created_at: String, text: String, date_string: Option<String>) -> Self {
        Self {
            uid: TaskUid(stamp.clone()),
            created_at,
            text: Lww::new(text, stamp.clone()),
            done: Lww::new(false, stamp.clone()),
            priority: Lww::new(Priority::default(), stamp.clone()),
            category: Lww::new(None, stamp.clone()),
            date_string: Lww::new(date_string, stamp.clone()),
            subtasks: SubtaskSet::new(),
            deleted: Lww::new(false, stamp),
        }
    }

    /// The task's global identity.
    pub fn uid(&self) -> &TaskUid {
        &self.uid
    }

    /// Creation time, fixed when the task was created or imported.
    pub fn created_at(&self) -> &str {
        &self.created_at
    }

    /// The task text.
    pub fn text(&self) -> &str {
        self.text.value()
    }

    /// Whether the task is completed.
    pub fn done(&self) -> bool {
        *self.done.value()
    }

    /// The task priority.
    pub fn priority(&self) -> &Priority {
        self.priority.value()
    }

    /// The task category, if any.
    pub fn category(&self) -> Option<&str> {
        self.category.value().as_deref()
    }

    /// The due date string, if any.
    pub fn date_string(&self) -> Option<&str> {
        self.date_string.value().as_deref()
    }

    /// Visible subtasks, in display order.
    pub fn subtasks(&self) -> Vec<&str> {
        self.subtasks.items()
    }

    /// Whether the task is removed (a tombstone).
    pub fn is_deleted(&self) -> bool {
        *self.deleted.value()
    }

    /// The newest stamp anywhere in this record.
    pub fn updated_stamp(&self) -> &Hlc {
        let registers = [
            self.text.stamp(),
            self.done.stamp(),
            self.priority.stamp(),
            self.category.stamp(),
            self.date_string.stamp(),
            self.deleted.stamp(),
        ];
        registers
            .into_iter()
            .chain(self.subtasks.max_stamp())
            .max()
            .unwrap_or(&self.uid.0)
    }

    /// Convert to the existing [`Task`] type with local id `id`.
    ///
    /// Returns `Ok(None)` for a removed task. `updated_at` comes from
    /// [`TaskRecord::updated_stamp`], at second resolution.
    pub fn to_task(&self, id: u64) -> TaskyResult<Option<Task>> {
        if self.is_deleted() {
            return Ok(None);
        }
        Ok(Some(Task {
            id,
            text: self.text().to_string(),
            done: self.done(),
            priority: self.priority().clone(),
            category: self.category.value().clone(),
            date_string: self.date_string.value().clone(),
            subtasks: self.subtasks().into_iter().map(str::to_string).collect(),
            created_at: self.created_at.clone(),
            updated_at: Some(format_ms(self.updated_stamp().physical_ms)?),
        }))
    }

    /// Join two records with the same uid, field by field.
    fn join(&self, other: &Self) -> Self {
        Self {
            uid: self.uid.clone(),
            created_at: self.created_at.clone().max(other.created_at.clone()),
            text: self.text.merge(&other.text),
            done: self.done.merge(&other.done),
            priority: self.priority.merge(&other.priority),
            category: self.category.merge(&other.category),
            date_string: self.date_string.merge(&other.date_string),
            subtasks: self.subtasks.merge(&other.subtasks),
            deleted: self.deleted.merge(&other.deleted),
        }
    }
}

/// Format epoch milliseconds the way `Task` timestamps are written.
fn format_ms(ms: u64) -> TaskyResult<String> {
    i64::try_from(ms)
        .ok()
        .and_then(DateTime::<Utc>::from_timestamp_millis)
        .map(|dt| dt.format("%Y-%m-%d %H:%M:%S").to_string())
        .ok_or(TaskyError::TimestampOutOfRange(ms))
}

/// One replica: every task this device knows about, including tombstones.
///
/// Local writes take a stamp from this device's [`Clock`]. Each stamp must be
/// greater than every stamp in the replica, or the write is refused with
/// [`TaskyError::StaleStamp`] rather than silently losing. After merging in
/// remote state, call [`Clock::observe`] with [`State::max_stamp`].
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct State {
    records: BTreeMap<TaskUid, TaskRecord>,
}

impl State {
    /// An empty replica.
    pub fn new() -> Self {
        Self::default()
    }

    /// The record for `uid`, including a tombstone.
    pub fn get(&self, uid: &TaskUid) -> Option<&TaskRecord> {
        self.records.get(uid)
    }

    /// All records, tombstones included, in uid order.
    pub fn records(&self) -> impl Iterator<Item = &TaskRecord> {
        self.records.values()
    }

    /// Records that are not removed, in uid order.
    pub fn live(&self) -> impl Iterator<Item = &TaskRecord> {
        self.records.values().filter(|record| !record.is_deleted())
    }

    /// The newest stamp anywhere in the replica.
    pub fn max_stamp(&self) -> Option<&Hlc> {
        self.records.values().map(TaskRecord::updated_stamp).max()
    }

    /// Add a task. Its uid is `stamp`.
    pub fn add_task(
        &mut self,
        text: &str,
        date_string: Option<String>,
        stamp: Hlc,
    ) -> TaskyResult<TaskUid> {
        let text = validate_text(text)?;
        self.ensure_fresh(&stamp)?;
        let created_at = format_ms(stamp.physical_ms)?;
        let record = TaskRecord::create(stamp, created_at, text, date_string);
        let uid = record.uid.clone();
        self.records.insert(uid.clone(), record);
        Ok(uid)
    }

    /// Replace the text of a live task.
    pub fn set_text(&mut self, uid: &TaskUid, text: &str, stamp: Hlc) -> TaskyResult<()> {
        let text = validate_text(text)?;
        self.write(uid, stamp, |record, stamp| {
            record.text.set(text, stamp);
            Ok(())
        })
    }

    /// Mark a live task completed or pending.
    pub fn set_done(&mut self, uid: &TaskUid, done: bool, stamp: Hlc) -> TaskyResult<()> {
        self.write(uid, stamp, |record, stamp| {
            record.done.set(done, stamp);
            Ok(())
        })
    }

    /// Set the priority of a live task.
    pub fn set_priority(
        &mut self,
        uid: &TaskUid,
        priority: Priority,
        stamp: Hlc,
    ) -> TaskyResult<()> {
        self.write(uid, stamp, |record, stamp| {
            record.priority.set(priority, stamp);
            Ok(())
        })
    }

    /// Set or clear the category of a live task.
    pub fn set_category(
        &mut self,
        uid: &TaskUid,
        category: Option<String>,
        stamp: Hlc,
    ) -> TaskyResult<()> {
        self.write(uid, stamp, |record, stamp| {
            record.category.set(category, stamp);
            Ok(())
        })
    }

    /// Set or clear the due date of a live task.
    pub fn set_date(
        &mut self,
        uid: &TaskUid,
        date_string: Option<String>,
        stamp: Hlc,
    ) -> TaskyResult<()> {
        self.write(uid, stamp, |record, stamp| {
            record.date_string.set(date_string, stamp);
            Ok(())
        })
    }

    /// Add a subtask to a live task, tagged with `stamp`.
    pub fn add_subtask(&mut self, uid: &TaskUid, text: &str, stamp: Hlc) -> TaskyResult<()> {
        self.write(uid, stamp, |record, stamp| {
            record.subtasks.insert(text, stamp)
        })
    }

    /// Remove the visible subtask at `index` of a live task.
    ///
    /// Needs no stamp: the removal records the add tags it hides.
    pub fn remove_subtask(&mut self, uid: &TaskUid, index: usize) -> TaskyResult<()> {
        self.live_mut(uid)?.subtasks.remove_at(index)
    }

    /// Remove a live task, leaving a tombstone.
    pub fn remove(&mut self, uid: &TaskUid, stamp: Hlc) -> TaskyResult<()> {
        self.write(uid, stamp, |record, stamp| {
            record.deleted.set(true, stamp);
            Ok(())
        })
    }

    /// Undo the removal of a task. Does nothing if the task is live.
    pub fn restore(&mut self, uid: &TaskUid, stamp: Hlc) -> TaskyResult<()> {
        self.ensure_fresh(&stamp)?;
        let record = self
            .records
            .get_mut(uid)
            .ok_or_else(|| TaskyError::UnknownTaskUid(uid.to_string()))?;
        if record.is_deleted() {
            record.deleted.set(false, stamp);
        }
        Ok(())
    }

    /// Import an existing [`Task`] as a new record, stamped by `clock`.
    ///
    /// Text, done, priority, category, due date, subtask order and
    /// `created_at` are kept as they are. The local `id` is not: the new
    /// record is identified by its uid. Duplicate subtask strings collapse.
    pub fn import_task(
        &mut self,
        task: &Task,
        clock: &mut Clock,
        now_ms: u64,
    ) -> TaskyResult<TaskUid> {
        let stamp = clock.tick(now_ms)?;
        self.ensure_fresh(&stamp)?;
        let mut record = TaskRecord::create(
            stamp.clone(),
            task.created_at.clone(),
            task.text.clone(),
            task.date_string.clone(),
        );
        record.done = Lww::new(task.done, stamp.clone());
        record.priority = Lww::new(task.priority.clone(), stamp.clone());
        record.category = Lww::new(task.category.clone(), stamp);
        for subtask in &task.subtasks {
            if !record.subtasks.contains(subtask) {
                let tag = clock.tick(now_ms)?;
                record.subtasks.insert_raw(subtask.clone(), tag);
            }
        }
        let uid = record.uid.clone();
        self.records.insert(uid.clone(), record);
        Ok(uid)
    }

    /// Live tasks as the existing [`Task`] type, in uid order.
    ///
    /// Local ids are numbered from 1 by position. They are not stable across
    /// merges; a persistent uid-to-id mapping is future storage work.
    pub fn to_tasks(&self) -> TaskyResult<Vec<Task>> {
        let mut tasks = Vec::new();
        for record in self.live() {
            let id = tasks.len() as u64 + 1;
            if let Some(task) = record.to_task(id)? {
                tasks.push(task);
            }
        }
        Ok(tasks)
    }

    fn ensure_fresh(&self, stamp: &Hlc) -> TaskyResult<()> {
        match self.max_stamp() {
            Some(max) if stamp <= max => Err(TaskyError::StaleStamp),
            _ => Ok(()),
        }
    }

    fn live_mut(&mut self, uid: &TaskUid) -> TaskyResult<&mut TaskRecord> {
        match self.records.get_mut(uid) {
            Some(record) if !record.is_deleted() => Ok(record),
            _ => Err(TaskyError::UnknownTaskUid(uid.to_string())),
        }
    }

    fn write(
        &mut self,
        uid: &TaskUid,
        stamp: Hlc,
        apply: impl FnOnce(&mut TaskRecord, Hlc) -> TaskyResult<()>,
    ) -> TaskyResult<()> {
        self.ensure_fresh(&stamp)?;
        apply(self.live_mut(uid)?, stamp)
    }
}

/// Join two replicas.
///
/// Records are matched by uid and joined field by field; a record present in
/// only one replica is kept as it is. The result is the same whatever the
/// order, grouping or repetition of merges.
pub fn merge(a: &State, b: &State) -> State {
    let mut records = a.records.clone();
    for (uid, theirs) in &b.records {
        let joined = match records.get(uid) {
            Some(ours) => ours.join(theirs),
            None => theirs.clone(),
        };
        records.insert(uid.clone(), joined);
    }
    State { records }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn dev(id: &str) -> DeviceId {
        DeviceId::new(id).expect("valid test device id")
    }

    fn stamp(ms: u64, logical: u32, device: &str) -> Hlc {
        Hlc::new(ms, logical, dev(device))
    }

    /// A device: one replica and its clock.
    struct Replica {
        state: State,
        clock: Clock,
    }

    impl Replica {
        fn new(device: &str) -> Self {
            Self {
                state: State::new(),
                clock: Clock::new(dev(device)),
            }
        }

        fn tick(&mut self, now_ms: u64) -> Hlc {
            self.clock.tick(now_ms).expect("clock tick")
        }

        /// Merge in another replica's state and observe it, as the protocol requires.
        fn receive(&mut self, other: &State, now_ms: u64) {
            self.state = merge(&self.state, other);
            if let Some(max) = self.state.max_stamp().cloned() {
                self.clock.observe(&max, now_ms).expect("clock observe");
            }
        }
    }

    // ---- Device ids, stamps and uids ----

    #[test]
    fn device_id_rejects_bad_input() {
        assert!(DeviceId::new("laptop-1_a").is_ok());
        for bad in ["", "has space", "dot.dot", "ünï", &"x".repeat(65)] {
            assert!(
                matches!(DeviceId::new(bad), Err(TaskyError::InvalidSyncId(_))),
                "{bad:?} should be rejected"
            );
        }
    }

    #[test]
    fn hlc_orders_by_physical_then_logical_then_device() {
        assert!(stamp(1, 9, "z") < stamp(2, 0, "a"));
        assert!(stamp(2, 0, "z") < stamp(2, 1, "a"));
        assert!(stamp(2, 1, "a") < stamp(2, 1, "b"));
        assert_ne!(stamp(2, 1, "a"), stamp(2, 1, "b"));
    }

    #[test]
    fn task_uid_round_trips_through_text() {
        let uid = TaskUid(stamp(1_700_000_000_123, 4, "phone-2"));
        let text = uid.to_string();
        assert_eq!(text, "1700000000123-4-phone-2");
        assert_eq!(text.parse::<TaskUid>().expect("parse uid"), uid);
    }

    #[test]
    fn task_uid_rejects_malformed_text() {
        for bad in [
            "",
            "12",
            "12-3",
            "x-3-dev",
            "12-y-dev",
            "12-3-",
            "12-3-bad dev",
        ] {
            assert!(
                matches!(bad.parse::<TaskUid>(), Err(TaskyError::InvalidSyncId(_))),
                "{bad:?} should be rejected"
            );
        }
    }

    // ---- Clock ----

    #[test]
    fn tick_is_strictly_increasing_even_if_time_goes_backwards() {
        let mut clock = Clock::new(dev("a"));
        let first = clock.tick(1_000).expect("tick");
        let second = clock.tick(1_000).expect("tick");
        let third = clock.tick(10).expect("tick");
        assert!(first < second && second < third);
        assert_eq!(third.physical_ms(), 1_000);
        assert_eq!(third.logical(), 2);
    }

    #[test]
    fn observe_moves_past_remote_stamp() {
        let mut clock = Clock::new(dev("a"));
        clock.tick(100).expect("tick");
        let remote = stamp(500, 7, "b");
        let seen = clock.observe(&remote, 200).expect("observe");
        assert!(seen > remote);
        assert!(clock.tick(0).expect("tick") > remote);
    }

    #[test]
    fn logical_overflow_is_an_error_not_a_wrap() {
        let mut clock = Clock::resume(stamp(5, u32::MAX, "a"));
        assert!(matches!(clock.tick(5), Err(TaskyError::ClockOverflow)));
        let mut clock = Clock::new(dev("a"));
        let remote = stamp(5, u32::MAX, "b");
        assert!(matches!(
            clock.observe(&remote, 0),
            Err(TaskyError::ClockOverflow)
        ));
    }

    // ---- Registers ----

    #[test]
    fn lww_later_stamp_wins_in_either_order() {
        let early = Lww::new("old".to_string(), stamp(1, 0, "a"));
        let late = Lww::new("new".to_string(), stamp(2, 0, "b"));
        assert_eq!(early.merge(&late).value(), "new");
        assert_eq!(late.merge(&early).value(), "new");
    }

    #[test]
    fn lww_set_ignores_older_write() {
        let mut reg = Lww::new(1u8, stamp(5, 0, "a"));
        reg.set(2, stamp(4, 0, "a"));
        assert_eq!(*reg.value(), 1);
        reg.set(3, stamp(6, 0, "a"));
        assert_eq!(*reg.value(), 3);
    }

    #[test]
    fn lww_identical_stamp_falls_back_to_value_order() {
        let x = Lww::new(1u8, stamp(5, 0, "a"));
        let y = Lww::new(2u8, stamp(5, 0, "a"));
        assert_eq!(x.merge(&y), y.merge(&x));
        assert_eq!(*x.merge(&y).value(), 2);
    }

    // ---- The scenarios the ADR names ----

    #[test]
    fn identical_physical_and_logical_tie_is_broken_by_device_id() {
        let mut a = Replica::new("a");
        let mut b = Replica::new("b");
        let s = a.tick(100);
        let uid = a.state.add_task("buy milk", None, s).expect("add");
        b.receive(&a.state, 100);
        a.receive(&b.state, 100);

        // Both devices write at exactly the same (ms, logical). Only the device differs.
        let ta = stamp(500, 0, "a");
        let tb = stamp(500, 0, "b");
        // Value order deliberately disagrees with device order: "zebra" > "apple".
        a.state.set_text(&uid, "zebra", ta).expect("edit on a");
        b.state.set_text(&uid, "apple", tb).expect("edit on b");

        let ab = merge(&a.state, &b.state);
        let ba = merge(&b.state, &a.state);
        assert_eq!(ab, ba);
        let record = ab.get(&uid).expect("record");
        // Device "b" > "a", so b's write wins. If the device tie-break were removed,
        // the stamps would compare equal and the value fallback would pick "zebra".
        assert_eq!(record.text(), "apple");
    }

    #[test]
    fn concurrent_edit_versus_remove_remove_wins_and_keeps_the_edit() {
        let mut a = Replica::new("a");
        let mut b = Replica::new("b");
        let s = a.tick(100);
        let uid = a.state.add_task("draft", None, s).expect("add");
        b.receive(&a.state, 100);

        // a removes early; b edits later by wall clock, without having seen the removal.
        let s = a.tick(200);
        a.state.remove(&uid, s).expect("remove");
        let s = b.tick(900);
        b.state.set_text(&uid, "final", s).expect("edit");
        let s = b.tick(901);
        b.state.set_done(&uid, true, s).expect("complete");

        for merged in [merge(&a.state, &b.state), merge(&b.state, &a.state)] {
            let record = merged.get(&uid).expect("record kept as tombstone");
            assert!(
                record.is_deleted(),
                "remove must win over a concurrent edit"
            );
            assert_eq!(record.text(), "final", "the edit is kept in the tombstone");
            assert!(record.done());
            assert_eq!(merged.live().count(), 0);
            assert!(merged.to_tasks().expect("to_tasks").is_empty());
        }
    }

    #[test]
    fn removed_task_is_not_resurrected_by_a_stale_copy() {
        let mut a = Replica::new("a");
        let mut b = Replica::new("b");
        let s = a.tick(100);
        let uid = a.state.add_task("old", None, s).expect("add");
        b.receive(&a.state, 100);
        let s = a.tick(200);
        a.state.remove(&uid, s).expect("remove");

        // b still holds the live task and syncs it back, repeatedly.
        a.receive(&b.state, 300);
        a.receive(&b.state, 300);
        assert!(a.state.get(&uid).expect("record").is_deleted());
        b.receive(&a.state, 300);
        assert!(b.state.get(&uid).expect("record").is_deleted());
    }

    #[test]
    fn edits_to_a_task_already_seen_as_removed_are_refused() {
        let mut a = Replica::new("a");
        let s = a.tick(100);
        let uid = a.state.add_task("gone", None, s).expect("add");
        let s = a.tick(101);
        a.state.remove(&uid, s).expect("remove");
        let s = a.tick(102);
        assert!(matches!(
            a.state.set_text(&uid, "zombie", s),
            Err(TaskyError::UnknownTaskUid(_))
        ));
        assert!(matches!(
            a.state.remove_subtask(&uid, 0),
            Err(TaskyError::UnknownTaskUid(_))
        ));
    }

    #[test]
    fn remove_then_re_add_creates_a_new_task_and_leaves_the_tombstone() {
        let mut a = Replica::new("a");
        let mut b = Replica::new("b");
        let s = a.tick(100);
        let old = a.state.add_task("water plants", None, s).expect("add");
        b.receive(&a.state, 100);

        let s = a.tick(200);
        a.state.remove(&old, s).expect("remove");
        let s = a.tick(300);
        let new = a.state.add_task("water plants", None, s).expect("re-add");
        assert_ne!(old, new);

        // b never saw the removal; merging must not revive the old task.
        let merged = merge(&b.state, &a.state);
        let live: Vec<_> = merged.live().map(|r| r.uid().clone()).collect();
        assert_eq!(live, vec![new]);
        assert!(merged.get(&old).expect("tombstone").is_deleted());
    }

    #[test]
    fn restore_after_seeing_the_remove_wins() {
        let mut a = Replica::new("a");
        let mut b = Replica::new("b");
        let s = a.tick(100);
        let uid = a.state.add_task("undo me", None, s).expect("add");
        let s = a.tick(200);
        a.state.remove(&uid, s).expect("remove");
        b.receive(&a.state, 150); // b's clock is behind, yet its restore still wins
        let s = b.tick(150);
        b.state.restore(&uid, s).expect("restore");

        let merged = merge(&a.state, &b.state);
        assert!(!merged.get(&uid).expect("record").is_deleted());
        assert_eq!(merged, merge(&b.state, &a.state));
    }

    #[test]
    fn concurrent_restore_and_remove_resolve_by_stamp() {
        let mut a = Replica::new("a");
        let mut b = Replica::new("b");
        let s = a.tick(100);
        let uid = a.state.add_task("flip", None, s).expect("add");
        let s = a.tick(110);
        a.state.remove(&uid, s).expect("remove");
        b.receive(&a.state, 120);
        a.receive(&b.state, 120);

        let s = a.tick(130);
        a.state.restore(&uid, s).expect("restore on a");
        // Without seeing a's restore, b restores and then removes again, with
        // later stamps than a's restore.
        let s = b.tick(140);
        b.state.restore(&uid, s).expect("restore on b");
        let s = b.tick(150);
        b.state.remove(&uid, s).expect("remove on b");

        let merged = merge(&a.state, &b.state);
        assert!(
            merged.get(&uid).expect("record").is_deleted(),
            "later remove wins"
        );
        assert_eq!(merged, merge(&b.state, &a.state));
    }

    #[test]
    fn merge_with_an_empty_replica_is_identity() {
        let mut a = Replica::new("a");
        let s = a.tick(100);
        let uid = a.state.add_task("one", None, s).expect("add");
        let s = a.tick(101);
        a.state.add_subtask(&uid, "step", s).expect("subtask");
        let empty = State::new();
        assert_eq!(merge(&a.state, &empty), a.state);
        assert_eq!(merge(&empty, &a.state), a.state);
        assert_eq!(merge(&empty, &empty), empty);
    }

    #[test]
    fn concurrent_edits_to_different_fields_all_survive() {
        let mut a = Replica::new("a");
        let mut b = Replica::new("b");
        let s = a.tick(100);
        let uid = a.state.add_task("report", None, s).expect("add");
        b.receive(&a.state, 100);

        let s = a.tick(200);
        a.state.set_done(&uid, true, s).expect("done");
        let s = b.tick(200);
        b.state.set_text(&uid, "quarterly report", s).expect("text");
        let s = b.tick(201);
        b.state
            .set_priority(&uid, Priority::High, s)
            .expect("priority");

        let merged = merge(&a.state, &b.state);
        let record = merged.get(&uid).expect("record");
        assert!(record.done());
        assert_eq!(record.text(), "quarterly report");
        assert_eq!(record.priority(), &Priority::High);
    }

    #[test]
    fn subtask_add_wins_over_concurrent_remove() {
        let mut a = Replica::new("a");
        let mut b = Replica::new("b");
        let s = a.tick(100);
        let uid = a.state.add_task("trip", None, s).expect("add");
        let s = a.tick(101);
        a.state.add_subtask(&uid, "pack", s).expect("subtask");
        b.receive(&a.state, 101);

        a.state.remove_subtask(&uid, 0).expect("remove subtask");
        // b removes and adds "pack" again, concurrently with a's removal.
        b.state.remove_subtask(&uid, 0).expect("remove on b");
        let s = b.tick(102);
        b.state.add_subtask(&uid, "pack", s).expect("re-add on b");

        let merged = merge(&a.state, &b.state);
        assert_eq!(merged.get(&uid).expect("record").subtasks(), vec!["pack"]);
        assert_eq!(merged, merge(&b.state, &a.state));
    }

    #[test]
    fn subtask_validation_and_index_errors() {
        let mut a = Replica::new("a");
        let s = a.tick(1);
        let uid = a.state.add_task("t", None, s).expect("add");
        let s = a.tick(2);
        a.state.add_subtask(&uid, "x", s).expect("subtask");
        let s = a.tick(3);
        assert!(matches!(
            a.state.add_subtask(&uid, "x", s),
            Err(TaskyError::DuplicateSubtask(_))
        ));
        let s = a.tick(4);
        assert!(matches!(
            a.state.add_subtask(&uid, "  ", s),
            Err(TaskyError::EmptyTaskText)
        ));
        assert!(matches!(
            a.state.remove_subtask(&uid, 5),
            Err(TaskyError::InvalidSubtaskIndex(5))
        ));
    }

    #[test]
    fn stale_stamp_is_refused_not_silently_dropped() {
        let mut a = Replica::new("a");
        let s = a.tick(100);
        let uid = a.state.add_task("t", None, s).expect("add");
        let stale = stamp(50, 0, "a");
        assert!(matches!(
            a.state.set_text(&uid, "late", stale.clone()),
            Err(TaskyError::StaleStamp)
        ));
        assert!(matches!(
            a.state.add_task("x", None, stale),
            Err(TaskyError::StaleStamp)
        ));
        assert_eq!(a.state.get(&uid).expect("record").text(), "t");
    }

    #[test]
    fn add_task_validates_text() {
        let mut a = Replica::new("a");
        let s = a.tick(1);
        assert!(matches!(
            a.state.add_task(" \t ", None, s),
            Err(TaskyError::EmptyTaskText)
        ));
    }

    #[test]
    fn unknown_uid_is_an_error() {
        let mut a = Replica::new("a");
        let ghost = TaskUid(stamp(1, 0, "zz"));
        let s = a.tick(10);
        assert!(matches!(
            a.state.set_done(&ghost, true, s.clone()),
            Err(TaskyError::UnknownTaskUid(_))
        ));
        assert!(matches!(
            a.state.restore(&ghost, s),
            Err(TaskyError::UnknownTaskUid(_))
        ));
    }

    // ---- Conversion to and from Task ----

    #[test]
    fn import_then_to_tasks_keeps_task_content() {
        let task = Task {
            id: 42,
            text: "legacy".to_string(),
            done: true,
            priority: Priority::Critical,
            category: Some("work".to_string()),
            date_string: Some("2027-01-02".to_string()),
            subtasks: vec!["b-step".to_string(), "a-step".to_string()],
            created_at: "2026-01-01 08:00:00".to_string(),
            updated_at: None,
        };
        let mut state = State::new();
        let mut clock = Clock::new(dev("a"));
        let uid = state
            .import_task(&task, &mut clock, 1_765_000_000_000)
            .expect("import");
        let tasks = state.to_tasks().expect("to_tasks");
        assert_eq!(tasks.len(), 1);
        let out = &tasks[0];
        assert_eq!(out.id, 1);
        assert_eq!(out.text, task.text);
        assert!(out.done);
        assert_eq!(out.priority, Priority::Critical);
        assert_eq!(out.category, task.category);
        assert_eq!(out.date_string, task.date_string);
        assert_eq!(out.subtasks, task.subtasks, "subtask order is kept");
        assert_eq!(out.created_at, task.created_at);
        assert_eq!(out.updated_at.as_deref(), Some("2025-12-06 05:46:40"));
        assert_eq!(state.get(&uid).expect("record").uid(), &uid);
    }

    #[test]
    fn import_collapses_duplicate_subtasks() {
        let mut task = Task::new("dups".to_string(), None);
        task.subtasks = vec!["x".to_string(), "x".to_string()];
        let mut state = State::new();
        let mut clock = Clock::new(dev("a"));
        state.import_task(&task, &mut clock, 1).expect("import");
        assert_eq!(state.to_tasks().expect("to_tasks")[0].subtasks, vec!["x"]);
    }

    #[test]
    fn to_task_reports_out_of_range_timestamps() {
        let mut state = State::new();
        let s = stamp(u64::MAX, 0, "a");
        assert!(matches!(
            state.add_task("far future", None, s),
            Err(TaskyError::TimestampOutOfRange(_))
        ));
    }

    #[test]
    fn to_task_on_tombstone_is_none() {
        let mut a = Replica::new("a");
        let s = a.tick(1_000);
        let uid = a.state.add_task("x", None, s).expect("add");
        let s = a.tick(2_000);
        a.state.remove(&uid, s).expect("remove");
        let record = a.state.get(&uid).expect("record");
        assert!(record.to_task(1).expect("convert").is_none());
    }
}
