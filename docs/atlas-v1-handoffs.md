# ares Atlas v1 release handoffs

## Target ares-operator 0.6.1 [patch]

- [x] [patch] #148 Verify exact sizes and release addresses for operator
  storage and the residual incidence counts under a System allocator.
- [ ] [patch] Validate a single published provider across Athena and Leto.

Atlas audited [`16970dc4`](https://github.com/ryancinsight/ares/commit/16970dc4bf846fe7e867bb4a1e4bcacc2fe83984) on 2026-12-02. Default [`16970dc4`](https://github.com/ryancinsight/ares/commit/16970dc4bf846fe7e867bb4a1e4bcacc2fe83984) matched the audited gitlink. Start with **0.3.x → 0.4.x** and choose exact package candidate numbers through the local release plan.

[Atlas provider and consumer contracts](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/README.md#provider-changes-and-consumer-acceptance) · [Atlas patch sprint checklist](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md) · [Full crate dependency inventory](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/dependencies.tsv)

## Dependency backlog

- Incoming gates **F02, F07, F14, F15**. Inspect the actual dependency version, source and activated feature before changing a product path.
- Outgoing gates **F23**. Test Ares Solid and Operator independently. Qualify the complete Harmonia structural window and establish Coupling’s distribution and registry resolution before its release.

## Release checklist

- [ ] Select the next local patch or an existing artifact for evidence-only work. Record the source, resolved crate graph and acceptance target for assembly boundary, structural residual and coupling rollback.
- [ ] Close the required incoming gates for the selected crate and run the normal product path. Record native target/device, independent oracle and clean consumer evidence where required.
- [ ] Close the named outgoing handoffs. Record the reviewed artifact or Git revision, consumer lock, enabled feature and acceptance output. Repeat when a dependency or support claim changes.
- [ ] Close the next local minor gate with the compatible provider adoption and publish rehearsal where applicable. Record an individual row for each additional patch sprint and use the local release ledger for the package version.
- [ ] At beta freeze the supported crate, file, binding or application contracts. At RC rerun required consumer and platform paths against the exact release artifacts. Promote the stable line when its local and Atlas handoff exits pass.

## Atlas sprint checkpoints

Use these integration sprint numbers when recording cross-repo evidence. Add the actual local package version, exact revision and target in the same record. The member’s release ladder determines which local patch or minor carries each change.

| Atlas sprint | Deliverable or consumer proof |
| --- | --- |
| [v0.1.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v01x--establish-the-scope-exact-baseline-and-owners) | Check Atlas pin vs local release branch and record any source or manifest drift. |
| [v0.2.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v02x--freeze-the-first-provider-contracts) | Qualify Aequitas native dimension algebra and affine boundary conversions (F02). |
| [v0.3.2](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v03x--qualify-numerical-and-scientific-provider-increments) | Prove Athena LSQR/MINRES and rectangular operator contracts on the selected numerical cohort (F07). |
| [v0.3.6](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v03x--qualify-numerical-and-scientific-provider-increments) | Prove Proteus material ranges and Prometheus rate, conservation and integration laws (F14/F23). |
| [v0.5.0](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v05x--release-the-contracts-currently-holding-downstream-products) | Run a full Harmonia structural window with Ares and a CFDrs 2D restart/rollback replay (F15). |
| [v0.7.1](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v07x--qualify-cross-product-interoperability-and-distribution) | Dry-run the exact publishable package closure or rebuild the declared Git source from an external checkout. |
| [v0.9.3](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v09x--prepare-stable-candidates-and-the-graph-freeze) | Compare the supported public API and file compatibility against the local release baseline. |
| [v0.9.4](https://github.com/ryancinsight/atlas/blob/a126c0e81cb5838f98be61808035f0dcd23b8423/docs/coordination/v1-release/sprints.md#v09x--prepare-stable-candidates-and-the-graph-freeze) | Install the declared artifacts independently and retain consumer feature, version and source evidence. |

## Crates at the audited pin

| Package | Version | Publication setting | Local required dependencies |
| --- | --- | --- | --- |
| [`ares-coupling`](https://github.com/ryancinsight/ares/blob/16970dc4bf846fe7e867bb4a1e4bcacc2fe83984/crates/ares-coupling/Cargo.toml) | 0.3.1 | publish permitted by manifest | `ares-operator`, `ares-solid` |
| [`ares-operator`](https://github.com/ryancinsight/ares/blob/16970dc4bf846fe7e867bb4a1e4bcacc2fe83984/crates/ares-operator/Cargo.toml) | 0.3.1 | publish permitted by manifest | `ares-solid` |
| [`ares-solid`](https://github.com/ryancinsight/ares/blob/16970dc4bf846fe7e867bb4a1e4bcacc2fe83984/crates/ares/Cargo.toml) | 0.3.1 | publish permitted by manifest | — |
