# Audit evidence index

This directory preserves the initial planning evidence for Two Client. It is not a completed code/security audit or benchmark report.

- [`../TWOCLIENT-PLAN.md`](../TWOCLIENT-PLAN.md): proposed architecture, feature decisions, full-audit work packages and ordered implementation/release gates.
- [`../BENCHMARKS.md`](../BENCHMARKS.md): measurement protocol for the user's i5-8265U / UHD 620 / 8 GB laptop.
- [`FINDINGS.md`](FINDINGS.md): 15 initial source observations and candidate issues, with evidence and required validation.
- [`INVENTORY.csv`](INVENTORY.csv): all 1,097 tracked upstream files, area, size, SHA-256, initial evidence level, full-audit status and disposition fields. Sixty files have targeted initial source evidence, which may cover only selected sections. Every full-audit status remains pending.
- [`PROVENANCE.json`](PROVENANCE.json): pinned upstream revision, workspace count, snapshot hashes and collection limitations.
- [`snapshots/versions.json`](snapshots/versions.json): remote version catalog as retrieved during planning.
- [`snapshots/bundles-stable.json`](snapshots/bundles-stable.json): stable bundle catalog as retrieved during planning.
- [`snapshots/bundle-manifests.json`](snapshots/bundle-manifests.json): manifests read from all 30 catalog archives without extracting/executing mod JARs. Records expected/actual archive SHA-1 and archive size for each entry. All matched; this is consistency evidence, not a security verdict.
- [`snapshots/workspace-metadata.json`](snapshots/workspace-metadata.json): `cargo metadata --no-deps --format-version 1 --offline` output. Contains 17 local workspace packages and development-machine paths, not a resolved transitive dependency graph or distributable SBOM.

Update review/disposition/validation fields as the full audit proceeds. Keep initial evidence distinct from newly confirmed runtime results. Source changes belong in a separate development checkout; the `upstream` clone remains the planning baseline.
