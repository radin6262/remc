//! Export an instance as a Modrinth modpack (.mrpack).
//! Files are matched to Modrinth by their SHA1 hash. Files in the index use
//! Modrinth download URLs. Files that are not on Modrinth can be bundled in
//! `overrides/`.

use std::collections::{BTreeMap, HashMap};
use std::fs::{self, File};
use std::io::{Read, Write};
use std::path::Path;

use serde::{Deserialize, Serialize};
use sha1::{Digest, Sha1};
use sha2::Sha512;

use crate::http;
use crate::instances::{Instance, LoaderKind};
use crate::modrinth;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExportTarget {
    /// File goes into `modrinth.index.json` with a Modrinth download URL.
    Index,
    /// File is copied into `overrides/` in the pack zip.
    Override,
    /// File is not exported.
    Skip,
}

#[derive(Clone, Debug)]
pub struct ExportEntry {
    /// Path inside the instance, with `/` separators, for example `mods/foo.jar`.
    pub rel_path: String,
    pub filename: String,
    pub size: u64,
    pub sha1: String,
    pub sha512: String,
    /// True when Modrinth knows this exact file hash.
    pub found: bool,
    pub download_url: String,
    pub project_id: String,
    pub target: ExportTarget,
}

fn hash_file(path: &Path) -> Result<(String, String, u64), String> {
    let mut file = File::open(path).map_err(|e| format!("Cannot open {}: {e}", path.display()))?;
    let mut h1 = Sha1::new();
    let mut h512 = Sha512::new();
    let mut buf = [0u8; 65536];
    let mut size = 0u64;
    loop {
        let n = file
            .read(&mut buf)
            .map_err(|e| format!("Cannot read {}: {e}", path.display()))?;
        if n == 0 {
            break;
        }
        Digest::update(&mut h1, &buf[..n]);
        Digest::update(&mut h512, &buf[..n]);
        size += n as u64;
    }
    let hex = |bytes: Vec<u8>| -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() };
    Ok((hex(h1.finalize().to_vec()), hex(h512.finalize().to_vec()), size))
}

/// Hash local files that an export can include: mods, resource packs and
/// shader packs. Hidden files and folders are skipped.
pub fn scan_files(inst: &Instance) -> Vec<ExportEntry> {
    let game = inst.minecraft_dir();
    let mut entries: Vec<ExportEntry> = Vec::new();
    for folder in ["mods", "resourcepacks", "shaderpacks"] {
        let Ok(rd) = fs::read_dir(game.join(folder)) else {
            continue;
        };
        for e in rd.flatten() {
            let name = e.file_name().to_string_lossy().to_string();
            if name.starts_with('.') {
                continue;
            }
            let path = e.path();
            let ok = fs::metadata(&path).map(|m| m.is_file()).unwrap_or(false);
            if !ok {
                continue;
            }
            let Ok((sha1, sha512, size)) = hash_file(&path) else {
                continue;
            };
            entries.push(ExportEntry {
                rel_path: format!("{folder}/{name}"),
                filename: name,
                size,
                sha1,
                sha512,
                found: false,
                download_url: String::new(),
                project_id: String::new(),
                target: ExportTarget::Skip,
            });
        }
    }
    entries.sort_by(|a, b| a.rel_path.to_lowercase().cmp(&b.rel_path.to_lowercase()));
    entries
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LookupFile {
    #[serde(default)]
    url: String,
    #[serde(default)]
    hashes: HashMap<String, String>,
    #[serde(default)]
    primary: bool,
}

#[derive(Clone, Debug, Default, Deserialize)]
struct LookupVersion {
    #[serde(default)]
    project_id: String,
    #[serde(default)]
    files: Vec<LookupFile>,
}

/// Hash the instance files and look up each SHA1 on Modrinth.
/// Files found on Modrinth start in the index. Files not found are flagged
/// and start as skipped; the user can bundle them in overrides.
pub fn scan_and_lookup(inst: &Instance) -> Result<Vec<ExportEntry>, String> {
    let mut entries = scan_files(inst);
    if entries.is_empty() {
        return Ok(entries);
    }
    let client = http::client()?;
    let hashes: Vec<&str> = entries.iter().map(|e| e.sha1.as_str()).collect();
    let body = serde_json::json!({ "hashes": hashes, "algorithm": "sha1" });
    let resp = client
        .post(format!("{}/version_files", modrinth::API))
        .json(&body)
        .send()
        .map_err(|e| format!("Modrinth lookup failed: {e}"))?;
    if !resp.status().is_success() {
        return Err(format!("Modrinth lookup failed: HTTP {}", resp.status()));
    }
    let map: HashMap<String, LookupVersion> = resp
        .json()
        .map_err(|e| format!("Bad Modrinth lookup response: {e}"))?;
    for e in entries.iter_mut() {
        let Some(v) = map.get(&e.sha1) else {
            continue;
        };
        let exact = v
            .files
            .iter()
            .find(|f| f.hashes.get("sha1").map(|h| h.eq_ignore_ascii_case(&e.sha1)).unwrap_or(false));
        let file = exact
            .or_else(|| v.files.iter().find(|f| f.primary))
            .or_else(|| v.files.first());
        if let Some(f) = file {
            if !f.url.is_empty() {
                e.found = true;
                e.download_url = f.url.clone();
                e.project_id = v.project_id.clone();
                e.target = ExportTarget::Index;
            }
        }
    }
    Ok(entries)
}

#[derive(Serialize)]
struct IndexEnv {
    client: String,
    server: String,
}

#[derive(Serialize)]
struct IndexFile {
    path: String,
    hashes: BTreeMap<String, String>,
    env: IndexEnv,
    downloads: Vec<String>,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct PackIndexOut {
    format_version: u32,
    game: String,
    version_id: String,
    name: String,
    files: Vec<IndexFile>,
    dependencies: BTreeMap<String, String>,
}

/// Write the `.mrpack` zip to `out`.
pub fn write_mrpack(
    inst: &Instance,
    name: &str,
    version_id: &str,
    entries: &[ExportEntry],
    out: &Path,
) -> Result<(), String> {
    if inst.mc_version.is_empty() {
        return Err("The instance has no Minecraft version.".to_string());
    }
    let mut deps: BTreeMap<String, String> = BTreeMap::new();
    deps.insert("minecraft".to_string(), inst.mc_version.clone());
    match inst.loader() {
        LoaderKind::Vanilla => {}
        LoaderKind::Fabric => {
            deps.insert("fabric-loader".to_string(), inst.fabric_loader.clone());
        }
        LoaderKind::Quilt => {
            deps.insert("quilt-loader".to_string(), inst.quilt_loader.clone());
        }
        LoaderKind::Horizon => {}
        LoaderKind::NeoForge => {
            deps.insert("neoforge".to_string(), inst.neoforge_version.clone());
        }
    }

    let game = inst.minecraft_dir();
    let mut index_files: Vec<IndexFile> = Vec::new();
    let mut override_paths: Vec<&ExportEntry> = Vec::new();
    for e in entries {
        match e.target {
            ExportTarget::Skip => {}
            ExportTarget::Index => {
                if !e.found || e.download_url.is_empty() {
                    return Err(format!(
                        "{} is not on Modrinth. Bundle it in overrides or skip it.",
                        e.rel_path
                    ));
                }
                let mut hashes = BTreeMap::new();
                hashes.insert("sha1".to_string(), e.sha1.clone());
                hashes.insert("sha512".to_string(), e.sha512.clone());
                index_files.push(IndexFile {
                    path: e.rel_path.clone(),
                    hashes,
                    env: IndexEnv {
                        client: "required".to_string(),
                        server: "required".to_string(),
                    },
                    downloads: vec![e.download_url.clone()],
                });
            }
            ExportTarget::Override => {
                if !game.join(&e.rel_path).is_file() {
                    return Err(format!("{} is missing from the instance.", e.rel_path));
                }
                override_paths.push(e);
            }
        }
    }

    let index = PackIndexOut {
        format_version: 1,
        game: "minecraft".to_string(),
        version_id: version_id.to_string(),
        name: name.to_string(),
        files: index_files,
        dependencies: deps,
    };
    let json = serde_json::to_vec_pretty(&index).map_err(|e| e.to_string())?;

    if let Some(p) = out.parent() {
        if !p.as_os_str().is_empty() {
            fs::create_dir_all(p).map_err(|e| format!("Cannot create {}: {e}", p.display()))?;
        }
    }
    let file = File::create(out).map_err(|e| format!("Cannot write {}: {e}", out.display()))?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);
    zip.start_file("modrinth.index.json", options)
        .map_err(|e| format!("Cannot write pack index: {e}"))?;
    zip.write_all(&json)
        .map_err(|e| format!("Cannot write pack index: {e}"))?;

    for e in override_paths {
        let data = fs::read(game.join(&e.rel_path))
            .map_err(|err| format!("Cannot read {}: {err}", e.rel_path))?;
        let zip_path = format!("overrides/{}", e.rel_path);
        zip.start_file(zip_path.clone(), options)
            .map_err(|err| format!("Cannot add {zip_path} to the pack: {err}"))?;
        zip.write_all(&data)
            .map_err(|err| format!("Cannot write {zip_path}: {err}"))?;
    }
    zip.finish()
        .map_err(|e| format!("Cannot finish the pack: {e}"))?;
    Ok(())
}

/// Turn a name into a safe file name for the export path.
pub fn safe_name(name: &str) -> String {
    let s: String = name
        .chars()
        .map(|c| {
            if c.is_control() || "<>:\"/\\|?*".contains(c) {
                '_'
            } else {
                c
            }
        })
        .collect();
    let s = s.trim().trim_end_matches('.').to_string();
    if s.is_empty() {
        "modpack".to_string()
    } else {
        s
    }
}
