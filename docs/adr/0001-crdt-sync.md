# ADR 0001: CRDT-based multi-device sync

- **Status:** Proposed
- **Issue:** #122 (Add a CRDT-based multi-device sync engine)
- **Scope of the first slice:** the merge model only (`src/sync.rs`). Nothing
  in this slice changes `tasks.json`, storage or any CLI behaviour.

## Context

Tasky keeps every task in one local `tasks.json`. Using it on several devices
means merging copies that changed independently, possibly while offline. The
current model cannot do that safely:

1. **Task ids collide.** `Task::id` is a sequential `u64` (max + 1), so two
   devices that each add a task both create id `n + 1` for different tasks.
2. **Deletions are not recorded.** A removed task simply disappears. A device
   that still holds it would bring it back on the next merge (resurrection).
3. **Time is coarse and implicit.** Timestamps are second-resolution strings,
   and `Task` methods read the system clock directly. Merging on such
   timestamps is ambiguous (many writes share a second) and non-deterministic.
4. **Subtasks are a plain `Vec<String>`** with no identity per entry.

The governance rule "user data is sacred" means a merge must never lose or
invent data depending on the order in which copies happen to meet.

## Decision

Use a **state-based (convergent) CRDT**. Each replica holds a full `State`.
Replicas exchange whole states and combine them with `merge(&a, &b)`, which is
a join (least upper bound) in a semilattice. A state-based design was chosen
over an operation-based one because it places no requirements on transport:
messages may be lost, duplicated, reordered or delivered as stale snapshots,
and a later merge still repairs everything.

### Time: hybrid logical clocks

Every write carries an `Hlc` stamp: `(physical_ms, logical, device_id)`.

- Stamps are ordered by physical milliseconds, then the logical counter, then
  the device id. Device ids are distinct per device, so two different stamps
  never compare equal and the order is **total**.
- A `Clock` issues stamps for one device. The caller passes in the current
  wall-clock time in milliseconds; **the sync code never reads the clock**.
  `tick` returns a stamp strictly greater than the last one, even if wall time
  goes backwards. `observe` folds in the greatest stamp seen from a remote
  state, so the device's next stamp is greater than everything it has seen.
  This makes the stamp order consistent with causality: a write made after
  seeing another write always wins over it.
- The logical counter is a `u32`. If it would overflow, the clock returns
  `TaskyError::ClockOverflow` instead of wrapping.

### Identity

Each task is a record keyed by a `TaskUid`: the `Hlc` stamp of the write that
created it. Stamps are unique per device and device ids are unique, so uids
are globally unique without randomness or coordination. The local `u64` id
stays a display and CLI concern; mapping between the two is future storage
work.

### Fields: last-writer-wins registers

`text`, `done`, `priority`, `category` and `date_string` are each an
independent last-writer-wins (`Lww`) register: the value with the greater
stamp wins. Because fields are independent, concurrent edits to different
fields of one task all survive. For example, one device completes a task
while another renames it, and after the merge the task is renamed and
completed.

If two writes ever carry an identical stamp (which a correct clock never
produces), the greater value wins. This keeps `merge` a join even when a
device misbehaves, so replicas still converge.

`created_at` is fixed when the record is created and is never edited.

### Removal: a tombstone register

Removal does not delete the record. It sets a `deleted` flag, which is itself
an `Lww<bool>` register. The record, with all its fields, stays in the state
as a tombstone, so a device that still holds the live task cannot resurrect it.

**Edit versus remove: remove wins.** Only remove and restore write the
`deleted` register. Edits write the other registers. So if one device removes
a task while another edits it concurrently, the merged task is removed,
whatever the two stamps say. The edit is not discarded: it is merged into the
tombstone's fields, so a later restore shows the edited task.

Why remove wins:

- Removing a task is a deliberate act on the whole task. An edit changes one
  part of it. Bringing back a task the user removed, because someone touched
  it elsewhere, is the resurrection problem this design exists to fix.
- It is predictable. It does not depend on whose clock is ahead, which an
  "edit after the remove wins" rule would.
- It loses no data: the concurrent edit stays in the tombstone. Showing it to
  the user (a conflict UI) is out of scope, so until that exists the edit is
  hidden, not destroyed.

A device that has already seen the removal cannot edit the task: the local
write API returns `TaskyError::UnknownTaskUid` for a removed task.

**What a later re-add means.** There are two different actions:

- **Add** always creates a new task with a new uid. Adding the same text after
  a removal gives a second, unrelated task. The old tombstone stays removed.
  Re-adding never revives anything by matching text.
- **Restore** is an explicit undo of a removal. It writes `deleted = false` at
  a fresh stamp. If the device has seen the removal, its stamp is newer, so
  the restore wins. A restore concurrent with a removal is settled like any
  other register, by stamp order. Restore is the only way a removal can be
  overturned.

### Subtasks: an add-wins observed-remove set

Subtasks are an add-wins observed-remove set (OR-set) of strings. Each add
tags its string with a fresh stamp. A remove hides only the tags it has seen.
A subtask is visible while it has at least one tag that has not been removed.
Merging takes the union of tags and of removed tags.

- A subtask added on one device while it was removed on another stays
  visible (add wins). This matches the user's most recent intent to have it.
- Concurrent removes of the same subtask both succeed.
- Visible order is each subtask's earliest live tag, then the text. This
  keeps insertion order for subtasks added on one device.

Known limitations, stated plainly:

- **Identity is the text.** Two devices adding the same text produce one
  subtask, as the current code's duplicate check already does. A legacy
  `tasks.json` with a duplicated subtask string collapses to one entry on
  import.
- **No rename or reorder.** Changing a subtask's text is a remove plus an add,
  so the subtask moves to the end. Manual reordering cannot be expressed.
- **Removing a subtask does not advance `updated_at`**, because a remove
  records the tags it hides, not a stamp of its own.
- **Tags grow without bound** until tombstones can be collected (see out of
  scope).

Whole-field last-writer-wins for the list was rejected. It would silently
drop one of two subtasks added at the same time on two devices.

## Invariants

These are enforced by the code and checked by tests in `src/sync.rs` and
`tests/sync_properties.rs`:

1. `merge` is **commutative**, **associative** and **idempotent**, so
   replicas that have received the same writes hold equal states, whatever
   the order, grouping or repetition of delivery.
2. Merging with an empty state returns the other state unchanged.
3. Every local write is an **inflation**: merging the state before a write
   with the state after it gives the state after it. Old snapshots can never
   undo newer writes.
4. A removed task stays removed through any merge, unless it is restored
   explicitly.
5. The sync code performs no I/O and never reads the clock. Given the same
   inputs, it gives the same result.
6. A local write must use a stamp greater than every stamp in the replica.
   Otherwise it returns `TaskyError::StaleStamp` instead of being silently
   ignored. In practice this means calling `Clock::observe` with
   `State::max_stamp()` after every merge.

## Consequences and trade-offs

- **State grows.** Tombstones and subtask tags are never removed in this
  design.
- **Whole-state exchange** is simple and robust but sends more data than
  deltas. Delta-state merging can be added later without changing the
  semantics.
- **Clock skew.** A device whose wall clock runs far ahead wins every
  concurrent last-writer-wins conflict until other clocks catch up, and its
  stamps pull other devices' clocks forward. This slice does not bound drift;
  rejecting remote stamps too far in the future belongs in the transport
  layer.
- **Device ids must be unique and stable.** Two devices sharing an id could
  issue equal stamps. The value tie-break keeps the merge convergent, but the
  winner would then be arbitrary. A device must also persist its last stamp
  (`Clock::resume`) so stamps never repeat after a restart.
- **Converting to `Task`** keeps text, done, priority, category, due date,
  subtasks and `created_at`. The local id and `updated_at` are regenerated:
  `updated_at` comes from the newest stamp and has second resolution.

## Out of scope for this slice

- **Transport**: how states move between devices (files, a server, peer to
  peer), authentication and encryption.
- **File format migration**: persisting `State`, the uid-to-local-id mapping
  and the clock, and migrating existing `tasks.json` files. Importing the same
  legacy file independently on two devices would create duplicate tasks, so
  migration needs its own design.
- **Conflict UI**: showing users edits that lost or were hidden by a removal.
- **Garbage collection of tombstones** and removed subtask tags, which needs
  knowledge of what every device has seen.
- Any change to existing CLI behaviour or to `tasks.json`.
