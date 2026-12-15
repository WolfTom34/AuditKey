# DESIGN — Alliance Audit Key (AAK) — Démonstrateur intégré V0 (Étapes 3 à 8)
Status: Validated
Source: docs/CONTEXT.md (Validated)

> **Note production (28 novembre 2026)** : G-08 est retiré et remplacé par
> `docs/ACCEPTANCE-PRODUCTION.md`. Les références G-08 de ce document sont **historiques** ;
> elles ne sont plus une gate active. Le plan de référence est `docs/PRODUCTION-PLAN.md`.

> **Lecture actuelle (14 décembre 2026)** : les entrées datées de ce document sont des
> instantanés. Les statuts courants sont dans `capabilities/v1/manifest.json`,
> `docs/PRODUCTION-SCOPE.md`, `docs/ACCEPTANCE-PRODUCTION.md`,
> `docs/ALIGNMENT-V3/QUALIFICATION-STATUS.md` et
> `docs/ALIGNMENT-V3/LOT5-RELEASE-READINESS.md`. F1–F3 ont notamment aligné `R01` Windows,
> `NET00/NET01`, `H09/H11` et `R13` sur le code réel.

---

## 1. Data flow (ASCII)

### 1.1 Workspace & Crate Boundaries (Strict Separation of Powers)

```text
+---------------------------------------------------------------------------------------------------+
|                                   FRONTEND (Tauri Webview / TS)                                   |
|  - Cockpit UI (Stages 3..8 views, simulation banners, capability manifest, incident console)      |
|  - SECRET_UI component (captures PINs/codes -> receives/sends opaque SecretHandle only)           |
|  - Alfred Panel (renders static/approved pedagogical blocks; zero shell/network/secret access)    |
+-------------------------------------------------+-------------------------------------------------+
                                                  | TypedUiEvent / ViewProjection (Tauri IPC)
                                                  v
+---------------------------------------------------------------------------------------------------+
|                                  CRATE: src-tauri (Application Host)                              |
|  - Owns the single MissionOrchestrator instance & background Supervisor task                      |
|  - Routes TypedUiEvent & SupervisorSignal -> aak-core pure transitions + aak-ports execution      |
+-----------------------+---------------------------------------------------+-----------------------+
                        |                                                   |
                        v (pure sync calls, &MissionState)                  v (trait calls via Ports)
+-----------------------------------------------+   +-----------------------------------------------+
|               CRATE: aak-core                 |   |               CRATE: aak-ports                |
|  - Pure deterministic state machine (3 -> 8)  |   |  - 10 bounded Port traits                     |
|  - Zero I/O, zero async, zero sys/net calls   |   |  - CommitOutcome<T>, AuthorityContext         |
|  - SoA HostCoverageMatrix (10*num >= 7*den)   |   |  - EnvironmentMode (Production | Test)        |
|  - Guards: Bootstrap, ScopeGuard, P1/P2/P3    |   |  - EvidenceOrigin (Real | Simulated{hyp_id})  |
|  - Naming engine NOM-PC-V1 & auto-match rules |   |  - Open Points & Test Hypotheses registry     |
+-----------------------------------------------+   +-----------------------+-----------------------+
                                                                            |
                                           +--------------------------------+--------------------------------+
                                           |                                                                 |
                                           v (TEST / Lab Simulators & Journal)                               v (REAL Read-Only Local Collectors)
+--------------------------------------------------------------------------+   +-------------------------------------------------------------+
|                         CRATE: aak-adapters-sim                          |   |                 CRATE: aak-collectors-real                  |
|  - File-backed transactional store on mounted volumes Clé A & Clé B      |   |  - macOS & Windows bounded read-only local collectors       |
|    (intent -> fsync -> commit -> SHA-256 readback verification)          |   |  - HST01 local identity (hostname, OS, hardware UUID)       |
|  - Deterministic TEST doubles (NET00..08, R01..24, H01..26, REM01..06)   |   |  - M01 (OS/Updates), M02 (Firewall/AV), M03 (Disk/Boot)     |
|  - Incident Injector (KEY_REMOVED, COMMIT_UNKNOWN, INACTIVITY_10M, etc.) |   |  - Strict timeout & max_bytes budget; zero shell injection  |
+--------------------------------------------------------------------------+   +-------------------------------------------------------------+
```

### 1.2 End-to-End Mission Data Flow (Stages 3 → 8)

```text
[Mounted Volume Clé A]                   [User / Actor (DIRECTOR | AUDITOR | BOOTSTRAP)]
 (Prepared Mission + Journal)                     |
          |                                       | 1. TypedUiEvent + optional SecretHandle
          v                                       v
+-------------------+                    +----------------------------------------------------+
|Supervisor Hardware| --(Preempts on)--> |           MissionOrchestrator (Hot Loop)           |
| & Session Monitor |   KEY_REMOVED /    |  a) Check CommitGate (block all if COMMIT_UNKNOWN) |
| (10m lock / 72h)  |   INACTIVITY_10M   |  b) Validate AuthorityContext & SessionLockState   |
+-------------------+                    |  c) Validate Stage & Guard preconditions (aak-core)|
                                         +------------------------+---------------------------+
                                                                  |
          +-------------------------------------------------------+-------------------------------------------------------+
          | (Pure State Transition)                               | (Bounded Port Execution)                              | (Pedagogical Query)
          v                                                       v                                                       v
+-----------------------------------+           +-------------------------------------------+           +-----------------------------------+
|     aak-core::TransitionEngine    |           |       Bounded Executor (aak-ports)        |           |    AlfredLocalPort (Read-Only)    |
|                                   |           | - Stage 6: NET00..01 -> ScopeGuard ->     |           | - Static approved catalog lookup  |
| - Stage 3: Normalize Envelope ID  |           |   NET02..08 (NET07 passive) -> R01..R24   |           |   (S01..S07, D01..D07, Critical   |
|   (trim U+0020 ends, ascii lower) |           | - Stage 7: Local Host H01..H26 (M01..M08) |           |   finding "Aide Alfred")          |
| - Stage 4: S01..S07 & Mode confirm|           |   -> Close Baseline (P1) -> EC REM01..06  |           | - Zero secrets, zero mutations    |
| - Stage 5: D01..D07 & Epoch 72h   |           |   with pre_state_digest & readback (P2/P3)|           +-----------------------------------+
| - Stage 6: Auto-match & NOM-PC-V1 |           +---------------------+---------------------+
| - Stage 7: SoA Baseline & EC Gate |                                 | Raw Bounded Output + CapabilitySupport + EvidenceOrigin
| - Stage 8: 10*num >= 7*den Gate   |                                 v
+-----------------+-----------------+           +-------------------------------------------+
                  |                             |   CatalogRulesPort (Deterministic Engine) |
                  |                             | - Evaluates Evidence -> Finding + Priority|
                  |                             | - Preserves UNKNOWN / PARTIAL / gaps      |
                  |                             +---------------------+---------------------+
                  |                                                   |
                  +-------------------------+-------------------------+
                                            | Proposed MutationDelta + EvidenceArtifact
                                            v
                  +---------------------------------------------------+
                  |   StoreRecoveryPort::commit_delta (Clé A only)    |
                  | 1. Check capacity budget on Clé A                 |
                  | 2. Write intent(rev+1) + fsync                    |
                  | 3. Write state/artifact(rev+1) + fsync            |
                  | 4. Re-read & verify SHA-256 digest                |
                  +---------+-------------------------------+---------+
                            |                               |
       CONFIRMED / ALREADY  |                               | COMMIT_UNKNOWN / IO_INTERRUPTED
                            v                               v
        +---------------------------------------+   +---------------------------------------+
        | Advance Hot MissionState (rev+1)      |   | Enter CommitGate::BlockedUnknown      |
        | Emit ViewProjection to Tauri UI       |   | Zero auto-replay; require explicit    |
        | (Stage 8: Publish -> 60s Secret ->    |   | StoreRecoveryPort::reconcile()        |
        |  Verified Backup on Clé B -> CLOSED)  |   +---------------------------------------+
        +---------------------------------------+
```

---

## 2. DOD layout (SoA vs AoS, hot/cold split, contiguity, repr)

### 2.1 Hot vs Cold Split Rationale

In an AAK mission, 95% of data volume is **cold** (pedagogical prose `S01..S07`, raw collector outputs, full JSON/PDF deliverables, historical superseded declarations, audit log lines), while 100% of safety invariants depend on a small, deterministic **hot** working set evaluated on every UI event, collector completion, and supervisor tick (every 250 ms).

We enforce a strict **Hot / Cold Split**:
- **Hot State (`MissionStateHot`)**: Kept contiguous in RAM, fixed-capacity or pre-allocated, zero heap allocations during guard evaluation, coverage computation, or supervisor preemption.
- **Cold Data (`ArtifactArena` / Out-of-line Store on `Clé A`)**: Stored on `Clé A` (and cached in an immutable append-only cold arena when needed for UI projection), referenced from hot state exclusively by compact 40-byte value handles (`ArtifactRef` / `EvidenceRef`).

### 2.2 Structure of Arrays (SoA) for Host Coverage & Rule Evaluation (`HostCoverageSoA`)

Stage 7 and Stage 8 require evaluating coverage and guard invariants across all included hosts and all **26 host controls (`H01..H26`)**.
- Because there are exactly 26 host controls, every per-host boolean property over `H01..H26` fits inside a single **32-bit unsigned integer (`u32`) bitmask** (bits `0..=25`, bits `26..=31` reserved zero).
- Similarly, in Stage 6, the **24 network controls (`R01..R24`)** fit inside a single **`u32` bitmask** (bits `0..=23`).
- In Stage 7, the **17 catalogue remediations (`REM01..REM22`)** fit inside a single **`u32` bitmask** (bits `0..=16`).

Instead of an Array of Structures (`Vec<HostAuditObject>` containing nested `HashMap<ControlId, FindingStruct>`), we layout `HostCoverageSoA` as parallel contiguous arrays indexed by `HostSlotIdx(u16)` up to `MAX_INCLUDED_HOSTS = 64`:

```text
HostSlotIdx:          0        1        2       ...   N-1   (Contiguous in L1 cache)
                   +--------+--------+--------+-----+--------+
asset_ids:         | Asset0 | Asset1 | Asset2 | ... | AssetN |  [AssetId; 64] (16 B each = 1024 B)
                   +--------+--------+--------+-----+--------+
baseline_state:    | Closed | Closed |  Open  | ... | Closed |  [BaselineStatus; 64] (1 B each = 64 B)
                   +--------+--------+--------+-----+--------+
applicable_mask:   | 0x3FF..| 0x3FB..| 0x3FF..| ... | 0x3FB..|  [u32; 64] (256 B) -> Bit k=1 if H(k+1) applicable
                   +--------+--------+--------+-----+--------+
covered_mask:      | 0x3F0..| 0x2A0..| 0x000..| ... | 0x3FB..|  [u32; 64] (256 B) -> Bit k=1 if proven finding
                   +--------+--------+--------+-----+--------+
unknown_fail_mask: | 0x00F..| 0x11B..| 0x3FF..| ... | 0x000..|  [u32; 64] (256 B) -> Refused/Failed/Unknown/Absent
                   +--------+--------+--------+-----+--------+
unfavorable_mask:  | 0x040..| 0x020..| 0x000..| ... | 0x010..|  [u32; 64] (256 B) -> Baseline unfavorable (immutable P2!)
                   +--------+--------+--------+-----+--------+
ec_verified_mask:  | 0b0001 | 0b0000 | 0b0000 | ... | 0b0010 |  [u32; 64]  (256 B)  -> EC post-check verified (bits 0..=17)
                   +--------+--------+--------+-----+--------+
origin_sim_mask:   | 0x000..| 0x3FB..| 0x000..| ... | 0x000..|  [u32; 64] (256 B) -> Bit k=1 if EvidenceOrigin::Simulated
                   +--------+--------+--------+-----+--------+
```

**Why this SoA layout is optimal**:
1. **Stage 8 Global Coverage Gate (`10 * numerator >= 7 * denominator`)**:
   - `denominator = sum_{i=0..included_count} (applicable_mask[i].count_ones())`
   - `numerator   = sum_{i=0..included_count} ((applicable_mask[i] & covered_mask[i]).count_ones())`
   - Invariant enforced by bitmask algebra: `(covered_mask[i] | unknown_fail_mask[i]) == applicable_mask[i]` and `(covered_mask[i] & unknown_fail_mask[i]) == 0`. Refusals, failures, unknowns, and missing collectors stay set in `applicable_mask[i]` (keeping them in the denominator) and cleared in `covered_mask[i]`. Proven unfavorable findings have their bit set in both `covered_mask[i]` and `unfavorable_mask[i]`.
   - Total memory touched for 64 hosts: `2 * 256 bytes = 512 bytes` (8 cache lines). Executed via hardware `POPCNT` in `< 50 ns` with **zero allocations**.
2. **Guard P1 (`BASELINE_CLOSED`)**:
   - Checking if host `i` can enter `HST05`/`HST06` (Remediation) is a single byte load `baseline_state[i] == BaselineStatus::Closed`.
3. **Guard P2 (Baseline Immutability)**:
   - `unfavorable_mask[i]` and the baseline `EvidenceRef` table are write-once upon `CloseBaseline(i)`. When an EC succeeds in `HST07`, it sets a bit in `ec_verified_mask[i]` and appends a post-remediation `EvidenceRef`, never mutating `unfavorable_mask[i]`.
4. **Production Simulation Gate**:
   - Checking if any control across the entire mission used simulated data in `EnvironmentMode::Production` is a single bitwise OR reduction over `origin_sim_mask[0..included_count] != 0`.

### 2.3 Contiguity & Verifiable Type Sizes (`#[repr(C)]`)

| Structure | Representation | Exact / Target Size | Alignment | Responsibility |
|---|---|---|---|---|
| `MissionHeaderHot` | `#[repr(C)]` | `64 bytes` (1 cache line) | `64 B` | Global mission identity, revision, epoch, route state, lock & commit gate |
| `SecretHandle` | `#[repr(C)]` | `16 bytes` | `8 B` | Generational opaque token (`slot: u32, gen: u32, kind: u8, role: u8, _pad: [u8; 6]`) |
| `ArtifactRef` / `EvidenceRef` | `#[repr(C)]` | `40 bytes` | `8 B` | `sha256: [u8; 32]`, `revision: u32`, `origin_tag: u8`, `kind: u8`, `len_kb: u16` |
| `HostCoverageSoA` (64 hosts) | `#[repr(C)]` | `2,752 bytes` (43 cache lines) | `64 B` | All 64 included hosts × 26 controls coverage, baseline status, module dispositions, EC masks |
| `NetworkAssetSoA` (128 obs) | `#[repr(C)]` | `5,312 bytes` (83 cache lines) | `64 B` | Stage 6 discovery observations, `NOM-PC-V1` numbers, `R01..R24` bitmasks |
| `BaselineFindingCell` | `#[repr(C)]` | `48 bytes` | `8 B` | Indexed by `[host_slot * 26 + control_idx]`: `EvidenceRef` (40 B) + `FindingCode` + `Severity` + `CapabilitySupport` |

---

## 3. Candidate structures & signatures (no final code)

### 3.1 Naming Harmonization Across Stages 3 to 8

The six source pseudocodes (`Étapes 3 à 8`) use stage-specific field aliases for shared concepts. `aak-core` unifies them under a single canonical vocabulary:

| Concept | Stage 3 / 4 Alias | Stage 5 / 6 Alias | Stage 7 / 8 Alias | Canonical Rust Type & Field in `aak-core` |
|---|---|---|---|---|
| Mission Identifier | `mission_id` / `audit_id` | `audit_id` | `audit_id` | `AuditId([u8; 16])` (`mission.header.audit_id`) |
| Operational USB Key A | `key_A_id` / `device_A_id` | `operational_key_A_id` | `key_A_id` | `OperationalKeyAId([u8; 16])` (`mission.header.key_a_id`) |
| State Revision | `state_rev` / `revision` | `revision` | `snapshot_revision` | `Revision(u64)` (`mission.header.revision`) |
| Scope Version | — | `scope_version` | `scope_version_ref` | `ScopeVersion(u32)` (`mission.header.scope_version`) |
| Delegation Epoch | — | `delegation_epoch` | `credential_epoch` | `CredentialEpoch(u32)` (`mission.header.credential_epoch`) |
| Host Identifier | — | `network_asset_id` / `asset_id` | `host_id` / `asset_id` | `AssetId([u8; 16])` (`HostCoverageSoA.asset_ids[slot]`) |
| Audit Display Name | — | `nom_pc_v1` / `audit_name` | `display_name` | `NomPcV1 { seq: u16 }` formatted as `"PC-001"`..`"PC-999"` |
| Persistence Result | `WriteOutcome` | `CommitStatus` | `PersistResult` | `CommitOutcome<T>` (`Confirmed`, `AlreadyConfirmed`, `NoEffect`, `Unknown`, `Conflict`) |

### 3.2 Core Domain Types (`aak-core` & `aak-ports`)

```text
// --- Identity & Versioning ---
struct AuditId([u8; 16]);
struct OperationalKeyAId([u8; 16]);
struct AssetId([u8; 16]);
struct Revision(u64);
struct ScopeVersion(u32);
struct CredentialEpoch(u32);
struct HypothesisId(&'static str); // e.g., "HYP-Q012-HOST-CLOCK", "HYP-Q019-DOUBLE-SLOT", "HYP-72H-FIRST-D07"

// --- Simulation, Origin & Capability Manifest ---
enum EnvironmentMode {
    Production, // Rejects any Simulated origin or unresolved PolicyParam
    Test,       // Allows explicit Simulated doubles & test hypotheses with mandatory UI/report tagging
}

enum EvidenceOrigin {
    Real,
    Simulated { hypothesis_id: HypothesisId },
}

enum CapabilitySupport {
    AvailableVerified,
    SpecifiedNotDelivered,
    Unavailable { reason_code: u16 },
    NotApplicableWithReason { reason_code: u16 }, // Excluded from denominator (e.g., H15 UAC on macOS)
}

enum FunctionFeasibilityStatus {
    Specified,
    Simulated,
    ImplementedUntested,
    TestedOnIdentifiedConfig,
    Unavailable,
    Blocked { policy_param: PolicyParamId },
}

// --- Transactional Persistence & Uncertainty Gate ---
enum CommitOutcome<T> {
    Confirmed { new_revision: Revision, value: T },
    AlreadyConfirmed { revision: Revision, value: T },
    NoEffect { current_revision: Revision },
    Unknown { intent_id: u64, reason: UnknownCommitReason }, // BLOCKS ALL MUTATIONS until reconciled
    Conflict { expected: Revision, actual: Revision },
}

enum CommitGateState {
    Ready,
    BlockedUnknown { intent_id: u64 },
    HaltedKeyRemoved,
}

// --- Authority, Roles & Session Lock ---
enum ActiveRole {
    None,
    BootstrapOnboardingOnly, // Allowed ONLY in Stage 3, Stage 4, and Stage 5 D01..D04 while Director code is AbsentVerified
    Director,                // Allowed D05, D06, Session Unlock, Stage 8 Final Report Validation; ZERO scan/host audit rights
    Auditor { epoch: CredentialEpoch, scope_bound: ScopeVersion }, // Allowed D07, Stage 6, Stage 7, Stage 8 prep/export/backup
}

enum AuditorDesignationMode {
    SelfDirectorIsAuditor, // Same physical person, but MUST authenticate with Auditor code to enter ActiveRole::Auditor
    OtherDistinctPerson,
}

enum SessionLockState {
    Unlocked { last_activity_mono_ms: u64 },
    LockedInactivity10m { interrupted_route: GlobalRouteState }, // Unlockable ONLY by Director code once Director code is Present
}

// --- Global Route State (Single Unified Mission State Machine across Stages 3..8) ---
enum GlobalRouteState {
    Stage3Activation(Stage3Step),       // CheckKeyA -> AwaitEnvelopeId | AwaitResumeAuth -> Activated
    Stage4Presentation(Stage4Step),     // S01 -> S02 -> S03 -> S04 -> S05 -> S06(ModeSelect) -> S07(ReadyForStep5)
    Stage5Declarations(Stage5Step),     // D01(Org/Risk) -> D02(Designation) -> D03(Scope) -> D04(DirectorCode)
                                        // -> D05(StaffInfoSigned) -> D06(AuditorCode72h) -> D07(AuditorEntryConfirmed)
    Stage6NetworkAudit(Stage6Step),     // N01_Context -> N02_KnownPark -> N03_ScopeGuard -> N04_DiscoveryPlanAndRun
                                        // -> N05_Observations -> N06_MatchingAndNomPcV1 -> N07_GapsAndScopeAmend
                                        // -> N08_ControlsPlan -> N09_ControlsRun -> N10_Phase1Closed | DegradedHostOnly
    Stage7HostAudit {
        active_host_slot: Option<u16>,
        step: Stage7Step,               // HST01_Identity -> HST02_AuthAndMode -> HST03_ModulesPrep
                                        // -> HST04_BaselineCollection -> HST05_FindingsAndDecisions
                                        // -> HST06_RemediationExec -> HST07_IndependentVerify -> HST08_HostSummary
    },
    Stage8Finalization(Stage8Step),     // RPT01_EligibilityCheck -> RPT02_DraftConsolidation -> RPT03_DirectorValidation
                                        // -> RPT04_DeliverablesPlan -> RPT05_VerifiedPublication
                                        // -> RPT06_SecretRemittance60s -> RPT07_BackupCléB -> RPT08_ClosedV1
}
```

### 3.3 Open Points & Test Hypotheses Registry (`PolicyPort`)

No open business rule is ever hardcoded as a production constant. All open items from the corpus are isolated behind `PolicyParamId`:

```text
enum PolicyParamId {
    Q012_SecureHardwareComponent,     // Lab hypothesis: HYP-Q012-HOST-CLOCK (host UTC/monotonic clock; production Uncertain)
    Q019_FlashPowerLossJournal,       // Lab hypothesis: HYP-Q019-DOUBLE-SLOT (double-slot sequence/checksums/readback)
    OpenBootstrapPreCodeContract,     // Envelope ID + Clé A possession, D01-D04 onboarding only
    Open72hExpirationStartAnchor,     // Lab hypothesis: HYP-72H-FIRST-D07 (window starts at first successful D07)
    OpenDeliverySeparateChannel,      // Local SECRET_UI + physical handover; no re-display after loss
    OpenHostOnlyFallbackPolicy,       // Stage 6 -> Stage 7 degraded HOST_ONLY transition authorization
    O08_HostCompletenessRule,         // Stage 7 HST08 "Complet" vs "À terminer" qualification rule
    O05_BoundedCollectorBudgets,      // Per-collector timeout_ms and max_output_bytes budgets
}

enum PolicyEvaluation<T> {
    ProductionResolved(T),
    TestHypothesis { hypothesis_id: HypothesisId, value: T },
    PolicyUnresolved { param: PolicyParamId }, // Forces clean block & explicit UI notice in Production
}
```

### 3.4 The 10 Bounded Port Traits (`aak-ports`)

```text
// 1. KeyPort: Physical / Mounted Volume Clé A & Clé B presence and capacity
trait KeyPort {
    fn poll_key_a_status(&self) -> Result<KeyAStatus, PortError>;
    fn poll_key_b_status(&self) -> Result<KeyBStatus, PortError>;
    fn check_key_a_free_bytes(&self, required_bytes: u64) -> Result<CapacityCheck, PortError>;
}

// 2. StoreRecoveryPort: Transactional persistence on Clé A & Backup on Clé B
trait StoreRecoveryPort {
    fn load_mission_snapshot(&self) -> Result<LoadedSnapshot, PortError>;
    fn commit_mutation(&mut self, expected_rev: Revision, delta: &MutationDelta) -> CommitOutcome<ArtifactRef>;
    fn reconcile_unknown_intent(&mut self, intent_id: u64) -> Result<ReconciliationReport, PortError>;
    fn write_and_verify_deliverable(&mut self, pkg: &DeliverablePackage) -> CommitOutcome<VerifiedPublicationReceipt>;
    fn execute_and_verify_backup_b(&mut self, backup_manifest: &BackupBManifest) -> CommitOutcome<VerifiedBackupBReceipt>;
}

// 3. AuthSecretPort: Opaque SecretHandles, 3-strike persisted lockout, 72h epoch, 60s export secret
trait AuthSecretPort {
    fn inspect_code_presence(&self) -> Result<CodePresenceSummary, PortError>; // PRESENT | ABSENT_VERIFIED | UNKNOWN
    fn verify_envelope_id(&self, candidate_raw: &str, expected_norm: &str) -> EnvelopeMatchOutcome;
    fn create_director_code(&mut self, expected_rev: Revision, secret: SecretHandle) -> CommitOutcome<()>;
    fn verify_director_code(&mut self, expected_rev: Revision, secret: SecretHandle) -> CommitOutcome<AuthVerification>;
    fn issue_auditor_code_72h(&mut self, expected_rev: Revision, director_auth: SecretHandle, issued_at_s: u64) -> CommitOutcome<AuditorCodeIssuance>;
    fn verify_auditor_code(&mut self, expected_rev: Revision, secret: SecretHandle, now_s: u64) -> CommitOutcome<AuthVerification>;
    fn open_ephemeral_export_secret_60s(&mut self, pkg_ref: ArtifactRef, now_mono_ms: u64) -> Result<EphemeralSecretSession, PortError>;
    fn zeroize_all_secrets_immediately(&mut self);
}

// 4. TimePort: Qualified offline timestamp & monotonic clock for 10m lock / 60s reveal
trait TimePort {
    fn monotonic_ms(&self) -> u64;
    fn qualified_utc_seconds(&self) -> Result<QualifiedTimestamp, PortError>;
}

// 5. PolicyPort: Open points & environment policy resolution
trait PolicyPort {
    fn environment_mode(&self) -> EnvironmentMode;
    fn resolve_param<T: PolicyValue>(&self, param: PolicyParamId) -> PolicyEvaluation<T>;
}

// 6. CatalogRulesPort: Deterministic versioned qualification engine (AAK_Moteur_de_Regles plug-in point)
trait CatalogRulesPort {
    fn rules_version(&self) -> RulesCatalogVersion;
    fn evaluate_host_control(&self, ctrl: HostControlId, os: TargetOs, raw: &BoundedCollectorOutput) -> DeterministicFinding;
    fn evaluate_network_control(&self, ctrl: NetControlId, raw: &BoundedNetOutput) -> DeterministicFinding;
}

// 7. NetworkPort: Bounded Stage 6 interface inspection, passive NET07, active discovery & R01..R24
trait NetworkPort {
    fn read_local_interface_context(&self) -> Result<LocalNetContext, PortError>; // NET00/NET01 (zero packets emitted)
    fn run_discovery_step(&mut self, op: NetDiscoveryOp, budget: ExecutionBudget, cancel: &CancelToken) -> Result<BoundedNetOutput, PortError>;
    fn run_network_control(&mut self, ctrl: NetControlId, budget: ExecutionBudget, cancel: &CancelToken) -> Result<BoundedNetOutput, PortError>;
}

// 8. HostCollectorPort: Bounded Stage 7 read-only local collectors (HST01, H01..H26 across M01..M08)
trait HostCollectorPort {
    fn capability_for(&self, ctrl: HostControlId, os: TargetOs) -> CapabilitySupport;
    fn read_local_host_identity(&self, budget: ExecutionBudget) -> Result<LocalHostIdentity, PortError>; // HST01
    fn collect_host_control(&self, ctrl: HostControlId, privilege: PrivilegeContext, budget: ExecutionBudget, cancel: &CancelToken) -> Result<BoundedCollectorOutput, PortError>;
}

// 9. RemediationPort: Stage 7 bounded EC remediations (REM01..REM22) with mandatory independent readback
trait RemediationPort {
    fn capability_for(&self, rem: RemediationId, os: TargetOs) -> CapabilitySupport;
    fn execute_ec_remediation(&mut self, rem: RemediationId, approval: &SingleUseEcApproval, budget: ExecutionBudget, cancel: &CancelToken) -> Result<RemediationExecRaw, PortError>;
    fn verify_post_remediation_independent(&self, rem: RemediationId, budget: ExecutionBudget) -> Result<IndependentVerificationOutcome, PortError>;
}

// 10. AlfredLocalPort: Strictly offline static pedagogical lookup (Zero shell, zero network, zero secrets)
trait AlfredLocalPort {
    fn get_stage_guidance(&self, step_anchor: PedagogicalAnchor, mode: AccompanimentMode) -> Result<ApprovedPedagogicalBlock, PortError>;
    fn get_critical_finding_help(&self, finding_code: FindingCode, mode: AccompanimentMode) -> Result<ApprovedPedagogicalBlock, PortError>;
}
```

---

## 4. Pseudocode

### 4.1 Transactional Commit & `COMMIT_UNKNOWN` Reconciliation Gate

```text
FUNCTION CommitWithGuardsAndReadback(
    store: &mut StoreRecoveryPort,
    key_port: &KeyPort,
    hot_state: &mut MissionStateHot,
    delta: &MutationDelta
) -> Result<ArtifactRef, OrchestratorError>:

    // 1. Refuse any mutation if CommitGate is not Ready
    MATCH hot_state.header.commit_gate:
        CommitGateState::HaltedKeyRemoved => RETURN Err(OrchestratorError::KeyARemovedHalted)
        CommitGateState::BlockedUnknown { intent_id } =>
            RETURN Err(OrchestratorError::ReconciliationRequired { intent_id })
        CommitGateState::Ready => {}

    // 2. Reject SIMULATED evidence in Production mode
    IF hot_state.header.env_mode == EnvironmentMode::Production AND delta.contains_simulated_origin():
        RETURN Err(OrchestratorError::SimulatedDataForbiddenInProduction)

    // 3. Pre-check storage capacity on Clé A before writing (never truncate existing evidence)
    LET required_bytes = delta.serialized_size_bytes() + JOURNAL_OVERHEAD_BYTES
    MATCH key_port.check_key_a_free_bytes(required_bytes)?:
        CapacityCheck::Insufficient { available, required } =>
            RETURN Err(OrchestratorError::KeyAStorageFull { available, required })
        CapacityCheck::Sufficient => {}

    // 4. Execute two-phase file journal commit on Clé A (intent -> fsync -> commit -> SHA-256 readback)
    LET expected_rev = hot_state.header.revision
    MATCH store.commit_mutation(expected_rev, delta):
        CommitOutcome::Confirmed { new_revision, value: artifact_ref } =>
            hot_state.apply_confirmed_delta(new_revision, delta, artifact_ref)
            RETURN Ok(artifact_ref)

        CommitOutcome::AlreadyConfirmed { revision, value: artifact_ref } =>
            // Idempotent handoff or duplicate UI click
            hot_state.ensure_at_revision(revision)
            RETURN Ok(artifact_ref)

        CommitOutcome::NoEffect { current_revision } =>
            RETURN Err(OrchestratorError::NoEffectAtRevision(current_revision))

        CommitOutcome::Conflict { expected, actual } =>
            RETURN Err(OrchestratorError::RevisionConflict { expected, actual })

        CommitOutcome::Unknown { intent_id, reason } =>
            // CRITICAL INVARIANT: UNKNOWN is neither success nor failure.
            // Immediately lock the CommitGate; forbid any automatic replay.
            hot_state.header.commit_gate = CommitGateState::BlockedUnknown { intent_id }
            RETURN Err(OrchestratorError::CommitUncertaintyRequiresReconciliation { intent_id, reason })
```

### 4.2 Master Event Dispatcher, Preemptive Supervisor & Auth Invariants

```text
FUNCTION OnSupervisorTick(
    orchestrator: &mut MissionOrchestrator,
    now_mono_ms: u64,
    now_utc_s: u64
) -> Option<ViewProjection>:

    // 1. Hardware Key A presence check (Highest priority preemption)
    IF orchestrator.key_port.poll_key_a_status() != Ok(KeyAStatus::PresentAndVerified):
        orchestrator.cancel_token.trigger_immediate_safe_stop()
        orchestrator.auth_port.zeroize_all_secrets_immediately()
        orchestrator.hot_state.purge_unconfirmed_drafts_in_ram()
        orchestrator.hot_state.header.commit_gate = CommitGateState::HaltedKeyRemoved
        // ZERO fallback write to host disk!
        RETURN Some(ViewProjection::HardwareKeyARemovedSafeStop)

    // 2. Ephemeral 60-second export secret auto-destruction (Stage 8)
    IF LET Some(secret_deadline_ms) = orchestrator.hot_state.ephemeral_secret_deadline_ms:
        IF now_mono_ms >= secret_deadline_ms:
            orchestrator.auth_port.zeroize_all_secrets_immediately()
            orchestrator.hot_state.ephemeral_secret_deadline_ms = None

    // 3. 10-minute (600_000 ms) session inactivity lock
    IF LET SessionLockState::Unlocked { last_activity_mono_ms } = orchestrator.hot_state.header.session_lock:
        IF now_mono_ms.saturating_sub(last_activity_mono_ms) >= 600_000:
            orchestrator.auth_port.zeroize_all_secrets_immediately()
            orchestrator.hot_state.header.session_lock = SessionLockState::LockedInactivity10m {
                interrupted_route: orchestrator.hot_state.header.global_route
            }
            RETURN Some(ViewProjection::SessionLockedInactivity)

    // 4. 72-hour fixed auditor code expiration check (never extended by login or unlock)
    IF LET ActiveRole::Auditor { epoch, .. } = orchestrator.hot_state.header.active_role:
        IF now_utc_s >= orchestrator.hot_state.auditor_delegation_expires_at_s(epoch):
            orchestrator.cancel_token.trigger_immediate_safe_stop()
            orchestrator.hot_state.header.active_role = ActiveRole::None
            RETURN Some(ViewProjection::AuditorCodeExpiredRequiresDirectorRenewal)

    RETURN None


FUNCTION NormalizeDocuSignEnvelopeId(raw_input: &str) -> String:
    // Step 3 strict invariant: strip ONLY ASCII space U+0020 at start/end, convert ASCII uppercase to lowercase.
    // Never strip internal spaces, tabs (\t), or hyphens.
    LET trimmed = raw_input.trim_matches(' ')
    RETURN trimmed.to_ascii_lowercase()


FUNCTION UnlockSessionAfterInactivity(
    orchestrator: &mut MissionOrchestrator,
    candidate_secret: SecretHandle
) -> Result<ViewProjection, OrchestratorError>:
    // Once Director code is PRESENT, ONLY the Director code can unlock an inactivity lock.
    // Auditor code NEVER bypasses the 10-minute inactivity lock.
    IF orchestrator.hot_state.director_code_presence == CodePresence::Present:
        // Note: AuthSecretPort persists the failure counter to Clé A BEFORE returning InvalidCode.
        // 3 consecutive failures lock out the code across restarts.
        LET auth_res = orchestrator.auth_port.verify_director_code(
            orchestrator.hot_state.header.revision,
            candidate_secret
        )?
        IF auth_res == AuthVerification::Valid:
            orchestrator.hot_state.restore_unlocked_session()
            RETURN Ok(orchestrator.project_current_view())
        ELSE:
            RETURN Err(OrchestratorError::InvalidDirectorUnlockCode { remaining_attempts: auth_res.remaining() })
    ELSE:
        RETURN Err(OrchestratorError::UnlockRequiresBootstrapResumeBeforeD04)
```

### 4.3 Stage 7 Host Audit: Guards P1 (Baseline Freeze), P2 (Immutability) & P3 (Bounded EC)

```text
FUNCTION CloseHostBaselineStage7(
    hot_state: &mut MissionStateHot,
    store: &mut StoreRecoveryPort,
    key_port: &KeyPort,
    host_slot: u16
) -> Result<ArtifactRef, OrchestratorError>:
    // Guard P1 precondition: Active role MUST be Auditor (Director alone cannot audit hosts)
    REQUIRE matches!(hot_state.header.active_role, ActiveRole::Auditor { .. })

    // Verify all 26 controls H01..H26 have a recorded initial outcome (proven finding, or documented unknown/refusal/NA)
    LET applicable = hot_state.host_soa.applicable_mask[host_slot]
    LET covered    = hot_state.host_soa.covered_mask[host_slot]
    LET unkn_fail  = hot_state.host_soa.unknown_fail_mask[host_slot]
    IF (covered | unkn_fail) != applicable OR (covered & unkn_fail) != 0:
        RETURN Err(OrchestratorError::IncompleteHostBaselineControls)

    // Persist immutable baseline closure (Guard P1 & P2)
    LET delta = MutationDelta::CloseHostBaseline {
        host_slot,
        asset_id: hot_state.host_soa.asset_ids[host_slot],
        applicable_mask: applicable,
        covered_mask: covered,
        unfavorable_mask: hot_state.host_soa.unfavorable_mask[host_slot],
    }
    RETURN CommitWithGuardsAndReadback(store, key_port, hot_state, &delta)


FUNCTION ExecuteRemediationECStage7(
    orchestrator: &mut MissionOrchestrator,
    host_slot: u16,
    rem_id: RemediationId, // Only the 17 EC catalogue identifiers belong to RemediationId (AM and HV1 cannot be represented here)
    single_use_approval: SingleUseEcApproval
) -> Result<ArtifactRef, OrchestratorError>:

    // 1. Guard P1: Baseline for this host MUST be closed and persisted before any remediation
    IF orchestrator.hot_state.host_soa.baseline_state[host_slot] != BaselineStatus::Closed:
        RETURN Err(OrchestratorError::GuardP1ViolationBaselineNotClosed)

    // 2. Guard P3: Verify adapter qualification and single-use approval bound to pre-state digest
    LET cap = orchestrator.remediation_port.capability_for(rem_id, orchestrator.current_os)
    IF cap != CapabilitySupport::AvailableVerified:
        RETURN Err(OrchestratorError::RemediationAdapterNotQualified(rem_id, cap))

    IF single_use_approval.consumed OR single_use_approval.pre_state_digest != orchestrator.current_host_digest(host_slot):
        RETURN Err(OrchestratorError::GuardP3InvalidOrStaleSingleUseApproval)

    // 3. Execute bounded EC operation under Supervisor watch
    LET budget = orchestrator.resolve_remediation_budget(rem_id)?
    LET exec_raw = orchestrator.remediation_port.execute_ec_remediation(
        rem_id, &single_use_approval, budget, &orchestrator.cancel_token
    )?

    // 4. Guard P3: Mandatory independent verification readback (return code 0 alone NEVER suffices)
    LET verify_outcome = orchestrator.remediation_port.verify_post_remediation_independent(rem_id, budget)?

    // 5. Guard P2: Persist post-remediation evidence WITHOUT overwriting initial baseline finding
    LET delta = MutationDelta::RecordEcRemediationResult {
        host_slot,
        rem_id,
        exec_raw_digest: exec_raw.sha256,
        verified_status: verify_outcome.status, // SUCCESS_VERIFIED only if independent readback passed
        origin: verify_outcome.origin,
    }
    RETURN CommitWithGuardsAndReadback(&mut orchestrator.store_port, &orchestrator.key_port, &mut orchestrator.hot_state, &delta)
```

### 4.4 Stage 8 Global Coverage (`10 * num >= 7 * den`), Publication, 60s Secret & Backup B

```text
FUNCTION ComputeGlobalHostCoverageStage8(soa: &HostCoverageSoA) -> CoverageSummary:
    // Pure SoA bitmask popcnt reduction over included hosts x applicable H01..H26.
    // Only slots registered in the frozen scope are stored in `0..soa.included_count`.
    // Network coverage (Stage 6) is computed separately and NEVER compensates host coverage.
    // There is NO 70% threshold per individual host.
    LET mut numerator: u32 = 0
    LET mut denominator: u32 = 0

    FOR slot IN 0..soa.included_count:
        LET app_bits = soa.applicable_mask[slot]           // Bits 0..25 where control is applicable on host OS
        LET cov_bits = app_bits & soa.covered_mask[slot]   // Proven favorable OR proven unfavorable findings
        denominator += app_bits.count_ones()
        numerator   += cov_bits.count_ones()

    // Exact integer threshold check: 70% <=> 10 * numerator >= 7 * denominator (with denominator > 0)
    LET is_admissible = (denominator > 0) AND (10 * numerator >= 7 * denominator)
    RETURN CoverageSummary { numerator, denominator, is_admissible }


FUNCTION FinalizeMissionStage8(
    orchestrator: &mut MissionOrchestrator,
    step_cmd: Stage8Command
) -> Result<ViewProjection, OrchestratorError>:
    MATCH step_cmd:
        Stage8Command::ValidateFinalReportByDirector { candidate_ref, director_secret } =>
            // Must be admissible (>= 70% host coverage) and signed by DIRECTOR in SECRET_UI
            LET cov = ComputeGlobalHostCoverageStage8(&orchestrator.hot_state.host_soa, orchestrator.hot_state.included_host_count)
            IF NOT cov.is_admissible:
                RETURN Err(OrchestratorError::Stage8CoverageBelow70Percent { num: cov.numerator, den: cov.denominator })
            LET auth = orchestrator.auth_port.verify_director_code(orchestrator.hot_state.header.revision, director_secret)?
            REQUIRE auth == AuthVerification::Valid
            LET now_utc = orchestrator.time_port.qualified_utc_seconds()?
            // Freezes report candidate and starts the 12-month retention clock
            CommitWithGuardsAndReadback(
                &mut orchestrator.store_port, &orchestrator.key_port, &mut orchestrator.hot_state,
                &MutationDelta::ValidateFinalReport { candidate_ref, validated_at: now_utc, retention_months: 12 }
            )?
            RETURN Ok(orchestrator.project_current_view())

        Stage8Command::PublishDeliverables { plan_ref, single_use_approval } =>
            // Writes PDF/JSON/Annexes to Clé A, verifies parity & signatures, and performs mandatory readback
            REQUIRE orchestrator.hot_state.report_state == ReportState::DirectorValidated
            LET pkg = orchestrator.build_deliverable_package(plan_ref, single_use_approval)?
            MATCH orchestrator.store_port.write_and_verify_deliverable(&pkg):
                CommitOutcome::Confirmed { new_revision, value: receipt } =>
                    // PUBLISHED_VERIFIED means verified on Clé A by readback (never claims external recipient opened it)
                    orchestrator.hot_state.record_published_verified(new_revision, receipt)
                    RETURN Ok(orchestrator.project_current_view())
                other => RETURN Err(OrchestratorError::from_commit_outcome(other))

        Stage8Command::RevealExportSecret60s { pkg_ref } =>
            // Ephemeral in-RAM secret reveal (max 60_000 ms), NEVER serialized to disk or included in Backup B
            LET now_ms = orchestrator.time_port.monotonic_ms()
            LET session = orchestrator.auth_port.open_ephemeral_export_secret_60s(pkg_ref, now_ms)?
            orchestrator.hot_state.ephemeral_secret_deadline_ms = Some(now_ms + 60_000)
            RETURN Ok(ViewProjection::EphemeralSecretReveal60s { session_handle: session.handle, expires_in_ms: 60_000 })

        Stage8Command::ExecuteBackupCléB { confirmation } =>
            // Verified backup on Clé B (strictly separate from external exports and excluding any export remittance secret)
            REQUIRE orchestrator.key_port.poll_key_b_status()? == KeyBStatus::PresentAndWritable
            LET manifest = orchestrator.build_backup_b_manifest_without_export_secrets(confirmation)?
            MATCH orchestrator.store_port.execute_and_verify_backup_b(&manifest):
                CommitOutcome::Confirmed { new_revision, value: receipt } =>
                    orchestrator.hot_state.record_backup_b_verified(new_revision, receipt)
                    RETURN Ok(orchestrator.project_current_view())
                other => RETURN Err(OrchestratorError::from_commit_outcome(other))

        Stage8Command::CloseMissionV1 =>
            REQUIRE orchestrator.hot_state.is_ready_for_v1_closure()
            orchestrator.auth_port.zeroize_all_secrets_immediately()
            CommitWithGuardsAndReadback(
                &mut orchestrator.store_port, &orchestrator.key_port, &mut orchestrator.hot_state,
                &MutationDelta::CloseMissionV1ReadOnly // Transitions mission to CLOSED (Step 9 interactive tracking is out of V1)
            )?
            RETURN Ok(ViewProjection::MissionClosedReadOnlyV1)
```

### 4.5 Stage 8 core invariants (Phase 4 implementation)

- **Authority is enforced in the core**, not only in the Tauri bridge: every mutating Stage 8
  transition takes an `AuthorityContext` (`Auditor` for preparation/publication/`Backup B`,
  `Director` for final validation/closure). Phase 7 only produces an unlocked context after
  checking `Clé A`, session unlock, and the 72-hour delegation.
- **Uncertainty is typed data**: `PendingUncertainty { intent_id, kind }` (shared `aak-ports`)
  is never cleared by assumption. `ReconcileStep8` requires either a read-only exact destination
  match (`ExportPublication`) or an explicit `ReconciliationProof` (`CommittedRecord` /
  `NoEffectProven`) for draft/validation/approval/backup/closure commits.
- **The validation candidate freezes its coverage**: `candidate_coverage` is stored at submission
  and compared with the live `HostCoverageSoA` at Director validation; any applicable-pair change
  returns `CandidateCoverageChanged`.
- **Retention is policy-supplied**: the core never hardcodes `365 * 86_400`. The Director decision
  carries `retention_window_s`; the orchestrator computes 12 calendar months (same day/time,
  clamped to the target month's last day) from `OPEN-RETENTION-12M`, and zero is refused.
- **Single-use approval is a traced record** (`SingleUseApproval`: actor, plan digest, exact preview
  digest, issue time, consumed flag). The realized content must match the preview, and the approval
  is consumed before any destination write.
- **60-second secret bound is executable**: the core stores an absolute monotonic deadline and
  returns it to the supervisor; repeated reveals never extend it, and expiry destroys the buffer.
- **`Backup B` distinguishes `FAILED` from `UNKNOWN`** through `BackupBOutcome`; an unknown outcome
  clears `backup_b_ref` and records a `BackupCommit` uncertainty that blocks closure until reconciled.
- **Public state is read-only**: `Stage8Context` fields are private; UI/IPC consumers use
  `Stage8View`, so no transition can bypass eligibility, approval, or reconciliation guards.

### 4.6 Real host collectors (Phase 6, macOS/Windows)

- **Corpus alignment**: `H03` is the pending-reboot indicator and `H04` is the local update
  state/history (the earlier port comments had them swapped; corrected against
  `docs/AAK_Etape_7...` §9).
- **No shell, bounded, absolute tools**: every native read uses `std::process::Command` with fixed
  absolute paths (`/bin/hostname`, `/usr/sbin/ioreg`, `%SystemRoot%\System32\...`) resolved through
  a catalog, never a shell string, under `ExecutionBudget` (`timeout_ms`, `max_output_bytes`) and a
  cooperative `CancelToken`. Timeouts kill the child; over-budget output is rejected; cancellation
  is polled every 5 ms.
- **Honest unknown states**: `H02` returns `SpecifiedNotDelivered` because the dated offline EOL
  table is absent from the repository; `H03` on macOS returns `Unavailable` (corpus default
  `unknown`); `H04` is `Partial` with observation code `2` because local history alone cannot prove
  "up to date"; `H06/H07` on macOS are `Partial`; `H09` on macOS is `SpecifiedNotDelivered`
  (no reliable non-privileged Secure Boot source, chip not collected), while Windows returns
  `Partial` and maps non-UEFI to `NotApplicableWithReason`.
- **Windows identity correlation**: `HST01` uses `Get-NetAdapter -Physical` + `Get-NetIPAddress`
  to return a MAC/IPv4 pair from the same active physical adapter, rejects placeholder UUIDs, and
  never selects a VPN/virtual interface; macOS parses the first physical `en*` block with an IPv4.
- **Verified per-host deliverable**: the JSON/Markdown pair is written on `Clé A` with `create_new`
  + `fsync` + atomic `rename` + directory `fsync` + SHA-256 readback. The file stem binds the full
  `audit_id` and `asset_id`, so hosts of one mission never overwrite each other. The corpus does not
  specify a signature algorithm/key contract, so the file explicitly carries
  `SHA256-DIGEST-ONLY-V0` and `signature_policy = UNRESOLVED_IN_CORPUS` rather than inventing a
  cryptographic signature.
- **Rules bridge**: `control_record_to_normalized_fact` projects each collected record into
  `aak-core::NormalizedFact` (identity, asset, provenance, quality → confidence/validity), so the
  deterministic rules engine can qualify `M01..M03` evidence without a parallel data model.
- **`H09` is never fully covered in V1**: on macOS it is `SpecifiedNotDelivered` (no reliable
  non-privileged Secure Boot source and chip not collected); on Windows Secure Boot is read but the
  chip dimension is still absent, so the pair remains `Partial` at best.
- **Shared digest**: FIPS 180-4 SHA-256 lives in `aak-ports::crypto` (zero dependency, zero I/O)
  and is reused by the store, the collectors, and the verified deliverable.

### 4.7 Mission orchestrator and supervisor (Phase 7)

- **One state, one gate**: `MissionOrchestrator` owns the Stage 3–8 contexts and all ten port
  adapters. `dispatch` and `submit_secret_ui` consult `CommitGateState` before any mutation
  (`HaltedKeyRemoved` → `OPERATIONS_HALTED_KEY_REMOVED`, `BlockedUnknown` → reconciliation).
- **Supervisor tick**: `supervisor_tick` checks `Clé A` integrity, expires the 60-second export
  secret, invalidates the 72-hour Auditor delegation, and engages the 10-minute inactivity lock.
  Notices are emitted once per transition; secrets are zeroized on every lock/removal.
- **Secret boundary**: projections contain only booleans, enum tags, counts, and digests. The
  Auditor handover code is read once by the Director (`read_handover_code_once`), the slot is
  zeroized, and D07 only accepts a handle staged in the Auditor input slot. No handle capable of
  satisfying a verifier is exposed in `UiProjection`.
- **Two network approvals**: `Stage6ApproveNetworkPlan` gates the demo network run; the core still
  enforces the 13 launch guards and separate discovery/control plans.
- **Stage 8 cycles stay separate**: `Stage8PublishDeliverables`, `Stage8RevealExportSecret`,
  `Stage8CloseExportSecret`, and `Stage8BackupAndClose` are distinct IPC events. `Stage8Finalize`
  is a documented `TEST` convenience and is not the production path.
- **Honest notices**: coverage below 70 % produces a progress-only notice, never a claim that the
  threshold was reached; the core keeps the 70 % gate at candidate submission and Director
  validation.

### 4.8 Cockpit Tauri 2 (Phase 8)

- **`src-ui/`** is a Vite + TypeScript SPA loaded by Tauri 2. The visual shell comes from
  `docs/ui/audit-key-v20.html` (tokens, three-column cockpit, animated map, Alfred presence), but
  the navigation is reduced to the six real AAK stages; out-of-V1 phases are shown as disabled
  markers, never as active steps.
- **Bridge isolation**: `CockpitBridge` is implemented twice — `TauriBridge` calls typed Tauri
  commands, `MockBridge` is a browser/test double gated behind the Vite development flag. The
  production bundle refuses to fall back to the mock outside Tauri.
- **Secret boundary**: `SECRET_UI` is an isolated modal. Codes are sent as bytes to
  `submit_secret_ui`; the Auditor handover code is read once by the Director and zeroized;
  the export secret is read once after `stage8RevealExportSecret` and displayed with a countdown
  derived from the backend remaining milliseconds. The modal restores focus and clears its DOM.
- **Supervisor loop**: `run()` spawns a 500 ms Tauri task calling `supervisor_tick_now`. On a
  signal (`KEY_REMOVED`, `InactivityLocked`, `SecretMasked`, `AuditorExpired`) it emits
  `projection-changed`; the UI re-renders from the new `UiProjectionDto`.
- **No client-side authority**: the front only emits `UiEventDto` variants. All guards, 70 %
  thresholds, single-use approvals, and `PUBLISHED_VERIFIED` checks remain in `aak-core`.
- **Tauri security**: `capabilities/default.json` grants only `core:default`; no shell, HTTP, or
  filesystem plugin is attached. The CSP keeps `script-src 'self'` (no inline scripts) and the
  bundle is inactive (`bundle.active = false`) for the V0 desktop build.

### 4.9 Mission snapshot and restart (Tranche 1A)

- **Snapshot**: `SnapshotDto` captures header, phase, Stage 4/5/6/8 contexts, `HostCoverageSoA`,
  `NetworkAssetSoA`, persisted control records, baseline deliverable, and auditor expiry. It contains
  no secret material and is serialized as JSON.
- **Envelope**: the volume store writes `snapshot_<rev>.bin` as `AAKSNAP1` magic + SHA-256 + body,
  verifies readback, then commits the digest in the journal. `latest_snapshot` rejects a corrupt
  head instead of silently falling back.
- **Restart**: `MissionOrchestrator::open_existing` restores the snapshot without reprovisioning
  `Clé A` and validates schema, identifiers, environment, Envelope ID and credential presence.
  Actor and secret handles are intentionally not restored: before D04 the limited `BOOTSTRAP`
  authority is restored (D01-D04 only); after D04/D07 the UI must send `ResumeDirector` and/or
  `ResumeAuditor` with the corresponding code. Stage 8 requires both role contexts for validation
  and publication.
- **Journal**: commits write both the legacy commit record and a double-slot `journal_slot_0/1.rec`
  record (sequence + MAC + outer SHA-256). Recovery accepts a valid slot when the legacy commit file
  is absent; no automatic replay.
- **Snapshot recovery**: an orphan `snapshot_<rev>.bin` without its journal commit is ignored, while
  a corrupt committed head is refused. Credential presence/epoch/failure counters are reconciled
  against the authoritative record on `Clé A` before any bootstrap decision.
- **Interrupted dispatch**: every side-effecting event writes a durable intent snapshot with
  `BlockedUnknown` before execution. On restart the mission opens blocked and exposes
  `ReconcileDispatch`; the interrupted event is never replayed. Recovery clears only when no
  artifact commit occurred after the intent; otherwise a manual review is required.
- **Auditor renewal**: an expired or lost Auditor code is renewed by the Director (D06), including
  after Stage 5. Renewal increments the epoch, invalidates the previous code, and requires a new
  separate handover and D07; the mission keeps its current route and network/host state.
- **Credentials**: Argon2id (64 MiB, t=3, p=1) with a per-mission salt protects Director/Auditor
  verifiers. The 72-hour auditor window starts at the first successful D07 authentication, not at
  issuance; `AuditorCodeIssuance.expires_at_utc_s == 0` means “not started”. Renewal increments the
  epoch and invalidates the previous verifier. The typed Auditor code is zeroized as soon as its
  authority context exists; the D07 `(scope, designation, epoch)` binding is re-checked on reopen.
- **Evidence**: real collectors expose raw bounded outputs; `persist_evidence` writes them on
  `Clé A` with readback and returns a real `ArtifactRef`. `ControlRecord` stores that reference and
  deliverables expose its digest, revision, kind and size. Simulated evidence remains marked.

### 4.10 Consolidated V1 decisions (9 November 2026)

- **Reference platform**: macOS **27.2.1 (26B131)** Apple Silicon on Mac15,6 and Windows 11 **26H2 x64**
  build **26300.9974** on Dell Pro Tower QCT1250 (OD-15/OD-3). macOS 15/26 and Windows 25H2 remain a commercial catalog, without qualification.
- **Demo scope**: V1 limitée — H01–H26 targeted real when executable on macOS 27.2 (current host is
  macOS 27.2; tests pending), blocked/non-applicable controls explicitly labeled,
  network/EC simulated, report/deliverables/local export verified. V1 complète — parcours V3, 50 controls R-01–R-24 + H-01–H-26, bilingual UI,
  signed/encrypted export, reader T1.1, real TEST-only `Backup B`.
- **Point B**: reported. In the limited V1, `Backup B` is `SIMULATED`; no complete-closure claim on
  a 32-byte token. The complete V1 requires a real `Backup B` limited to `TEST` data, secrets
  excluded, manifest + SHA-256, verified readback/restore, point B `DEFERRED` (OD-12).
- **Coverage**: 70 % host gate applies to real evaluations for acceptance; TEST may count doubles
  only with a separate real/simulated split and no “70 % real” claim. `Partial` is `Incomplet`
  unless the rule's facts are sufficient.
- **Rules**: `G-01` registry is drafted by engineering from the documented V1–V3 criteria and covers
  all 50 controls (R-01–R-24, H-01–H-26); only new business criteria are submitted to the product.
  The current hardcoded priority formula is removed.
- **Execution reference**: last completed execution; interrupted/incomplete runs never replace it;
  history is preserved.
- **Retention**: validated dossiers 12 calendar months after final validation; unvalidated dossiers
  12 months after last activity (G-06), with an explicit acceptance-evidence exception limited to
  unvalidated product dossiers (OD-10).
- **Export secret**: limited V1 uses a simplified 60-second reveal; the complete V1 uses the full
  Export v2 cycle (60 s reveal / 600 s window / 4200 s total, 600 s inactivity) (Q9 v2.1).
- **Language**: UI bilingual French/English (OD-9); reports and deliverables in French (OD-13).
- **Alfred and reader**: Alfred is deterministic/offline with no authority; local-AI bindings remain
  to deliver and qualify (OD-8). Reader T1.1 is a complete-V1 target to deliver in E4 (OD-11); the
  repository state of 9 November 2026 contains neither binding nor reader.
- **1A corrections**: resolved by P1 (see §4.12). The credential-record integrity remains an
  unkeyed SHA-256, explicitly limited to tamper evidence; production authenticity requires a keyed
  MAC or secure element (OD-1).

### 4.11 P0 truth foundation (10 November 2026)

- **Event provenance**: `aak_ports::EventOrigin` + `OriginTaggedEvent<T>` make provenance
  mandatory. `require_allowed` rejects `Simulated` events in `Production` before any transition.
- **Capability manifest**: `aak_ports::FunctionCapabilityManifest` declares function, OS, OS
  version/build family, architecture, status, evidence, and limitation code. `validate()` enforces uniqueness and
  forbids `TestedOnIdentifiedConfig` without a non-empty `ArtifactRef`. `v1_skeleton()` and
  `capabilities/v1/manifest.json` contain 158 entries covering 50 controls, `NET00/NET01`,
  `NET02..NET08`, 17 EC remediations, export, backup, Alfred, and reader, with no qualification
  claim. The runtime host matrix now reports `IMPLEMENTED_UNTESTED` for implemented-but-unqualified
  collectors instead of `AVAILABLE_VERIFIED`; exact JSON↔Rust equality is tested.
- **Transitions**: `MissionPhase` now lives in `aak_core::transition`; the orchestrator keeps its
  public re-export and calls `advance_phase`, which refuses any pair missing from the closed table.
  Stage 5/Stage 8 internal substates remain unchanged.
- **Commit gate**: `aak_core::commit::{require_ready, gate_after_reconciliation}` centralizes the
  rule that `UNKNOWN` blocks mutations until a proven reconciliation; inconsistent files stay
  blocked.
- **Test harness**: `aak-testkit` is a dev-only crate (builders, fault injectors, golden values).
  `scripts/scan-secrets.sh` fails on high-confidence secret patterns; `.env*` files stay local.
- **UI**: the existing `SIMULATED (TEST)` / `REAL` badge remains the visible provenance surface;
  P0 does not add a second badge path.

DOD note: capability validation is a cold-path `Vec` of 158 entries; the hot 64-byte mission header
and the SoA coverage structures are unchanged (EC mask widened to `u32`).

### 4.12 P1 — corrections 1A (10 November 2026)

- **1A-01**: `write_snapshot` keeps the payload on `CommitOutcome::Unknown`; a `StateSnapshot`
  commit without its `AAKSNAP1` payload is refused, and reconciliation returns
  `InconsistentBlocked` if the payload is missing. Stage 3 activation now commits an
  `ActivationRecord`, not a `StateSnapshot`.
- **1A-02**: `CREDENTIAL_RECORD_INTEGRITY = SHA256_UNKEYED_TAMPER_EVIDENT_ONLY` is exposed by
  `VolumeAuthSecretAdapter`; the record trailer detects corruption but is not an authenticity
  proof against a writer on `Clé A`. Production requires a keyed MAC/secure element (OD-1).
- **1A-03**: `BackupBState::Simulated` and `BackupBOutcome::Simulated` distinguish a TEST backup
  from a verified one. Until E6 delivers a real backup package, the orchestrator maps every backup
  result to `Simulated` (even with a `Real` origin), so production closure is refused and the
  limited V1 demo closure stays explicitly reserved. `close_step8` refuses `Simulated`;
  `close_step8_allow_simulated_backup` permits the limited V1 demo closure while preserving the
  `SIMULATED` state and reserve.
- **1A-04**: `submit_secret_ui(ExportSecret)` refuses to overwrite an active core-generated export
  handle.
- **1A-05**: the cockpit refreshes the server projection before rendering an error/recovery banner.
- **1A-06**: partial evidence maps to `FactValidityState::Incomplet`; priority calculation is
  removed until G-01 supplies a sourced policy, so `priority` stays `None`.
- **1A-07**: activation observes time (failing closed on a time-port error), reads key A
  integrity/capacity, derives the real activation state and environment origin, and runs the
  preflight evaluation before writing the activation record; a blocked preflight produces no
  activation record.

P1 review hardening:

- `Clé B` is rejected when it resolves to the same canonical volume as `Clé A` (symlink/alias
  included), and writability is proven by an actual write/remove probe.
- The simulated host collector reports `SimulatedTestOnly` (never `AvailableVerified`) and the
  rules/coverage layers count it only through the simulated-origin split.
- The rules adapter is bound to the real mission/session/asset identifiers; G-01 remains the
  source of the priority policy.
- The UI refuses to overwrite a newer projection during recovery refresh (projection request
  token), and the credential/journal unkeyed-integrity limitation is exposed as a mission notice.

### 4.13 P2 — G-01 registry (10 November 2026)

- `rules/v1/g01.toml` contains 50 entries (`R-01..R-24`, `H-01..H-26`) with control, domain,
  kind/status, platforms, `na_on`, required facts, predicate, outcome shape, rationale, source,
  and `blocked_by` when unresolved.
- `crates/aak_core::rules_registry` parses and validates the TOML from a `&str` only (no I/O).
  It rejects wrong counts, duplicates, missing controls, kind/status mismatches, invented
  informative predicates, unresolved entries without a reason, and any priority other than
  `POLICY_UNRESOLVED`/`SOURCE:<ref>`.
- `rules/v1/manifest.toml` + `MANIFEST.sha256` bind the ruleset version/date/sources to the exact
  `g01.toml` digest.
- Status split: 22 `DOCUMENTED_PARTIAL`, 17 `INFORMATIVE`, 11 `POLICY_UNRESOLVED`. The product
  arbitrated a complete P1–P4 default table (`SOURCE:G01-ARB-2026-11-10`: 17 P1, 14 P2, 12 P3,
  7 P4) and explicit thresholds for R-01/R-03/R-12/R-13/H-07/H-12/H-14. Blocked controls keep a
  default priority but produce no verdict until their rule/input exists (Q5, OD-2, H11).
- H-15 carries `na_on = ["macos"]`; all other controls declare their documented platforms.

### 4.14 P3 — G-02 adapter matrix (10 November 2026)

- `docs/aak/g02/AAK_G02_Adaptateurs_v1.md` records every real/TEST adapter with OS/version,
  command/API, parser, budget, cancellation, status, and limitation.
- Real HST01/H-01..H-09 and the delivered H-10..H-26 collectors are `IMPLEMENTED_UNTESTED` (or
  `UNAVAILABLE`/`N/A`/`SND`); host/network/EC TEST doubles are `SIMULATED_TEST_ONLY`.
- `g02_os_matrix.rs` checks all 26 host controls on macOS/Windows, the EC statuses, and safe stop
  on zero budget/cancelled token. `g02_host_m04_m08.rs` checks the H10..H26 matrix and executes the
  real macOS collectors. `g02_parser_fixtures.rs` checks macOS/Windows parser fixtures and rejects
  unknown formats.
- Routing keeps the V1 limitée/V1 complète split: in `TEST`, H01..H09 remain real and H10..H26 keep
  the identified TEST double; in `PRODUCTION`, H10..H26 use the real collector or its declared
  status, never a simulated result. `BudgetExceeded` on one control becomes an explicit unavailable
  observation (`reason_code = 121`), not a silent baseline abort.
- H11 remains blocked (`POLICY_UNRESOLVED`), H23 is out of product scope, H26 remains declarative without an attributed
  schema (`OPEN-SCHEMAS`), H15/H19/H21 are macOS `N/A`, and H20 macOS has no documented
  non-privileged USB policy source (`UNAVAILABLE(1120)`). Consequently the real macOS baseline
  cannot reach 70 % until those points are arbitrated; the server never lowers the threshold.
- H12 checks the global policy and every regular local account; H22 inventories bundle names
  (macOS) or Uninstall entries (Windows) with `Partial` quality; H24 covers Chromium-family and
  Firefox profiles with ID/version/activation only, never profile content.
- P17 delivers the OD-14 H26 declaration: `asset_id`, `backup_ref`, `test_date_utc`,
  `operator`, optional `evidence_ref`, `result`, and `scope`, stored on `Clé A` with SHA-256 and
  readback, attributed to the Auditor, and restored from the snapshot. `CapabilitySupport::Declared`
  and `ArtifactKind::Declaration` carry the declaration without a measurement or verdict; no restore
  is run. In `TEST`, H26 keeps the identified TEST double and the declaration is not counted.
  H11/H20 macOS and H02/H03/H09 remain explicit reserves; H23 is out of product scope. The real macOS coverage target is 17/22
  (73.9 %) when the declaration is present; it is not measured on macOS 27.2/Windows 26H2 and the
  PRODUCTION baseline remains gated by the missing authenticated Q-012 clock.
- No adapter claims `AVAILABLE_VERIFIED` without a reference-config run. Windows 11 26H2 and
  macOS 27.2 remain unexecuted; real network/EC adapters remain out of scope.

### 4.14c E5/E6 — export secret lifecycle and real TEST Backup B (12 November 2026)

- `Stage8Context` carries `secret_created_mono_ms`, `secret_published_mono_ms`,
  `secret_last_activity_mono_ms`, `secret_deadline_mono_ms`, and `secret_end_reason`.
  The end bound is `min(created+4200 s, published+600 s, activity+600 s)`.
- A 60-second reveal masks the display without destroying the buffer. The session stays active
  until the end bound, an explicit close, key removal, lock, role change, or restart. The buffer is
  zeroized and the handle cleared only when the session ends.
- `BackupManifest` v1 and the `AAKB1` package live in `aak-core/src/backup.rs`. The package contains
  the report/export files and a secret-free mission snapshot, with SHA-256 per entry, then is written
  to `Clé B` and read back before `BackupBState::Verified`.
- `backupBRealTest` is opt-in; the V1 limitée default remains `SIMULATED`. Real B is refused in
  `PRODUCTION`. Point B stays `DEFERRED`, protection is `NONE_DECLARED`, and the restore check is
  `READBACK_RECONSTRUCTED`; a real restore belongs to G-08 `C-BACKUP`.

### 4.14d E2 — action plan and report binding (12 November 2026)

- `aak-core/src/action.rs` defines `ActionRecord` with `ActionKind` and `ActionBusinessState` from
  the rules engine and a distinct `ActionExecutionMode` (`AM`, `EC`, `HV1`).
- Findings are validated against the current report findings. `EC` is refused while no qualified
  adapter exists. Risk acceptance is Director-only. Refusal/defer requires a bounded justification.
- `ReportCandidate` now carries sorted `ReportAction` summaries and uses the `AAKREPORT3` digest.
  Adding or changing an action changes the candidate digest; actions are frozen after submission.
- The orchestrator persists actions in the snapshot and exposes them in the report UI. The UI allows
  adding an action from a finding and confirming, refusing, or deferring it.

### 4.14e E4 — age v1 delivery, full PDF, and reader (12 November 2026)

- `aak-export/src/age_profile.rs` implements standard age v1 binary delivery with
  `PK-X25519-V1` (X25519 recipient, deterministic TEST identity derived from the mission) and
  `SECRET-SCRYPT-V1` (32-byte secret, base64url 43 characters, scrypt N=2^18, r=8, p=1).
- `render_report_pdf` emits a deterministic PDF 1.7 multi-page report with perimeter, coverage,
  findings, action plan, reserves, limits, and the report JSON SHA-256. The static guard rejects
  JavaScript, OpenAction, Launch, URI, and EmbeddedFile markers.
- Stage8 uses the X25519 profile in TEST; the reader decrypts with the recipient identity and keeps
  integrity/identity/trust/time/freshness/disclosure separate. Trust remains `NOT_QUALIFIED` without
  an out-of-band recipient binding (T3).
- `SECRET-SCRYPT-V1` is available and tested at library level; E5 owns the secret-remittance cycle.

### 4.14f AL-1/AL-2 — bilingual deterministic Alfred and boundaries (12 November 2026)

- `ApprovedPedagogicalBlock` now carries French and English summaries and limits. Every catalogue
  section and the three modes are bilingual; `CRIT-HELP` never authorizes execution.
- The UI has a persisted FR/EN selector and a runtime dictionary that translates text nodes and
  user-facing attributes, restoring the French source on switch-back. Unknown dynamic messages
  remain French and visible; they must be added to the dictionary.
- AL-2 is enforced by tests: unknown content `404`, out-of-range finding `405`, no shell/network/
  secret markers in the Alfred source, and no execution authority in critical help.

### 4.14g F2/F3 — incident matrix and feasibility report (13 November 2026)

- `docs/aak/f2/AAK_F2_Incidents_v1.md` lists 13 incidents with trigger, expected state,
  no-replay/reconciliation, and evidence test. `src-tauri/tests/f2_incident_matrix.rs` checks the
  matrix and refuses laboratory incidents in `PRODUCTION`.
- `docs/aak/f3/AAK_F3_Bilan_v1.md` classifies every function and lists the remaining reserves.
  `scripts/check-capabilities.sh` checks the 158-entry manifest has unique entries and no
  `AVAILABLE_VERIFIED` without evidence.
- F3 concludes the limited V1 is demonstrable in TEST; the complete V1 is not receivable until
  real network/EC, macOS 27.2/Windows 26H2, F1, and G-08 are executed.

### 4.14h E7 — closure checklist and record (13 November 2026)

- `aak_core::closure` defines `ClosureProfile`, `ClosureGate`, `GateStatus`,
  `ClosureGateResult` and `ClosureRecord` (schema 1). `DEMO` accepts deferred or reserved gates only
  with a matching reserve code; `COMPLETE` requires every gate passed.
- `MissionOrchestrator::closure_checklist` is informational (`MISSING` means "not done yet").
  `build_closure_record` validates and is called only at closure. `COMPLETE` is pre-checked before
  `Backup B`, with the backup gate provisionally passed.
- The record is persisted on `Clé A` as `closure_<audit>_<asset>.json` with fsync/readback and a
  journal commit (`ArtifactKind::ClosureRecord`). Reopening a closed mission requires the record;
  otherwise `CLOSURE_RECORD_MISSING`.
- `UiProjection`/`UiProjectionDto` expose the profile, gates, reserves and retention expiry; the UI
  shows closed status and gate progress.

### 4.14i T3 trust and closure hardening (13 November 2026)

- `aak_export::trust` defines `SigningAuthority`, `SigningIdentity`, `TrustAnchor`, `TrustStore`,
  `RecipientIdentity`, `TrustError`, 12-calendar-month key expiry, 168-hour trust horizon,
  sequence rollback/conflict refusal, revocation, and an unavailable production authority with no
  software fallback.
- Stage8 signs via `build_package_x25519_t3`; `manifest.sig.json` carries the T3 identity and
  `descriptor.json` carries the recipient binding. The reader uses `read_package_x25519_t3` and
  displays integrity, identity, trust, time, freshness, and disclosure separately.
- E7 closure records are verified against the journal commit digest on reopen. A production
  closure without a qualified clock is refused (`CLOSURE_TIME_UNAVAILABLE`).
- T3-HW (secure element, organizational attestation, non-exportability proof) remains blocked by
  OD-1.

### 4.14j macOS 27.2 reference alignment (16 November 2026)

- OD-15 makes macOS 27.2 (26B123) on Mac15,6 the V1 qualification reference. macOS 15/26 and
  Windows 25H2 remain a commercial catalog without qualification.
- `TargetOsVersion::MacOs27` and `MACOS_27` replace `MACOS_15` in `v1_skeleton()` and the generated
  capability manifest. `MacOs15` remains available as a catalog label.
- OD-3 fixes Windows 11 26H2 build 26300.9974 on Dell Pro Tower QCT1250; Dell's WaaS matrix
  (KB 000054430, v60, 2026-10-07) lists 24H2/25H2 but not 26H2, so Windows compatibility remains
  `NOT_VERIFIED` and the Windows campaign stays `BLOCKED`.

### 4.14k OS support table and CVE exclusion (17 November 2026)

- `aak_core::support` defines a minimal OS support table: Windows 11 26H2/25H2/24H2/23H2 and
  macOS 27.2/26.7.3/15.8.3. macOS has no invented EOL date and remains `ACTIVE_SECURITY_UPDATES`.
- H23 and R-17 are permanent `OUT_OF_SCOPE_PRODUCT` non-goals (OD-17); they are excluded from
  coverage and never produce a CVE claim.
- `SUPPORT_ENDED_NO_UPGRADE_PATH` is a lifecycle finding at P1; the audit continues and no
  installation is automatic.
- H04-A remains the separate update-availability check.

### 4.14l M01 update availability check (17 November 2026)

- OD-16 adds `H04-A` to M01: a read-only update availability scan. The audit host may be online
  for this operation; `Clé A` stays offline; the AAK core remains network-denied; only the bounded
  H04-A helper uses the host connection.
- Windows uses `Microsoft.Update.Session` with `IsInstalled=0 and IsHidden=0`; macOS uses
  `LC_ALL=C softwareupdate --list`.
- Budget: 120 s / 1 MiB. No installation, no reboot, no automatic remediation.
- `NO_UPDATES_FOUND` is not compliance; `SOURCE_UNREACHABLE` is `UNKNOWN`.
- H02 uses the minimal support table; H23 is out of product scope.

### 4.14m Real network and EC adapters (18 November 2026)

- `RealNetworkAdapter` implements local context, `NET00`–`NET08` (NET07 macOS), `R01`,
  `R03`–`R16`, `R18`–`R22`, and `R24`. `R02` (no authorized credential source), `R17` (CVE, out
  of product), and `R23` (no SMB signing backend) return explicit `UNAVAILABLE`.
- `R14` is strictly passive; `R18` classifies from one observed port at low confidence; `R19`,
  `R21`, and `R22` return `UNKNOWN` because no declared inventory, validated resolvable
  referential, or segmentation policy exists. A verdict is never inferred from reachability.
- `R20`/`R21`/`R22` are reachable only through `execute_network_control_approved_on` with a
  `NetworkProbeApproval` bound to the scope version; the plain entry point refuses them.
- `RealRemediationAdapter` executes `REM01/02/04/06` under `EcExecutionProfile`:
  `Refused` (default) → `UNAVAILABLE`, `LabUnqualified` → `TEST` only → `IMPLEMENTED_UNTESTED`,
  `ProductionQualified` → `AVAILABLE_VERIFIED`. `REM03`/`REM05` have no named backend.
- Execution order is: profile/environment guard → target/approval digest check → pre-state
  read and digest comparison → bounded elevated write for that single operation → independent
  JSON readback → `AAK-EC-EVIDENCE-V1` digest. The write exit code is never the proof.
- No live network scan or EC execution is claimed; the Tauri orchestrator still uses the
  simulated adapters.

### 4.14n Pre-state, rollback, raw network evidence, declared CIDRs (19 November 2026)

- `RemediationPort::read_pre_state` returns `(sha256, raw)` for one `EC` target; the approval
  digest is computed from the same projected readback the execution compares against.
- `RemediationPort::rollback_ec_remediation` restores the value captured before the remediation.
  An unreadable pre-state is refused; no default is substituted; a rollback never counts as a
  successful correction.
- `NetworkEvidence` + `execute_network_control_evidence_on` carry the raw payload that
  `persist_evidence` must write on `Clé A`; the plain entry points keep returning the structured
  output only.
- `parse_arp_neighbors`, `parse_windows_neighbor_entries`, and `parse_mac_address` yield explicit
  `(ipv4, mac)` neighbours; malformed rows are skipped, never guessed.
- `Stage5State.authorized_cidrs` holds up to 16 operator-declared CIDRs from `D03`, persisted in
  `Stage5Dto`. No CIDR is derived from the host address.
- Limits: no live execution; the Tauri orchestrator still uses the simulated adapters.

### 4.14o Explicit network mode (19 November 2026)

- `NetworkMode { Simulated, Real }` lives in `MissionConfig` and the mission DTO (`networkMode`,
  default `SIMULATED`); the mission form exposes it.
- `Real` is refused outside `TEST` (`NETWORK_REAL_REQUIRES_TEST`), so no production mission can
  activate the real backend before qualification.
- `RealNetworkAdapter::read_neighbors` returns explicit `(ipv4, mac)` pairs from the local
  neighbour cache; `catalogue_port` exposes the expected port per control.
- The real backend does not drive Stage 6 yet: per-neighbour probing would be unbounded
  (20 controls × N neighbours × 5 s) and would create evidence without an operator-validated
  target. The next increment requires an explicit target list and network evidence persistence.

### 4.14p Declared target list and bounded network passes (19 November 2026)

- `aak-core::target_list` parses the OD-25 TOML contract (`version = 1`, `[[asset]]` with
  `label`, `ipv4`, optional `mac`/`ports`/`expected_os`), bounded to 128 assets and 256 KiB.
- Every address must belong to a declared `D03` CIDR; failures carry a stable code and the asset
  index. Nothing is repaired, defaulted, or inferred.
- `TargetList::digest` canonicalizes entries by IPv4, so the evidence digest does not depend on
  declaration order.
- A target enters the perimeter only through an import or an auditor confirmation of an observed
  neighbour; observation alone never includes it.
- OD-26: a network pass runs at most 10 minutes on the process monotonic clock, stops between two
  controls, and then requires an explicit auditor decision (continue or close partially). No pair
  `(target, control)` is ever replayed; a partial close records `NETWORK_COVERAGE_PARTIAL`.
- Limits: import UI, snapshot persistence, and real execution are not wired yet; `R19` remains
  `UNKNOWN` until declared and observed sides are merged.

### 4.14q Target list import and persistence (19 November 2026)

- `Stage6ImportTargets { path }` imports the declared TOML list under an authenticated Auditor,
  in the Network phase only, before any execution.
- Guards: 256 KiB bound, UTF-8 only, declared `D03` CIDRs required, every address in scope. A
  refused import never replaces the accepted list.
- `TargetList` and the raw file SHA-256 are persisted in `SnapshotDto` (`targetList`,
  `targetFileDigest`) and restored on reopen; empty lists restore as the default list so older
  snapshots still open.
- The projection exposes `networkTargets` and `targetListDigest`; the Stage 6 UI offers the path
  field and import button.
- Limits: no real execution, no per-target table, `R19` still `UNKNOWN`.

### 4.14r Observed peers, confirmation, and R19 (19 November 2026)

- `Stage6ObserveTargets` reads the local neighbour cache in `Real` mode only, filters addresses
  outside the declared CIDRs, and preserves earlier confirmations. It emits no packet.
- `Stage6ConfirmTargets` accepts only an observed address; an unknown address is refused
  (`TARGET_NOT_OBSERVED`). A peer stays `TO_IDENTIFY` until that explicit act.
- `classify_targets` yields the five `R19` states: `CONFIRMED`, `CONFLICT`, `TO_QUALIFY`,
  `OBSERVED_CONFIRMED`, `TO_IDENTIFY`. A different observed MAC is a conflict, never an
  overwrite; a declaration without MAC stays `TO_QUALIFY`.
- `observed_peers` are persisted in the snapshot and restored on reopen.
- Limits: `R19` is not yet persisted as a `ControlRecord` or evidence, and the real observation
  path is only exercised on the machine.

### 4.14s Bounded real network execution (19 November 2026)

- `persist_network_evidence` writes network artifacts under the `0x80 | control index` namespace;
  host control codes stay `0..=25`, so the two families cannot collide.
- In `Real` mode, `Stage6RunNetwork` builds a deterministic queue of
  `(confirmed target × fixed-port control)` pairs, executes at most 16 pairs per dispatch, and
  stops between pairs when the ten-minute pass deadline (OD-26) is reached.
- A pair already recorded in `network_done_masks` is never replayed; masks are persisted, so a
  restart resumes without replay and without claiming a pass continuation.
- `Stage6CloseNetworkPartial` closes the phase with `NETWORK_COVERAGE_PARTIAL` recorded in the
  verified network report.
- `r_applicable_mask` / `r_covered_mask` are set per target slot from the observed quality.
- Limits: only fixed-port controls run (`R01`, `R04`–`R12`, `R10`); `R03`, `R13`, `R15`, `R16`
  need a declared port or protocol; `R19` is not yet persisted as a finding.

### 4.14t Complete R19: exclusion, conflicts, evidence, coverage (19 November 2026)

- `R19` exposes the four corpus classes: `TO_IDENTIFY`, `TO_QUALIFY`, `CONFIRMED`, `EXCLUDED`
  (plus `OBSERVED_CONFIRMED` for assets added by explicit confirmation).
- Exclusion (`Stage6ExcludeTargets`) is an explicit auditor act: evidence is kept, the asset
  leaves the execution queue, and its `asset_id` never changes.
- A MAC conflict is resolved only by adopting the observed MAC or excluding the asset; there is
  no silent third option.
- Every declared target produces an `AAK-R19-V1` evidence artifact via
  `persist_network_evidence` (control `R19`) and sets `r_applicable_mask` / `r_covered_mask`.
- The network report carries per-class counts and `R19_CACHE_PARTIAL` when no neighbour was
  observed while targets exist. `R19` stays `INFORMATIF_UNIQUEMENT`, `P3`, never a verdict.
- Deviation: the proof is a per-asset artifact plus coverage, not a host `ControlRecord`; the
  host record type cannot carry a network control.

### 4.14u Complete FR/EN UI and packaging (19 November 2026)

- Every cockpit `textContent` assignment goes through `t()`; the FR/EN dictionary holds 262
  entries. Three tests lock parity: non-empty English value for every message, no raw
  `textContent = "..."`, and effective translation of the extracted strings.
- `bundle.active` is enabled with `icns`/`ico`/PNG icons and the existing restrictive CSP.
- `scripts/verify-package.sh` refuses an inactive bundle, a missing icon, a permissive CSP, or a
  secret-like file (dotenv, PEM, KEY, P12, PFX) in the packaging tree.
- Procedure: `docs/aak/packaging/AAK_Packaging_v1.md`.
- Limits: the 128 px source icon is interpolated, no code signing or notarization, and no package
  has been produced or installed on Windows 26H2 yet.

### 4.14v F1 replay harness (19 November 2026)

- `src-tauri/src/f1_replay.rs` replays stages 3 → 8 through the same typed `UiEvent`s as the UI:
  activation, S01–S07, D01–D07, network plan, network pass, host baseline, report, Director
  validation, and closure.
- `ReplayMode::Real` requires an OD-25 TOML target list and closes partially when the ten-minute
  pass pause is reached, so a campaign never hangs.
- The harness refuses any non-`TEST` environment, asserts the phase after each step, and emits a
  secret-free `AAK-F1-REPLAY-V1` JSON trace.
- Limits: this is the scaffold, not the gate. F1 still requires the identified builds
  (macOS 27.2.1 / Windows 11 26H2), real network and EC adapters, and the documented macOS UI pass.

### 4.14w Declared services and residual i18n (19 November 2026)

- The mission form is translated after injection (`translateDocument`), and terminal labels go
  through `t()`. The regression test forbids any French literal in `innerHTML`, quoted or in a
  template.
- OD-27 adds a closed `ServiceKind` vocabulary to the target list, digest, and snapshot:
  `smb`, `ssh`, `rdp`, `telnet`, `ftp`, `vnc`, `rtsp`, `nfs`, `printing`, `http`, `https`.
- `service_controls(service, declared_ports)` maps a service to its controls and port: standard,
  or the first declared port for `http`/`https`. One port per control in this increment.
- The pass builds its queue from declared services; without services it falls back to the fixed
  catalogue ports. No port sweep is introduced.
- OD-28 removes `R03` from the real pass: the corpus expects a database handshake, not HTTP. It
  is `UNAVAILABLE` with `R03_DB_PROTOCOL_ABSENT`.

### 4.14x EC corrective loop (19 November 2026)

- Stage 7 exposes `Stage7ProposeEc`, `Stage7ApproveEc`, `Stage7ExecuteEc`, and
  `Stage7RollbackEc`. A proposal reads the pre-state and stores its digest and raw payload.
- Approval is single-use and bound to the target digest, kind, and pre-state digest.
- Execution evaluates the 14 `EcAdmissibilityGuards` through
  `is_ec_executable_with_profile`: `LabUnqualified` requires the thirteen observable guards and
  ignores `adapter_qualified` (recorded as a laboratory exception); `ProductionQualified`
  requires all fourteen; `Refused` never executes.
- Only the independent readback decides success (`SUCCESS_VERIFIED`); the write exit code is
  never the proof. A rollback restores the captured pre-state and never counts as a correction.
- The backend is the laboratory double off-Windows and the real adapter on Windows. Outcomes are
  kept in `ecOutcomes` and the snapshot.
- Limits: no live execution, `REM03`/`REM05` refused, no Stage 8 `ActionRecord` yet, `C-EC`
  qualification pending.

### 4.14y Degraded host-only path (19 November 2026)

- `Stage6DeclareHostOnly { reason_code }` lets the auditor continue in host-only mode when the
  network phase is blocked.
- The path is policy-gated by `OpenHostOnlyFallbackPolicy`: resolved in `TEST`, unresolved in
  production (refused). Without plan approval it is refused.
- The core marks the phase blocked, verifies the blocked record, authorizes the degraded path,
  routes to Stage 7, and keeps the network-coverage reserve. No network asset is created.
- Limits: no real blocked-network exercise yet, and the reserve is not yet carried into the final
  report (I5).

### 4.14z R19 in the final report (19 November 2026)

- `R19Summary` carries six counts (`confirmed`, `conflict`, `to_qualify`, `observed_confirmed`,
  `to_identify`, `excluded`) plus `cache_partial`.
- `ReportCandidate` includes the summary and the digest binds it; the domain prefix becomes
  `AAKREPORT4`, and the frozen known vector is updated with the migration note.
- A PDF section "Inventaire réseau (R19)" exposes the counts and states that `R19` stays
  informative (`P3`) with no compliance verdict.
- Limits: the `R19_CACHE_PARTIAL` reserve is informative; qualification remains `C-NETWORK`.

### 4.14aa Capability manifest aligned (19 November 2026)

- Real network controls are `IMPLEMENTED_UNTESTED`; `R02`, `R03`, `R17`, `R23` are `UNAVAILABLE`
  with reasons `17`, `26`, `25`, `18`; `R01` is unavailable on Windows (`13`); `NET07` is
  unavailable on Windows (`15`).
- EC entries: `REM01/02/04/06` are `IMPLEMENTED_UNTESTED` on Windows, `REM03/REM05` are
  `UNAVAILABLE` (`7`), and macOS is `NOT_APPLICABLE_WITH_REASON` (`16`).
- The Rust skeleton and `capabilities/v1/manifest.json` stay byte-for-byte equivalent; the
  checker rejects any `AVAILABLE_VERIFIED` without evidence.
- Limits: no `TESTED_ON_IDENTIFIED_CONFIG` entry; qualification remains `C-NETWORK`/`C-EC`.

> **F1/F2/F3 update (12–13 December 2026)**: `R01` Windows and `NET00/NET01` moved to
> `IMPLEMENTED_UNTESTED`; `H09` macOS now has an informative collector; `H11` becomes a
> metadata-only rule and `R13` a TLS rule with a native Windows probe. This 4.14aa entry
> remains the 19 November snapshot.

### 4.14ab Repository hygiene, quality gate, export (20 November 2026)

- Toolchain pinned to 1.100.0; `rustfmt`, `clippy` and editor configuration committed.
- `make check` runs `scripts/check-all.sh`: format, clippy, Rust tests, UI typecheck and tests,
  packaging inputs, capability manifest, rule literals, secret scan, and `cargo audit`.
- `cargo audit` surfaced `RUSTSEC-2026-0387` in `crypto-bigint` (via `age`/`p256`). No fixed
  upstream release exists; the `p256` path is compiled but never exercised. The accepted risk is
  documented in `SECURITY.md` and the ignore rationale lives in `.cargo/audit.toml`.
- `scripts/export-source.sh` produces a clean source export with a SHA-256 manifest, a size
  report, and no build artifact or personal path (280 files, 5.4 MB).
- Limits: large-file decomposition and coverage measurement remain; no CI workflow yet.

### 4.14ac Orchestrator module split (20 November 2026)

- `src-tauri/src/orchestrator.rs` becomes `orchestrator/mod.rs`; the ~2 530-line test module
  moves to `orchestrator/tests.rs` as a child module, which preserves private access without
  widening visibility.
- References in `docs/`, `scripts/generate-g07.py`, and the traceability matrix are updated.
- The stage-specific extraction (`stage3`, `stage4_5`, `stage6`, `stage7`, `stage8`, `ec`,
  `projection`) remains; child modules can access the parent's private fields and methods, so no
  `pub(crate)` cascade is required.

### 4.14ad Resolver allowlist and probe guards (20 November 2026)

- `resolve_program` now resolves every binary the real collectors actually spawn: `arp`, `route`,
  `ping`, `dscacheutil`, `networksetup`, `tcpdump`, `smbutil`, `showmount`, `openssl`, all to
  absolute paths. Without this, the probes returned `UNAVAILABLE(7)` while the manifest claimed
  `IMPLEMENTED_UNTESTED`.
- Three tests prevent regression: a source scan fails on any literal `run_probe` program that does
  not resolve; a resolution test covers the nine network binaries; a macOS test executes `arp -an`
  for real.
- The Windows `Resolve-DnsName` script no longer interpolates an arbitrary hostname:
  `is_safe_hostname` restricts it to alphanumerics, `-`, and `.`.
- Hygiene: local artifacts removed, verification log sanitized (`<repo>`), export moved outside the
  repository (`$AAK_EXPORT_DIR`).

### 4.14ae Collector mode and test determinism (20 November 2026)

- `CollectorMode { Auto, Simulated, Real }` lives in `MissionConfig` and the DTO
  (`collectorMode`, default `AUTO`). `Auto` keeps the product behaviour; `Simulated` is refused
  in `PRODUCTION`; `Real` forces real collectors.
- Orchestrator tests and the F1 harness use `Simulated`, removing real subprocesses from 51
  tests and making the coverage assertion deterministic.
- The pipe-drain deadline in `join_reader` moves from 250 ms to 2 s, which was the most likely
  cause of silent degradation under parallel test load.

### 4.15 P4 — G-03 persistence and recovery (10 November 2026)

- `MountedVolumeAdapter` holds an exclusive advisory lock (`.aak_store.lock`, `fs2`) for its
  lifetime; a second writer is refused and the lock is released on drop/process death.
- The documented sequence is intent → fsync/readback → commit → fsync/readback → double-slot
  record → intent removal → in-memory revision. The slot is the second recovery source.
- Crash points C0–C6 map to `ResolvedNoEffect`, `ResolvedCommitted`, `InconsistentBlocked`, or a
  blocked `UNKNOWN`; no event is replayed. Orphan snapshots are ignored; a committed
  `StateSnapshot` without payload is refused.
- `g03_crash_points.rs` and `g03_concurrency.rs` cover the new protocol; existing tests cover
  corrupt slots, legacy commit recovery, key removal, and unknown commits.
- Limits: unkeyed SHA-256 (OD-1), no physical power-loss qualification (Q-019), advisory lock is
  not a security boundary, `Backup B` remains a distinct mechanism.

### 4.16 P5 — G-04 crypto profile (10 November 2026)

- OD-1 decision: `SOFTWARE_KEYSTORE_ONLY`; hardware secure element/token is
  `SPECIFIED_NOT_DELIVERED`; attestation is `NOT_CLAIMED`.
- Argon2id (64 MiB, t=3, p=1, per-mission salt), Base32 Crockford codes, domain tags
  (`DIRECTOR-V1`, auditor epoch), persistent 3-strike counters, 72-hour auditor window, 10-minute
  session lock, 60-second export secret.
- Credential records are 156 bytes; raw codes are never stored. SHA-256 is unkeyed and
  tamper-evident only (OD-1); a keyed MAC/secure element is future work.
- Loss/theft of A stops the mission; there is no host fallback. A lost mission is not recoverable
  from `Backup B` (no codes/credentials); a new mission with a new A and Envelope ID is required.
- `g04_verifier_integrity.rs` verifies the software profile, raw-code absence, and tamper detection.
- Export signature/encryption remains E4; no hardware attestation/side-channel/FIPS claim.

### 4.17 P6 — G-05 storage budget (10 November 2026)

- `aak_core::budget` implements the Export v2 §9/T6 arithmetic: `R = 2 GiB`,
  `W = 2*S + 256 MiB`, destination `ciphertext + descriptor + signature + 64 MiB + R`.
- Collection gates are `Allow < 70 %`, `Warn >= 70 %`, `Block >= 90 %` (inclusive), using checked
  `u128` arithmetic. Reservations are atomic; `release` is idempotent.
- `require_bounded_len` fails with `WouldTruncate` instead of silently shortening output.
- `g05_size_accounting.rs` covers workspace, reserve, destination, thresholds, reservations, and
  anti-truncation. `S`/`C` remain build-specific inputs (OD-3); the logical reservation is not a
  security boundary and does not protect against a third party filling the volume.

### 4.18 P7 — G-06 retention (10 November 2026)

- `aak_core::retention` implements Q8/G-06: validated dossiers expire 12 calendar months after
  final validation; unvalidated dossiers expire 12 calendar months after last activity.
- The acceptance-evidence exception (OD-10) applies only to an unvalidated product dossier with
  acceptance evidence and no experimentation data; it requires manual review and invents no
  additional deadline. Experimentation data is purged after the campaign (Q7).
- `simulate_purge` returns a `PurgePlan` with `simulated = true`; no file is deleted and no
  absolute-erasure promise is made.
- `retention_12_months_last_activity.rs` and `recette_exception.rs` cover leap-day clamping,
  exact deadlines, validation-vs-activity basis, exception scope, and experimentation purge.

### 4.19 P8 — G-07 traceability matrix (10 November 2026)

- `docs/aak/g07/traceability.toml` contains 142 requirements: Q1–Q11, OD-1–OD-16, V1–V9,
  A1–A7, 1A-01–1A-07, G-01–G-08, P0–P33, H-01–H-26, R-01–R-24.
- Each requirement carries docs/code/tests links and a status: 44 `IMPLEMENTED`, 50 `PARTIAL`,
  12 `DECIDED`, 20 `DEFERRED`, 0 `OPEN`.
- `g07_requirement_links.rs` checks uniqueness, required families, existing paths/tests, status
  evidence, and the G-01 registry/test linkage. `scripts/generate-g07.py` regenerates the matrix.
- `PARTIAL`/`DEFERRED`/`OPEN` are explicit reserves, never success claims. G-08 qualification
  remains open.

### 4.20 P9 — G-08 qualification plan (10 November 2026)

- `docs/aak/g08/AAK_G08_Qualification_v1.md` and `reports/v1/acceptance/qualification-plan.toml`
  define 10 campaigns: host macOS/Windows, network, EC, export, backup, crypto, retention,
  offline, audit.
- OD-3 is fixed for macOS: macOS 27.2 (26B123) on Mac15,6 and Windows 11 26H2 26300.9974 on
  Dell Pro Tower QCT1250; Windows 26H2 compatibility remains `NOT_VERIFIED` and keeps the
  Windows campaign `BLOCKED`.
- OD-4 is decided: isolated lab, no Internet, snapshots/rollback, timestamped SHA-256 evidence,
  product-owner signer. `C-EC` is `PARTIAL` (REM-03/05 backends).
- `g08_campaign_results.rs` validates plan completeness and rejects any unexecuted campaign
  marked `PASS`/`QUALIFIED`. `verify-windows.ps1` collects Windows smoke evidence only.
- No qualification result is claimed before the exact configuration and campaigns are executed.

### 4.21 P10 — D4 runtime rules (10 November 2026)

- `aak_core::rules_runtime::RuleCatalog` loads the embedded `g01.toml`, verifies
  `manifest.toml`/`MANIFEST.sha256` via `verify_and_parse`, and builds O(1) host/network indexes.
- Each control carries a stable `rule_id` (H 101–126, R 201–224) and a P1–P4 default. The adapter
  `DeterministicCatalogRulesAdapter` delegates to the catalog; no business threshold or priority
  formula remains in adapter code.
- `INFORMATIVE`/declarative controls count as covered when the observation is Valid/Partial and
  never produce an unfavorable finding. `POLICY_UNRESOLVED` controls remain uncovered.
- `rules_hash.rs` rejects tampered TOML before parsing; `rules_registry.rs` validates structure;
  `rule_literals_clean.sh` checks that control IDs stay in `rules/v1`.

### 4.22 P11 — D2/D3 network plans (10 November 2026)

- `ScopeGuard` requires private, authorized, unambiguous, current scope before any network work.
- `DiscoveryPlan` must be non-empty and approved; `NET07` is strictly passive and emits zero
  packets, while NET02–NET06/NET08 are active.
- `NetworkControlPlan` tracks R01–R24; R20 requires a separate approval and is skipped by the
  orchestrator unless that approval exists. The current demo executes 23 controls and records
  `r20_skipped=true`.
- Auto-attachment requires hostname + hardware identifier, one unique candidate, comparable
  sources, and no contradiction; otherwise human physical review is mandatory.
- `NOM-PC-V1` uniqueness is case-insensitive and never mutates `asset_id`/hostname.
- Network TEST doubles report `SIMULATED_TEST_ONLY`; real packet capture/adapters remain absent,
  so G-08 `C-NETWORK` stays `TO_RUN`.

### 4.23 P12 — E3 real report (10 November 2026)

- `aak_core::report::ReportCandidate` binds `audit_id`, ruleset version/digest, frozen host
  coverage, host/network counts, findings, reserves, and decisions into a canonical SHA-256 digest.
- Findings are sorted by rule/control; reserves include R20 skipped and unresolved H02; H23 is out of product scope;
  decisions stay empty until E2.
- `stage8_prepare` returns `ProgressOnlyView` below 70 % and never transitions to `DraftReady`.
- `stage8_submit`/`stage8_validate` rebuild the candidate and compare its digest with the frozen
  `candidate_digest`; any ruleset or coverage change is refused before Director validation.
- `report_blocked_below_70.rs`, `candidate_ruleset_digest.rs`, and `coverage_recomputed.rs`
  cover the three E3 gates. The UI already exposes the candidate digest and coverage.

### 4.24 P13 — E4a export core (10 November 2026)

- `aak-export` builds a deterministic T1–T7 manifest with closed categories, hashes/sizes, and a
  canonical digest.
- Ed25519 signatures use the explicit `AAK-ED25519-SHA256-TEST-V1` profile and a statement bound to
  the manifest; no production signature is claimed.
- External delivery is always encrypted; the historical `SECRET-SCRYPT-V1-TEST` profile is superseded by `PK-X25519-V1` (E4/P21). Clear mode/profile is refused.
- The static-PDF guard rejects `/JavaScript`, `/JS`, `/OpenAction`, `/Launch`, `/URI`, and
  `/EmbeddedFile`.
- The T1.1 reader displays integrity, identity, trust, time, freshness, and disclosure separately,
  refuses auditor codes, portable installation, and unqualified OS.
- `stage8_publish` (TEST) reads the host JSON/Markdown, renders a static PDF, builds the T1–T7
  manifest, signs it, encrypts the package, writes `ciphertext.bin`/`manifest.sig.json`/
  `descriptor.json` with fsync/readback, and binds plan/preview to the manifest digest and
  publication to the ciphertext digest. A second publication to the same directory is refused;
  production is explicitly unsupported.
- The library is tested (11 pipeline tests) plus the nominal Stage8 integration. The T1.1 reader
  is exposed through `verify_export_axes`; `deliver_export_package` copies the ciphertext,
  signature, and descriptor to `export_delivery/export-test-1/` with readback and re-verification.
  UI buttons drive both commands in Stage 8.
- P21 delivers X25519/age and the full multi-page PDF. Remaining limits: local TEST destination,
  no real external recipient/receipt, no qualified OS/build reader combination.

---

## 5. DSA analysis (complexities, memory/CPU trade-offs)

| Critical Operation | Custom Structure Chosen | Why not `std` (`HashMap` / `Vec<Box<T>>`)? | Amortized Time | Worst-Case Time | Memory Footprint |
|---|---|---|---|---|---|
| **Stage 8 Global Coverage (`10*num >= 7*den`)** | `HostCoverageSoA` with `[u32; 64]` bitmasks per property (`H01..H26` = bits `0..25`) | `HashMap<(AssetId, ControlId), Finding>` incurs hashing overhead, pointer chasing, heap allocations, and non-deterministic iteration order. | `O(H)` where `H <= 64` hosts (~64 `POPCNT` instructions) | `O(H)` (`< 50 ns`, zero alloc) | `2,752 bytes` static contiguous |
| **Stage 6 Network Controls Tracking (`R01..R24`)** | `NetworkAssetSoA` with `[u32; 128]` bitmasks (`R01..R24` = bits `0..23`) | Dynamic per-host `Vec<NetControlResult>` fragments heap and requires linear scans per control lookup. | `O(1)` bit test / set per `(asset_slot, R_idx)` | `O(1)` | `5,312 bytes` static contiguous |
| **Stage 6 Auto-Match & `NOM-PC-V1` Allocation** | Fixed sorted arrays `[u64; 128]` of `(hostname_hash, hw_id_hash)` + `[u16; 128]` sequence bitmap | `HashMap<String, Asset>` clones strings in the matching loop and risks non-deterministic tie-breaking when checking candidate uniqueness. | `O(A)` scan over `A <= 128` declared/observed assets | `O(A)` (`< 200 ns`, zero alloc) | `2,048 bytes` static |
| **Stage 7 Guard P1 / P2 / P3 Lookup** | Flat 2D array `[BaselineFindingCell; 64 * 26]` indexed by `host_slot * 26 + ctrl_idx` | Nested maps cannot structurally guarantee write-once baseline cells alongside separate `ec_verified_mask: [u32; 64]`. | `O(1)` direct index lookup | `O(1)` | `64 * 26 * 48 B = 79,872 bytes` (~78 KB) |
| **Canonical Digest & Snapshot Serialization** | Deterministic `BTreeMap` / pre-sorted flat slices (`[ArtifactRef]`) + streaming SHA-256 | `std::collections::HashMap` uses randomized SipHash seeds per process, breaking reproducible JCS/SHA-256 digests across restarts! | `O(K)` over sorted keys | `O(K log K)` on insertion | Zero extra heap copy (streaming hash) |
| **Secret Handle Management (`SECRET_UI`)** | Fixed 4-slot generational slab `[SecretSlot; 4]` with explicit zeroize-on-drop | Passing `String` across IPC/state clones secrets into allocator pages, logs, and panic backtraces. | `O(1)` slot lookup by `(slot_idx, generation)` | `O(1)` | `4 * 128 B = 512 bytes` locked in RAM |

---

## 6. Rejected alternatives + price

1. **Rejected Alternative A: Six Separate Mini-Applications or Six Independent Stage Stores (Stages 3 to 8)**
   - **Price if chosen**: Requires manual file editing or ad-hoc import/export glue between stages; breaks continuity of `audit_id`, `scope_version`, `credential_epoch`, and `Revision(u64)`; makes global invariants (such as the 10-minute Director-only unlock, 72-hour auditor expiration, or tracing Stage 8 coverage back to Stage 6 `NOM-PC-V1` and Stage 7 `H01..H26`) impossible to prove.
   - **Our choice**: Single unified `MissionStateHot` and a single transactional store on `Clé A` shared across Stages 3 to 8.

2. **Rejected Alternative B: Array-of-Structs with Heap Maps (`HashMap<AssetId, HashMap<ControlId, Finding>>`) for Host & Network Audits**
   - **Price if chosen**: Non-deterministic iteration order breaks canonical SHA-256 snapshot digests; pointer chasing across 1,664 `(host, control)` pairs; risk of accidental baseline mutation during Stage 7 remediation (violating Guard P2); heap allocations inside the coverage calculation loop.
   - **Our choice**: `HostCoverageSoA` and `NetworkAssetSoA` using `u32` bitmasks for `H01..H26` (26 bits) and `R01..R24` (24 bits) plus a write-once `BaselineFindingCell` table.

3. **Rejected Alternative C: Automatic Retry / Transparent Replay on Disk or Execution Uncertainty (`COMMIT_UNKNOWN`)**
   - **Price if chosen**: Violates core AAK safety invariants. Replaying an interrupted network scan, an OS remediation (`REM01..REM22`), a credential generation (`D04`/`D06`), or a deliverable publication after an uncertain write can double-apply OS changes, invalidate a delivered auditor code without the Director knowing, or corrupt the audit trail.
   - **Our choice**: Explicit `CommitGateState::BlockedUnknown { intent_id }` that halts all mutations and requires deterministic readback reconciliation (`StoreRecoveryPort::reconcile_unknown_intent`).

4. **Rejected Alternative D: Giving Alfred LLM / Function-Calling Access to System State, Shell, or Secrets**
   - **Price if chosen**: Introduces prompt injection, non-deterministic verdicts, secret leakage into context windows, and offline/online ambiguity.
   - **Our choice**: `AlfredLocalPort` is a pure read-only lookup over static, versioned pedagogical catalogs (`S01..S07`, `D01..D07`, critical finding explanations) keyed by `(PedagogicalAnchor, AccompanimentMode)`.

5. **Rejected Alternative E: Silent Fallback to Host Disk When `Clé A` Is Disconnected**
   - **Price if chosen**: Leaves sensitive cleartext or partial audit artifacts on the audited workstation, violating the zero-host-footprint security rule.
   - **Our choice**: Immediate `CancelToken` trigger on `KEY_A_REMOVED`, memory secret zeroization, and transition to `HaltedKeyRemoved` with zero writes to the host filesystem.

---

## 7. Risks (aliasing, hot-loop alloc, contention)

1. **Risk 1 — Torn Writes or `COMMIT_UNKNOWN` on Sudden USB `Clé A` Removal**
   - **Mechanism**: User unplugs `Clé A` (or triggers the `KEY_REMOVED` / `COMMIT_UNKNOWN` fault injector) mid-write between `intent` and `commit`.
   - **Mitigation**: Two-phase journal on `Clé A` (`intent.<rev+1>.json` + `fsync` → `snapshot.<rev+1>.json` + `fsync` → readback SHA-256 verification). If any step fails or times out, `commit_mutation` returns `CommitOutcome::Unknown`, engaging `CommitGateState::BlockedUnknown` until `reconcile_unknown_intent` inspects the volume on re-insertion.

2. **Risk 2 — Mutability Aliasing & Contention Between `Supervisor` (250 ms tick) and Long-Running Bounded Collectors (`Stage 6` / `Stage 7`)**
   - **Mechanism**: A Stage 7 collector (`H01..H26`) or Stage 6 discovery step (`NET02..NET08`) runs for up to several seconds while the `Supervisor` must poll `Clé A` presence and inactivity every 250 ms without blocking the UI or holding `&mut MissionStateHot`.
   - **Mitigation**: Collectors never borrow `MissionStateHot`. The orchestrator extracts a copy of the 16-byte `ExecutionBudget` and clones an atomic `CancelToken` (`Arc<AtomicBool>`), runs the bounded collector outside the state lock, and only acquires `&mut MissionStateHot` at completion to validate and commit the resulting `MutationDelta`. If the `Supervisor` detects `KEY_A_REMOVED` or `INACTIVITY_10M`, it flips the `CancelToken` atomically in `O(1)` and immediately locks `MissionStateHot`.

3. **Risk 3 — Secret Leakage via Tauri IPC Serialization, Debug Logs, or Crash Dumps**
   - **Mechanism**: Raw PINs/codes (`Director` code, `Auditor` 72h code, `Stage 8` export secret) passing through serde JSON payloads or `Debug` formatting could end up in webview logs or snapshots.
   - **Mitigation**: `SecretHandle` is a 16-byte opaque generational index; raw bytes exist only inside `AuthSecretPort`'s fixed 4-slot zeroize-on-drop buffer (`[u8; 64]`), which implements custom `Debug` (`"<REDACTED_SECRET>"`), forbids `Serialize`, and is wiped by `zeroize_all_secrets_immediately()` on lock, role change, 60s expiry, or `Clé A` removal.

4. **Risk 4 — Offline Clock Drift or Manipulation Affecting the 72-Hour Auditor Code or 10-Minute Lock**
   - **Mechanism**: Since AAK runs 100% offline without NTP, the host OS wall clock could be rolled back to bypass the 72-hour auditor expiration, or jumped forward during a session.
   - **Mitigation**:
     - The **10-minute inactivity lock** and **60-second secret reveal** use strictly monotonic time (`TimePort::monotonic_ms()`), immune to wall-clock adjustments.
     - The **72-hour auditor delegation** uses `TimePort::qualified_utc_seconds()` anchored at `D06` issuance, coupled with a monotonic high-water timestamp persisted on `Clé A` on every commit (`max_observed_utc_s`): if the host wall clock is behind `max_observed_utc_s`, `TimePort` flags a clock regression and refuses auditor authentication until reconciled.

5. **Risk 5 — Leakage of `SIMULATED` Doubles into `PRODUCTION` Mode**
   - **Mechanism**: A `TEST` double for a collector or remediation could accidentally be invoked when running in `EnvironmentMode::Production`.
   - **Mitigation**: Structural check in `CommitWithGuardsAndReadback` and `HostCoverageSoA`: every `BoundedCollectorOutput` and `ArtifactRef` carries a non-optional `EvidenceOrigin` tag (`Real` vs `Simulated { hypothesis_id }`). In `EnvironmentMode::Production`, any `Simulated` bit in `origin_sim_mask` or any `PolicyEvaluation::TestHypothesis` triggers an immediate hard abort (`SimulatedDataForbiddenInProduction`).

## R2 — Extension audit multi-postes (2 décembre 2026)

Status: **Validated** (extension R2 ; le design §1–§7 reste `Validated`).
Source: `docs/CONTEXT.md` §8 (Validated), `docs/ALIGNMENT-V3/R2-HOST-SESSION.md`.

### R2.1 Data flow

```text
D03 scope + R19 confirmed hosts
        │
        ▼
include_host(asset_id, display_name, included_at_utc_s)
        │
        ▼
HostSessionRegistry (slot 0..63)
        │  active_host = Some(slot)
        ▼
open_baseline(slot) ──► HostCoverageSoA[slot] (masks)
        │
        ▼
26 controls ──► ControlRecord (flat Vec) ──► evidence refs
        │
        ▼
close_baseline(slot) ──► BaselineStatus::ClosedVerified
        │
        ▼
modules M01..M08 ──► dispositions
        │
        ▼
decision (Corriger / Plus tard / Ne pas corriger)
        │
        ▼
host status (Undetermined | ATerminer | Complet) + reserve
        │
        ▼
global coverage ──► ReportCandidate + ReportPresentation
```

### R2.2 DOD layout (hot/cold split)

**Hot** (per control, 64 slots max):

- `HostCoverageSoA` : 2 752 octets, 43 lignes de cache, masques contigus.
- `active_host: Option<u16>`.
- `record_start: [u16; 64]`, `record_len: [u8; 64]` : plage des `ControlRecord`
  du poste dans le Vec plat (26 max par poste).
- `host_state: [HostSessionState; 64]` : état compact par slot.

**Cold** (hors boucle de collecte) :

- `records: Vec<ControlRecord>` plat, append-only, une plage contiguë par poste.
- `host_sessions: Vec<HostSessionRecord>` : `asset_id`, `slot`, `display_name`,
  `included_at_utc_s`, `closed_at_utc_s`, `status`.
- `h26_declarations: Vec<Option<H26Entry>>` (une par slot).
- `update_checks: Vec<Option<UpdateAvailability>>` (une par slot).
- `baseline_deliverables: Vec<Option<VerifiedDeliverable>>` (une par slot).
- `actions: Vec<ActionRecord>` global, avec `host_asset_id` optionnel.

Justification : la collecte itère sur les masques SoA ; les détails (preuves, H26,
mises à jour, livrables) sont consultés après la collecte et ne doivent pas polluer
les lignes de cache chaudes.

### R2.3 Candidate structures

```text
enum HostSessionState {
    Included,        // 0
    BaselineOpen,    // 1
    BaselineClosed,  // 2
    ModulesOpen,     // 3
    Closed,          // 4
}

struct HostSessionRecord {
    asset_id: AssetId,
    slot: u16,
    display_name: String,       // borné, 1..=120
    included_at_utc_s: u64,
    closed_at_utc_s: Option<u64>,
    status: HostPostStatus,     // Undetermined | ATerminer | Complet
}

struct HostSessionRegistry {
    sessions: Vec<HostSessionRecord>,   // index = slot
    state: [HostSessionState; 64],
    record_start: [u16; 64],
    record_len: [u8; 64],
    active: Option<u16>,
}

struct HostAudit {
    registry: HostSessionRegistry,
    coverage: HostCoverageSoA,
    records: Vec<ControlRecord>,
    h26: Vec<Option<H26Entry>>,
    updates: Vec<Option<UpdateAvailability>>,
    deliverables: Vec<Option<VerifiedDeliverable>>,
}
```

Signatures (pseudocode, pas du code final) :

```text
include_host(asset_id, display_name, identity) -> Result<u16, Stage7Error>
open_baseline(slot) -> Result<(), Stage7Error>
record_control(slot, control, output, finding) -> Result<(), Stage7Error>
close_baseline(slot) -> Result<ArtifactRef, Stage7Error>
review_module(slot, module, disposition) -> Result<(), Stage7Error>
record_decision(slot, rule_id, decision, actor, justification) -> Result<u32, ActionError>
finish_host(slot) -> Result<HostPostStatus, Stage7Error>
aggregate_coverage() -> GlobalHostCoverage
```

### R2.4 Pseudocode

```text
open_baseline(slot):
  if active is Some(_) -> Err(BASELINE_ALREADY_OPEN)
  if state[slot] != Included -> Err(INVALID_HOST_STATE)
  if key_a_status != PresentAndVerified -> Err(KEY_A_REQUIRED)
  state[slot] = BaselineOpen
  active = Some(slot)

record_control(slot, control, output):
  if active != Some(slot) -> Err(HOST_NOT_ACTIVE)
  if state[slot] != BaselineOpen -> Err(BASELINE_NOT_OPEN)
  if coverage.baseline_state[slot] == ClosedVerified -> Err(BASELINE_IMMUTABLE)
  coverage.record_baseline_control(slot, ...)
  note_control_record(slot, records.len())  // validate first
  records.push(ControlRecord { asset_id, control, ... })  // infallible
  // The orchestrator loop records each of the 26 controls exactly once.

close_baseline(slot):
  if active != Some(slot) -> Err(HOST_NOT_ACTIVE)
  if !baseline_close_guard(slot) -> Err(BASELINE_CLOSE_GUARD_FAILED)
  state[slot] = BaselineClosed
  coverage.baseline_state[slot] = ClosedVerified
  active = None
  persist_baseline_deliverable(slot)

finish_host(slot):
  if state[slot] != ModulesOpen -> Err(INVALID_HOST_STATE)
  if has_unknown_effects_or_writes -> Err(UNKNOWN_WRITES_OR_EFFECTS_PENDING)
  if !COMPLETENESS_POLICY_RESOLVED {
      // UI/report map Undetermined to "À terminer — profil non arbitré" + O05.
      status = Undetermined
  } else if all_applicable_covered(slot) && modules_done(slot) {
      status = Complet
  } else {
      status = ATerminer
  }
  state[slot] = Closed
```

### R2.5 DSA analysis

| Opération | Complexité | Mémoire |
|---|---|---|
| Include host | O(1) | 1 slot |
| Open/close baseline | O(1) | 0 |
| Record control | O(1) amorti (Vec) | 1 record |
| Aggregate coverage | O(64 × 26) = O(1) borné | 0 |
| Host iteration | O(included_count) | 0 |
| Report host list | O(included_count) | 0 |

Le SoA existant reste la structure chaude. Le Vec plat + plages évite 64 allocations
de Vec et garde l’ordre déterministe. Les structures froides ne sont jamais touchées
dans la boucle de collecte.

### R2.6 Impacts de contrat

- **`ControlRecord`** : déjà porteur de `asset_id` ; la plage par slot suffit.
- **`ActionRecord`** : ajouter `host_asset_id: Option<[u8; 16]>` pour attribuer une
  décision à un poste (R4/R5). Champ `serde(default)` pour compatibilité.
- **`ReportFinding`** : ajouter `host_asset_id: Option<[u8; 16]>` ou `host_slot`
  pour le rapport multi-postes.
- **`ReportCandidate`** : `host_included` existe ; les constats doivent porter le poste.
- **H26** : une déclaration par poste, avant clôture de sa baseline.
- **Update check** : un résultat H04-A par poste.
- **Snapshot** : schéma v5, migration v4→v5 ; les champs actuels `host_slot`,
  `h26_declaration`, `records` restent lisibles.
- **R4 / risque** : `ActionKind::AcceptationDeRisque` est aujourd’hui réservé au
  dirigeant (`RiskAcceptanceDirectorOnly`). D12 autorise auditeur **ou** dirigeant ;
  il faut modifier cette garde, exiger une justification et faire valider les réserves
  par le dirigeant au rapport. **Revue Security obligatoire.**

### R2.7 Rejected alternatives

| Alternative | Rejet | Prix |
|---|---|---|
| `HashMap<AssetId, HostSession>` | Ordre non déterministe, allocations, sérialisation instable |— |
| `Vec<Vec<ControlRecord>>` par poste | 64 allocations, fragmentation | Mémoire et cache |
| Dupliquer `HostCoverageSoA` par poste | 64 × 2 752 octets inutiles | Mémoire |
| Garder `records` sans plage | Filtrage O(n) par poste | CPU rapport |
| Ajouter le poste uniquement dans le rapport | Décisions non attribuables, perte de traçabilité | Audit |
| Garder `AcceptationDeRisque` dirigeant seul | Contredit D12 | Produit |

### R2.8 Restore boundary (R2-2)

Le registre doit être reconstructible depuis le snapshot sans rejouer les transitions
publiques :

- `restore_session(record, state, span, records_len)` vérifie `slot == sessions.len()`,
  `slot < 64`, `len <= 26`, `start + len <= records_len`, cohérence `Closed`/`closed_at`.
- `restore_active(slot)` vérifie qu’un seul slot `BaselineOpen` correspond à `active`.
- `validate_lockstep(coverage)` est déjà livré en R2-1 ; R2-2 le réutilise après restauration.
- Le snapshot v4→v5 doit valider `HostSoaDto::into_state` : `included_count <= 64`,
  `sessions.len()`, spans et unicité du host actif.

### R2.9 Risks

- Migration de snapshot : perte de baseline si mal ordonnée ; deux points de crash à tester.
- Retrait de clé pendant une baseline : arrêt sûr, reprise sans rejeu.
- Contamination croisée : vérifier `asset_id` + slot à chaque écriture.
- H26/update check par poste : ne pas réutiliser la valeur du poste précédent.
- Risque sécurité : élargir `AcceptationDeRisque` à l’auditeur ; revue Security et
  validation dirigeant obligatoires.
- Rapport : constats/actions sans poste seraient inexploitables ; le champ d’attribution
  doit être ajouté avant R5.

## R3 — Parc, pièces et carte (2 décembre 2026)

Status: **Validated** (extension R3 ; le design §1–§R2 reste `Validated`).
Source: `docs/CONTEXT.md` §9, `docs/ALIGNMENT-V3/R3-PARC.md`.

### R3.1 Data flow

```text
D03 scope + R19 observations
        │
        ▼
Room registry (≤ 64, cold AoS)
        │
        ▼
ParcDevice (≤ 256, cold AoS)
  ├─ declared / observed
  ├─ confirm / rename / move / exclude
  └─ asset_id when confirmed as a host
        │
        ▼
Map projection (rooms + devices + differences)
```

### R3.2 DOD layout

- Cold `Vec<Room>` and `Vec<ParcDevice>` : le parc est consulté et modifié par action
  utilisateur, jamais dans la boucle de collecte. AoS justifié.
- Index `room_id`/`device_id` monotones, pas de `HashMap` : ordre déterministe et
  sérialisation stable.
- Bornes fixes : 64 pièces, 256 appareils.
- `ParcDevice.state` et `source` sur un octet ; `asset_id`, `ipv4`, `mac` optionnels.

### R3.3 Candidate structures

```text
struct Room { id: u16, name: String, order: u16 }
enum ParcSource { Declared=1, Observed=2, Confirmed=3 }
enum ParcDeviceState { Declared=0, Observed=1, Confirmed=2, ToIdentify=3, ToQualify=4, Excluded=5 }
struct ParcDevice {
  id: u32, room_id: u16, label: String,
  asset_id: Option<[u8;16]>, ipv4: Option<[u8;4]>, mac: Option<[u8;6]>,
  serial: Option<String>, source: ParcSource, state: ParcDeviceState,
  observed_at_utc_s: Option<u64>, exclusion_reason: Option<String>,
}
struct Parc { rooms: Vec<Room>, devices: Vec<ParcDevice>, next_room: u16, next_device: u32 }
```

### R3.4 Pseudocode

```text
add_room(name) -> Err if name invalid or 64 rooms; id = next_room; push
add_declared_device(room_id, label, ipv4?, mac?, serial?) -> state=Declared
add_observed_device(room_id, label, ipv4?, mac?, observed_at) -> state=Observed
confirm_device(device_id, asset_id?) -> state=Confirmed, source=Confirmed
move_device(device_id, room_id) -> Err if room unknown
rename_device(device_id, label) -> Err if label invalid
exclude_device(device_id, reason) -> Err if reason empty; state=Excluded
```

### R3.5 DSA

| Opération | Complexité | Mémoire |
|---|---|---|
| Add room/device | O(1) amorti | 1 élément |
| Find by id | O(n) borné 256 | 0 |
| Move/rename/confirm | O(n) borné 256 | 0 |
| Map projection | O(rooms + devices) | 0 |

Les bornes rendent la recherche linéaire négligeable. Un index HashMap serait plus
complexe et non déterministe à la sérialisation.

### R3.6 Rejected alternatives

- `HashMap<u16, Room>` : ordre non déterministe, allocations.
- Suppression physique d'un appareil : perte de l'historique d'exclusion.
- Inclusion automatique d'une observation : viole le périmètre déclaratif.
- Identité basée sur la seule MAC : une MAC est une interface, pas un PC.

### R3.7 Risks

- Rapprochement MAC/nom/série : à traiter en R3-4, pas en R3-1.
- Migration snapshot v6 : R3-2.
- Carte et glisser-déposer : R3-3.
- Ne jamais confondre appareil confirmé et poste audité R2.

## Extension V25 — retour partenaire du 15 décembre 2026

- `Ipv4Cidr::parse` impose une notation canonique ; `Ipv4Cidr::is_private_or_link_local` vérifie la couverture complète de la plage (RFC1918 ou `169.254/16`). D03 valide la liste avant toute mutation.
- `UiEventDto` doit rester en bijection avec les `type` de `UiEventDto` TypeScript ; un test de parité lit `src-ui/src/types.ts`.
- `ReportFinding` encode les contrôles réseau avec `control_code = 201 + index` (`R01..R24`) ; `FindingDto.family` distingue `HOST` et `NETWORK`.
- Snapshot v13 : `ParcDeviceDto.device_type` (défaut 0 = `UNKNOWN`), `network_findings` et `network_discovery_done` persistés avec valeurs par défaut compatibles v12.
- `ActionRecord` ajoute `manual_declared_at_utc_s` et `manual_verified_at_utc_s` ; le recontrôle manuel vérifie les constats couverts et non défavorables avant `MANUAL_VERIFIED_DISTINCT`.
- `KEY_PASSPHRASE` est un motif `SECRET_UI` dédié routé vers `submit_key_passphrase`, jamais vers `submit_secret_ui`.
- `pause_safe`/`resume_safe` : état persisté `safe_paused`, jeton d'exécution annulé pendant la pause, toute autre mutation refusée avec `MISSION_SAFE_PAUSED`.
