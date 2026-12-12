#!/usr/bin/env python3
"""TwoClient rebrand: mechanical text replacement across the fork.

Excludes historical evidence (docs/audit snapshots/inventories), CHANGELOG,
ATTRIBUTION and LICENSE, which keep upstream names as history/legal record.
Residual occurrences after this script are classified in
docs/REBRANDING-AUDIT.md.

WARNING (learned in review): never blind-replace path segments on hosts
TwoClient does not control. The unchanged Polyfrost data host serves
`/oneclient/...` trees (bundles, versions, tos, translations, bad-mods
explanations, `/v1/oneclient/shares`); those segments were restored after
the first run. Extend SKIP lists below before re-running on new areas.
"""
import pathlib
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent

REPLACEMENTS = [
    ("ONECLIENT_", "TWOCLIENT_"),
    ("ONELAUNCHER_", "TWOCLIENT_"),
    ("oneclient_", "twoclient_"),
    ("OneClient", "TwoClient"),
    ("oneclient", "twoclient"),
    ("onelauncher", "twoclient"),
    ("OneLauncher", "TwoClient"),
    ("one_client", "twoclient"),
    ("one-client", "twoclient"),
    ("one_launcher", "twoclient"),
    ("one-launcher", "twoclient"),
    ("One Client", "TwoClient"),
    ("One Launcher", "TwoClient"),
    ("polyio", "twoclient_io"),
]

EXTENSIONS = {
    ".rs", ".toml", ".json", ".yml", ".yaml", ".md", ".py", ".sh", ".ps1",
    ".xml", ".nix", ".html", ".css", ".txt", ".sql",
}
ROOT_FILES = {
    "Cargo.toml", "Cargo.lock", "README.md", "CONTRIBUTING.md", "crowdin.yml",
    "knope.toml", "flake.nix", "flake.lock", ".editorconfig", ".gitignore",
    ".gitattributes", ".envrc",
}
SKIP_DIRS = {".git", "target", "node_modules"}
SKIP_PATHS = {
    "CHANGELOG.md", "ATTRIBUTION.md", "LICENSE", "scripts/rebrand.py",
}
SKIP_PREFIXES = ("docs/audit/", "docs/TWOCLIENT-PLAN.md", "docs/BENCHMARKS.md", "docs/FEATURE-PARITY.md", "docs/OPTIMIZATION-MODS.md")


def included(path: pathlib.Path) -> bool:
    rel = path.relative_to(ROOT).as_posix()
    if rel in SKIP_PATHS or rel.startswith(SKIP_PREFIXES):
        return False
    if any(part in SKIP_DIRS for part in path.relative_to(ROOT).parts):
        return False
    if path.parent == ROOT:
        return path.name in ROOT_FILES
    return path.suffix in EXTENSIONS


def main() -> int:
    total = 0
    changed_files = 0
    for path in sorted(ROOT.rglob("*")):
        if not path.is_file() or not included(path):
            continue
        try:
            text = path.read_bytes().decode("utf-8")
        except (UnicodeDecodeError, OSError):
            continue
        original = text
        for old, new in REPLACEMENTS:
            text = text.replace(old, new)
        if text != original:
            path.write_bytes(text.encode("utf-8"))
            changed_files += 1
            total += sum(original.count(old) for old, _ in REPLACEMENTS)
    print(f"changed_files={changed_files} approx_occurrences={total}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
