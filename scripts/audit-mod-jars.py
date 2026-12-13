#!/usr/bin/env python3
"""Static audit of every jar in a Minecraft mods folder.

Reads (never executes): fabric.mod.json metadata, entry inventory,
nested jars, native libraries, branding-string occurrences, URL domains,
and suspicious API strings in class/config text. Cross-checks SHA-1
against the captured upstream bundle manifests when present.

Usage: python scripts/audit-mod-jars.py <mods_dir> <out.json>
"""
import collections
import hashlib
import json
import pathlib
import re
import sys
import zipfile

SCAN_EXTS = {".class", ".json", ".properties", ".txt", ".toml", ".cfg", ".ini", ".yml", ".yaml", ".xml", ".lang", ".mixins.json"}
BRANDINGS = [b"OneClient", b"ONECLIENT", b"oneclient", b"Polyfrost", b"polyfrost"]
SUSPICIOUS = [b"Runtime.exec", b"ProcessBuilder", b"URLClassLoader", b"System.load", b"java.lang.reflect", b"defineClass"]
NATIVE_EXTS = {".dll", ".so", ".dylib", ".jnilib"}
URL_RE = re.compile(rb"https?://([A-Za-z0-9.-]+)")


def sha1_of(path: pathlib.Path) -> str:
    h = hashlib.sha1()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def sha256_of(path: pathlib.Path) -> str:
    h = hashlib.sha256()
    with path.open("rb") as f:
        for chunk in iter(lambda: f.read(1 << 20), b""):
            h.update(chunk)
    return h.hexdigest()


def bundle_hashes() -> dict[str, str]:
    manifest_file = pathlib.Path("docs/audit/snapshots/bundle-manifests.json")
    out = {}
    if not manifest_file.exists():
        return out
    data = json.loads(manifest_file.read_text(encoding="utf-8"))
    for bundle in data:
        for f in bundle.get("manifest", {}).get("files", []):
            name = f.get("path", "").rsplit("/", 1)[-1]
            sha1 = (f.get("hashes") or {}).get("sha1")
            if name and sha1:
                out[name] = sha1
    return out


def audit_jar(path: pathlib.Path, expected_sha1: dict[str, str]) -> dict:
    info = {
        "file": path.name,
        "bytes": path.stat().st_size,
        "sha256": sha256_of(path),
        "sha1": sha1_of(path),
        "expected_sha1": expected_sha1.get(path.name),
        "fabric": None,
        "entries": 0,
        "classes": 0,
        "nested_jars": [],
        "native_entries": [],
        "branding": {},
        "suspicious": {},
        "domains": {},
    }
    try:
        z = zipfile.ZipFile(path)
    except Exception as e:  # noqa: BLE001
        info["error"] = f"bad zip: {e}"
        return info
    names = z.namelist()
    info["entries"] = len(names)
    info["classes"] = sum(1 for n in names if n.endswith(".class"))
    info["nested_jars"] = [n for n in names if n.lower().endswith(".jar")]
    info["native_entries"] = [n for n in names if pathlib.PurePosixPath(n).suffix in NATIVE_EXTS]
    if "fabric.mod.json" in names:
        try:
            info["fabric"] = json.loads(z.read("fabric.mod.json").decode("utf-8", "replace"))
        except Exception as e:  # noqa: BLE001
            info["fabric_error"] = str(e)
    branding = collections.Counter()
    suspicious = collections.Counter()
    domains = collections.Counter()
    for name in names:
        if name.endswith("/"):
            continue
        if pathlib.PurePosixPath(name).suffix not in SCAN_EXTS and not name.endswith(".mixins.json"):
            continue
        try:
            data = z.read(name)
        except Exception:  # noqa: BLE001
            continue
        for needle in BRANDINGS:
            c = data.count(needle)
            if c:
                branding[needle.decode()] += c
        for needle in SUSPICIOUS:
            c = data.count(needle)
            if c:
                suspicious[needle.decode()] += c
        for m in URL_RE.finditer(data):
            domains[m.group(1).decode("ascii", "replace").lower()] += 1
    info["branding"] = dict(branding)
    info["suspicious"] = dict(suspicious)
    info["domains"] = dict(domains.most_common(12))
    fab = info.get("fabric") or {}
    keep = {}
    for k in ("id", "version", "name", "description", "license", "environment"):
        if k in fab:
            keep[k] = fab[k]
    if "depends" in fab:
        keep["depends"] = fab["depends"]
    if "entrypoints" in fab:
        keep["entrypoints"] = sorted(fab["entrypoints"].keys())
    if "mixins" in fab:
        keep["mixins"] = len(fab["mixins"])
    if "authors" in fab:
        keep["authors"] = fab["authors"]
    info["fabric"] = keep or None
    return info


def main() -> int:
    mods_dir = pathlib.Path(sys.argv[1])
    out_path = pathlib.Path(sys.argv[2]) if len(sys.argv) > 2 else pathlib.Path("mod-jars-audit.json")
    expected = bundle_hashes()
    jars = sorted(mods_dir.glob("*.jar"))
    results = []
    for i, jar in enumerate(jars, 1):
        results.append(audit_jar(jar, expected))
        if i % 25 == 0:
            print(f"...{i}/{len(jars)}", flush=True)
    out_path.write_text(json.dumps(results, indent=1), encoding="utf-8")
    print(f"wrote {out_path} ({len(results)} jars)")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
