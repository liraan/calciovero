# Offer ID Linkage and Trace Plugin Update Implementation Plan

**Goal:** Link `offer_id` from off-ball scene to carrier decisions in `thought.rs` and implement deferred resolutions in the trace plugin.

**Architecture:**
1.  Propagate `offer_id` from `off-ball` choice to carrier decisions via the match context.
2.  Update `thought.rs` to associate `offer_id` with candidates.
3.  Implement `resolved` records and `possession_seq` in `trace.rs`.

**Tech Stack:** Rust, Serde.

**Spec:** Trace implementation (ADR-123).

## Global Constraints

- Trace schema must be append-only.
- IDs must be stable and deterministic across equivalent runs.
- `MatchState` must remain serializable.

## Review Focus

1.  **Non-deterministic `offer_id` generation:** Ensure ID generation relies on stable `decision_id` components, not iteration order.
2.  **Incorrect linkage:** Options not derived from an offer must remain `None`.
3.  **Performance overhead:** Trace emission must remain efficient.
4.  **Incomplete deferred records:** Ensure `resolved` events properly link back to `action_id`.
5.  **Serializing `MatchState`:** Ensure new fields don't break binary compatibility.

---

## Task 1: Propagate `offer_id` from `off-ball` to Carrier Decision

**Files:**
- Modify: `L0-match/crates/ds-orchestrator/src/offball.rs`
- Modify: `L0-match/crates/ds-match/src/plugins/thought.rs`
- Test: `L0-match/crates/ds-orchestrator/tests/movement.rs`

**Interfaces:**
- Consumes: `ds_orchestrator::offball` logic.
- Produces: `Option<String>` for `offer_id` in carrier decision context.

- [ ] **Step 1: Modify `ds_orchestrator` to include `offer_id` in `OfferedZone` and `choose_offer_place`**
- [ ] **Step 2: Update `thought.rs` to link `offer_id` during candidate generation**
- [ ] **Step 3: Add unit tests in `movement.rs` to verify stable `offer_id` generation**
- [ ] **Step 4: Commit**

## Task 2: Implement Deferred Resolutions and `possession_seq`

**Files:**
- Modify: `L0-match/crates/ds-match/src/trace.rs`
- Modify: `L0-match/crates/ds-match/src/plugins/thought.rs`

**Interfaces:**
- Consumes: Carrier decision records.
- Produces: `ResolvedRecord` with `action_id` linkage.

- [ ] **Step 1: Update `TraceSink` and `trace.rs` schema for `ResolvedRecord`**
- [ ] **Step 2: Update `thought.rs` to emit `resolved` events**
- [ ] **Step 3: Ensure `possession_seq` is correctly propagated**
- [ ] **Step 4: Commit**

## Task 3: Regression and Verification

**Files:**
- None (Run existing tests)

**Interfaces:**
- Consumes: Updated `ds-reference` and `ds-match` binaries.

- [ ] **Step 1: Run trace-on/off on seeds 42–51**
- [ ] **Step 2: Compare digests and ensure 100% neutrality**
- [ ] **Step 3: Final verification of `MatchState` serialization**
- [ ] **Step 4: Commit**
