//! Same-length rebrand patch for downloaded mod jars.
//!
//! Upstream mods (PolyPlus, Polydium, OneConfig, Hotwire, …) hard-code
//! "OneClient" branding: the game window title, the loading splash, and
//! first-run setup wizards. Those jars are hash-pinned by the bundle
//! catalogs, so the patch runs on the *instance copies* after
//! materialization — the package cache stays pristine and repair keeps
//! verifying against the catalog. The replacements are same-length
//! (`OneClient`/`ONECLIENT`/`oneclient` are all 9 bytes), so class
//! constant pools and internal name references stay consistent; the one
//! `…/OneClientWindowTitle.class` entry is renamed to match. Logo PNG
//! entries are swapped for the dove mark. Idempotent via a per-mods-dir
//! hash manifest; failures warn and never block a launch.

use std::collections::BTreeMap;
use std::path::Path;

use sha2::{Digest, Sha256};
use tokio::io::AsyncReadExt;
use twoclient_io::ZipEntryData;

const DOVE_PNG: &[u8] = include_bytes!("../../assets/dove-256.png");

const REPLACEMENTS: [(&[u8], &[u8]); 3] = [
    (b"OneClient", b"TwoClient"),
    (b"ONECLIENT", b"TWOCLIENT"),
    (b"oneclient", b"twoclient"),
];

const LOGO_ENTRIES: [&str; 2] = ["icon.png", "oneconfig-icon.png"];
const MANIFEST_NAME: &str = ".twoclient-brand-patch.json";
const MAX_NEST_DEPTH: u32 = 3;

fn replace_all(data: &mut [u8], from: &[u8], to: &[u8]) -> bool {
    debug_assert_eq!(from.len(), to.len());
    let mut changed = false;
    if from.is_empty() || data.len() < from.len() {
        return false;
    }
    for i in 0..=data.len() - from.len() {
        if &data[i..i + from.len()] == from {
            data[i..i + from.len()].copy_from_slice(to);
            changed = true;
        }
    }
    changed
}

fn patch_text(data: &mut Vec<u8>) -> bool {
    let mut changed = false;
    for (from, to) in REPLACEMENTS {
        changed |= replace_all(data, from, to);
    }
    changed
}

fn patched_name(name: &str) -> String {
    name.replace("OneClient", "TwoClient")
        .replace("ONECLIENT", "TWOCLIENT")
        .replace("oneclient", "twoclient")
}

async fn patch_entries(
    entries: Vec<ZipEntryData>,
    depth: u32,
) -> (Vec<ZipEntryData>, bool) {
    let mut changed = false;
    let mut out = Vec::with_capacity(entries.len());
    for mut entry in entries {
        let new_name = patched_name(&entry.name);
        if new_name != entry.name {
            changed = true;
        }
        let file_name = entry.name.rsplit('/').next().unwrap_or(&entry.name);
        if LOGO_ENTRIES.contains(&file_name) {
            if entry.data != DOVE_PNG {
                entry.data = DOVE_PNG.to_vec();
                changed = true;
            }
        } else if entry.name.ends_with(".jar") && depth < MAX_NEST_DEPTH {
            if let Ok(inner) = twoclient_io::read_all_zip_entries_bytes(entry.data.clone()).await
            {
                let (patched, inner_changed) =
                    Box::pin(patch_entries(inner, depth + 1)).await;
                if inner_changed
                    && let Ok(bytes) = twoclient_io::write_zip_entries_bytes(&patched).await
                {
                    entry.data = bytes;
                    changed = true;
                }
            }
        } else if patch_text(&mut entry.data) {
            changed = true;
        }
        entry.name = new_name;
        out.push(entry);
    }
    (out, changed)
}

/// Patch one jar's bytes; `None` when nothing needed changing.
/// Test-only entry point: production patching goes through `patch_mod_jars`.
#[cfg(test)]
pub async fn patch_zip_bytes(data: Vec<u8>) -> Option<Vec<u8>> {
    let entries = twoclient_io::read_all_zip_entries_bytes(data).await.ok()?;
    let (patched, changed) = patch_entries(entries, 0).await;
    if !changed {
        return None;
    }
    twoclient_io::write_zip_entries_bytes(&patched).await.ok()
}

async fn sha256_file(path: &Path) -> std::io::Result<String> {
    let mut file = tokio::fs::File::open(path).await?;
    let mut hasher = Sha256::new();
    let mut buf = vec![0u8; 64 * 1024];
    loop {
        let n = file.read(&mut buf).await?;
        if n == 0 {
            break;
        }
        hasher.update(&buf[..n]);
    }
    Ok(hasher
        .finalize()
        .iter()
        .map(|b| format!("{b:02x}"))
        .collect())
}

/// Patch every jar sitting directly in `mods_dir`. Returns how many jars
/// were rewritten. Hash-manifest skips already-patched/unbranded jars so
/// repeat launches only pay one streaming hash per jar.
pub async fn patch_mod_jars(mods_dir: &Path) -> usize {
    let manifest_path = mods_dir.join(MANIFEST_NAME);
    let mut manifest: BTreeMap<String, String> =
        match tokio::fs::read_to_string(&manifest_path).await {
            Ok(raw) => serde_json::from_str(&raw).unwrap_or_default(),
            Err(_) => BTreeMap::new(),
        };
    let mut dirty = false;
    let mut patched_count = 0usize;

    let Ok(mut rd) = tokio::fs::read_dir(mods_dir).await else {
        return 0;
    };
    let mut jars = Vec::new();
    while let Ok(Some(entry)) = rd.next_entry().await {
        let path = entry.path();
        if path.extension().is_some_and(|ext| ext == "jar") {
            jars.push(path);
        }
    }
    jars.sort();

    for path in jars {
        let Some(file_name) = path.file_name().and_then(|n| n.to_str()).map(str::to_owned)
        else {
            continue;
        };
        let Ok(hash) = sha256_file(&path).await else {
            continue;
        };
        if manifest.get(&file_name) == Some(&hash) {
            continue;
        }
        let entries = match twoclient_io::read_all_zip_entries(&path).await {
            Ok(entries) => entries,
            Err(err) => {
                tracing::warn!(jar = %file_name, error = %err, "brand patch: could not read jar, skipping");
                continue;
            }
        };
        let (new_entries, changed) = patch_entries(entries, 0).await;
        if !changed {
            manifest.insert(file_name, hash);
            dirty = true;
            continue;
        }
        let tmp = mods_dir.join(format!(".brand-patch-{}.tmp", std::process::id()));
        if let Err(err) = twoclient_io::write_all_zip_entries(&tmp, &new_entries).await {
            tracing::warn!(jar = %file_name, error = %err, "brand patch: could not write patched jar, skipping");
            let _ = tokio::fs::remove_file(&tmp).await;
            continue;
        }
        // Rename over the instance copy: replaces only this directory
        // entry, so a hardlinked cache file keeps the pristine inode.
        if let Err(err) = tokio::fs::rename(&tmp, &path).await {
            tracing::warn!(jar = %file_name, error = %err, "brand patch: could not replace jar, skipping");
            let _ = tokio::fs::remove_file(&tmp).await;
            continue;
        }
        if let Ok(new_hash) = sha256_file(&path).await {
            manifest.insert(file_name, new_hash);
            dirty = true;
            patched_count += 1;
        }
    }

    if dirty
        && let Ok(json) = serde_json::to_vec_pretty(&manifest)
        && let Err(err) = twoclient_io::write_atomic(&manifest_path, json).await
    {
        tracing::warn!(error = %err, "brand patch: could not save manifest");
    }
    patched_count
}

#[cfg(test)]
mod tests {
    use async_zip::Compression;
    use async_tempfile::TempDir;

    use super::*;

    fn entry(name: &str, data: &[u8]) -> ZipEntryData {
        ZipEntryData {
            name: name.to_string(),
            data: data.to_vec(),
            compression: Compression::Deflate,
        }
    }

    async fn make_jar(path: &Path, entries: &[ZipEntryData]) {
        twoclient_io::write_all_zip_entries(path, entries)
            .await
            .unwrap();
    }

    #[test]
    fn text_replacement_is_same_length_and_complete() {
        let mut data = b"OneClient - Minecraft  ONECLIENT oneclient OneClient".to_vec();
        assert!(patch_text(&mut data));
        assert_eq!(data, b"TwoClient - Minecraft  TWOCLIENT twoclient TwoClient");
        assert!(!patch_text(&mut data), "idempotent");
    }

    #[tokio::test]
    async fn patches_titles_names_nested_jars_and_logo() {
        let dir = TempDir::new().await.unwrap();
        let mods = dir.dir_path().to_path_buf();
        let inner = twoclient_io::write_zip_entries_bytes(&[entry(
            "Inner.class",
            b"OneClient inner",
        )])
        .await
        .unwrap();
        let jar = mods.join("polyplus-test.jar");
        make_jar(
            &jar,
            &[
                entry(
                    "org/polyfrost/polyplus/client/OneClientWindowTitle.class",
                    b"OneClient - Minecraft",
                ),
                entry("assets/polyplus/lang/en_us.json", b"{\"t\":\"OneClient\"}"),
                entry("icon.png", b"old-star-png-bytes"),
                entry("META-INF/jars/inner.jar", &inner),
                entry("untouched.txt", b"hello"),
            ],
        )
        .await;

        assert_eq!(patch_mod_jars(&mods).await, 1);
        // Second run: manifest skip, nothing rewritten.
        assert_eq!(patch_mod_jars(&mods).await, 0);

        let entries = twoclient_io::read_all_zip_entries(&jar).await.unwrap();
        let by_name: std::collections::HashMap<&str, &[u8]> = entries
            .iter()
            .map(|e| (e.name.as_str(), e.data.as_slice()))
            .collect();
        assert!(
            by_name.contains_key("org/polyfrost/polyplus/client/TwoClientWindowTitle.class"),
            "class entry renamed: {:?}",
            by_name.keys().collect::<Vec<_>>()
        );
        assert_eq!(
            by_name["org/polyfrost/polyplus/client/TwoClientWindowTitle.class"],
            b"TwoClient - Minecraft"
        );
        assert_eq!(
            by_name["assets/polyplus/lang/en_us.json"],
            b"{\"t\":\"TwoClient\"}"
        );
        assert_eq!(by_name["icon.png"], DOVE_PNG);
        assert_eq!(by_name["untouched.txt"], b"hello");

        let inner_entries =
            twoclient_io::read_all_zip_entries_bytes(by_name["META-INF/jars/inner.jar"].to_vec())
                .await
                .unwrap();
        assert_eq!(inner_entries[0].data, b"TwoClient inner");
        assert!(
            mods.join(MANIFEST_NAME).exists(),
            "manifest persisted for the skip fast-path"
        );
    }

    #[tokio::test]
    async fn unbranded_jars_are_left_alone_but_manifested() {
        let dir = TempDir::new().await.unwrap();
        let mods = dir.dir_path().to_path_buf();
        let jar = mods.join("clean.jar");
        make_jar(&jar, &[entry("a.txt", b"nothing to rename")]).await;
        let before = tokio::fs::read(&jar).await.unwrap();

        assert_eq!(patch_mod_jars(&mods).await, 0);
        assert_eq!(tokio::fs::read(&jar).await.unwrap(), before);
    }
}
