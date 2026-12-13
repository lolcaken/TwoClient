# Release status and plan

## Current state: NOT releasable

- No Authenticode signing identity exists for TwoClient. CI artifacts are
  unsigned development builds.
- A first **unsigned draft** GitHub prerelease (`twoclient-0.1.0`, draft)
  carries a locally packaged NSIS installer + portable zip + checksums.
  Install/uninstall smoke-tested; still unsigned dev artifacts, not a
  production release. macOS/Linux installers are not produced (no such
  build hosts; formats deferred).
- No update channel exists: update checks are disabled unless both
  `TWOCLIENT_UPDATE_ENDPOINT` and `TWOCLIENT_UPDATE_PUBKEY` are set.
  Upstream OneLauncher endpoints/keys deliberately do not ship.
- Upstream publisher workflows (AUR/COPR/Flatpak/Crowdin/nightly/release)
  were removed from this fork. CI (`.github/workflows/ci.yml`) is
  read-only: fmt (report-only), clippy, tests, unsigned Windows build.

## Required before first release

1. GitHub release hosting under `lolcaken/TwoClient` (draft releases).
2. Code-signing certificate custody outside the repo (never commit keys).
   Sign `TwoClient.exe`, then the NSIS installer, then produce the updater
   signature over the final installer bytes.
3. `TWOCLIENT_UPDATE_ENDPOINT` (manifest URL) + `TWOCLIENT_UPDATE_PUBKEY`
   (minisign public key) configured for shipped builds.
4. CRT staging run (`distribution/windows/bundle-crt.py`) with the F14
   guard; verify installer on a clean Windows 10 VM and on the reference
   laptop, side-by-side with OneClient.
5. SHA-256 checksums for every artifact; source archive from the release
   commit; `CHANGELOG.md` entry finalized.
6. Target-hardware benchmark pass (`docs/BENCHMARKS.md`) before any
   performance claim ships in release notes.

## Artifact naming (planned)

| Artifact | Name |
| --- | --- |
| Executable | `TwoClient.exe` |
| Installer | `TwoClient-Setup.exe` |
| Portable archive | `TwoClient-Portable.zip` |

## Deferred upstream channels

AUR, COPR, Flatpak, Crowdin and the nix updater were upstream publication
machinery with inherited secrets/endpoints. They are removed, not dormant:
reintroducing any of them is a separate, reviewed change with its own
credentials (see F06/F13 in `docs/audit/FINDINGS.md`).
