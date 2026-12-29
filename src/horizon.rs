//! Horizon (Minecraft rewritten in Rust) support.
//!
//! remc downloads the latest Horizon Nightly build, prepares its resources from
//! the Minecraft files of the matching version, and starts the game in offline
//! single-player mode under the selected account name.

use std::fs::{self, File};
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::sync::mpsc::Sender;

use serde::{Deserialize, Serialize};

use crate::app::Event;
use crate::http;
use crate::instances::Instance;
use crate::java;
use crate::mojang::{self, VersionJson};
use crate::paths::Dirs;

const REPO: &str = "horizon-rust/horizon";
const TAG: &str = "nightly";

#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct HorizonBuild {
    /// Release display name on GitHub, for example "Nightly 2026-12-29 · fbf1ec3".
    pub release: String,
    /// Version reported by `horizon-client --launch-api`.
    pub horizon: String,
    /// Minecraft version whose files Horizon prepares from.
    pub mc: String,
}

fn asset_name() -> &'static str {
    #[cfg(all(target_os = "windows", target_arch = "aarch64"))]
    {
        "horizon-windows-arm64.zip"
    }
    #[cfg(all(target_os = "windows", not(target_arch = "aarch64")))]
    {
        "horizon-windows-x64.zip"
    }
    #[cfg(all(target_os = "macos", target_arch = "aarch64"))]
    {
        "horizon-macos-arm64.zip"
    }
    #[cfg(all(target_os = "macos", not(target_arch = "aarch64")))]
    {
        "horizon-macos-x64.zip"
    }
    #[cfg(all(target_os = "linux", not(target_os = "macos")))]
    {
        "horizon-linux-x86_64.tar.gz"
    }
}

fn exe_name(base: &str) -> String {
    if cfg!(windows) {
        format!("{base}.exe")
    } else {
        base.to_string()
    }
}

pub fn data_dir(dirs: &Dirs) -> PathBuf {
    dirs.data.join("horizon")
}

pub fn build_dir(dirs: &Dirs) -> PathBuf {
    data_dir(dirs).join("build")
}

pub fn prepared_dir(dirs: &Dirs) -> PathBuf {
    data_dir(dirs).join("prepared")
}

pub fn client_exe(dirs: &Dirs) -> PathBuf {
    build_dir(dirs).join(exe_name("horizon-client"))
}

pub fn prepare_exe(dirs: &Dirs) -> PathBuf {
    build_dir(dirs).join(exe_name("horizon-prepare"))
}

fn info_path(dirs: &Dirs) -> PathBuf {
    data_dir(dirs).join("build.json")
}

pub fn load_info(dirs: &Dirs) -> Option<HorizonBuild> {
    let text = fs::read_to_string(info_path(dirs)).ok()?;
    serde_json::from_str(&text).ok()
}

fn save_info(dirs: &Dirs, info: &HorizonBuild) -> Result<(), String> {
    let text = serde_json::to_string_pretty(info).map_err(|e| e.to_string())?;
    fs::create_dir_all(data_dir(dirs)).map_err(|e| e.to_string())?;
    fs::write(info_path(dirs), text).map_err(|e| e.to_string())
}

pub fn is_installed(dirs: &Dirs) -> bool {
    client_exe(dirs).is_file()
        && prepared_dir(dirs).join("horizon-resources.json").is_file()
}

/// Download and prepare Horizon. Returns `(minecraft_version, horizon_version)`.
pub fn install(
    dirs: &Dirs,
    client: &reqwest::blocking::Client,
    tx: &Sender<Event>,
    key: &str,
    base: f32,
    span: f32,
    preferred_java: &str,
) -> Result<(String, String), String> {
    let p = |status: &str, f: f32| {
        mojang::progress(tx, key, status, base + span * f.clamp(0.0, 1.0));
    };

    p("Checking for Horizon updates", 0.0);
    let release_url = format!("https://api.github.com/repos/{REPO}/releases/tags/{TAG}");
    let rel_text = http::fetch_text(client, &release_url)
        .map_err(|e| format!("Cannot get the Horizon release: {e}"))?;
    let rel: serde_json::Value = serde_json::from_str(&rel_text)
        .map_err(|e| format!("Bad Horizon release data: {e}"))?;
    let release = rel["name"]
        .as_str()
        .unwrap_or("Nightly")
        .to_string();
    let asset_url = rel["assets"]
        .as_array()
        .and_then(|a| {
            a.iter()
                .find(|x| x["name"].as_str() == Some(asset_name()))
                .and_then(|x| x["browser_download_url"].as_str())
        })
        .map(str::to_owned)
        .ok_or_else(|| {
            format!(
                "The Horizon release has no {} build.",
                asset_name()
            )
        })?;

    let existing = load_info(dirs);
    let same_build = existing.as_ref().map(|i| i.release == release).unwrap_or(false);
    let build_ok = same_build
        && client_exe(dirs).is_file()
        && prepare_exe(dirs).is_file();

    if !build_ok {
        p("Downloading Horizon", 0.02);
        fs::create_dir_all(data_dir(dirs)).map_err(|e| e.to_string())?;
        let archive = data_dir(dirs).join("download.zip");
        let job = http::Job {
            url: asset_url,
            dest: archive.clone(),
            sha1: None,
        };
        http::download_one_progress(client, &job, &mut |done, total| {
            let f = total
                .filter(|t| *t > 0)
                .map(|t| done as f32 / t as f32)
                .unwrap_or(0.0);
            p(
                &format!("Downloading Horizon ({:.0} MB)", done as f32 / 1_048_576.0),
                0.02 + 0.38 * f,
            );
        })?;
        p("Unpacking Horizon", 0.42);
        if build_dir(dirs).exists() {
            let _ = fs::remove_dir_all(build_dir(dirs));
        }
        extract_archive(&archive, &build_dir(dirs))?;
        let _ = fs::remove_file(&archive);
        // Resources are made for one build. Make them again after an update.
        let _ = fs::remove_dir_all(prepared_dir(dirs));
    }

    let api_text = run_capture(&prepare_exe(dirs), &["--launch-api"])?;
    let api: serde_json::Value = serde_json::from_str(&api_text)
        .map_err(|e| format!("Bad horizon-prepare reply: {e}"))?;
    let mc = api["minecraft"]
        .as_str()
        .ok_or_else(|| "horizon-prepare did not name its Minecraft version.".to_string())?
        .to_string();
    let java_major = api["java_major"].as_u64().unwrap_or(25) as u32;
    let horizon_name = run_capture(&client_exe(dirs), &["--launch-api"])
        .ok()
        .and_then(|t| serde_json::from_str::<serde_json::Value>(&t).ok())
        .and_then(|v| v["horizon"].as_str().map(str::to_owned))
        .unwrap_or_else(|| release.clone());

    let resources_ok = prepared_dir(dirs)
        .join("horizon-resources.json")
        .is_file()
        && same_build
        && existing.as_ref().map(|i| i.mc == mc).unwrap_or(false);

    if !resources_ok {
        p(&format!("Downloading Minecraft {mc} files"), 0.45);
        let game_dir = data_dir(dirs).join("game");
        let _ = fs::create_dir_all(&game_dir);
        mojang::install_vanilla(
            dirs,
            client,
            &mc,
            &game_dir,
            tx,
            key,
            base + span * 0.45,
            span * 0.17,
        )
        .map_err(|e| format!("Minecraft {mc} download failed: {e}"))?;

        let server = ensure_server_jar(
            dirs,
            client,
            &mc,
            tx,
            key,
            base + span * 0.62,
            span * 0.05,
        )?;
        let java_home = pick_java(preferred_java, java_major)?;

        if prepared_dir(dirs).exists() {
            let _ = fs::remove_dir_all(prepared_dir(dirs));
        }
        fs::create_dir_all(prepared_dir(dirs)).map_err(|e| e.to_string())?;
        run_prepare(
            dirs,
            &mc,
            &server,
            &java_home,
            tx,
            key,
            base + span * 0.67,
            span * 0.32,
        )?;
    }

    let info = HorizonBuild {
        release,
        horizon: horizon_name.clone(),
        mc: mc.clone(),
    };
    save_info(dirs, &info)?;
    Ok((mc, horizon_name))
}

fn extract_archive(archive: &Path, dest: &Path) -> Result<(), String> {
    let file = File::open(archive).map_err(|e| format!("Cannot open Horizon archive: {e}"))?;
    let mut zip = zip::ZipArchive::new(file).map_err(|e| format!("Bad Horizon archive: {e}"))?;
    fs::create_dir_all(dest).map_err(|e| e.to_string())?;
    for i in 0..zip.len() {
        let mut entry = zip
            .by_index(i)
            .map_err(|e| format!("Bad Horizon archive entry: {e}"))?;
        let raw = entry.name().replace('\\', "/");
        // Archives hold one top folder, for example horizon-windows-x64/.
        let rel = raw.split_once('/').map(|(_, rest)| rest).unwrap_or("");
        if rel.is_empty() || rel.ends_with('/') {
            continue;
        }
        if rel.split('/').any(|c| c == "..") || rel.starts_with('/') || rel.contains(':') {
            continue;
        }
        let out = dest.join(rel);
        if let Some(parent) = out.parent() {
            fs::create_dir_all(parent).map_err(|e| e.to_string())?;
        }
        let mut f = File::create(&out)
            .map_err(|e| format!("Cannot write {}: {e}", out.display()))?;
        std::io::copy(&mut entry, &mut f)
            .map_err(|e| format!("Cannot unpack {}: {e}", out.display()))?;
    }
    Ok(())
}

fn ensure_server_jar(
    dirs: &Dirs,
    client: &reqwest::blocking::Client,
    mc: &str,
    tx: &Sender<Event>,
    key: &str,
    base: f32,
    span: f32,
) -> Result<PathBuf, String> {
    let dest = data_dir(dirs).join(format!("server-{mc}.jar"));
    let (manifest, _) = mojang::fetch_manifest(client)?;
    let entry = manifest
        .versions
        .iter()
        .find(|v| v.id == mc)
        .ok_or_else(|| format!("Version {mc} is not in the Mojang list."))?;
    let text = http::fetch_text(client, &entry.url)?;
    let vj: VersionJson =
        serde_json::from_str(&text).map_err(|e| format!("Bad version json: {e}"))?;
    let server = vj
        .downloads
        .and_then(|d| d.server)
        .ok_or_else(|| format!("Minecraft {mc} has no server download."))?;
    let job = http::Job {
        url: server.url.clone(),
        dest: dest.clone(),
        sha1: server.sha1.clone(),
    };
    http::download_one_progress(client, &job, &mut |done, total| {
        let f = total
            .filter(|t| *t > 0)
            .map(|t| done as f32 / t as f32)
            .unwrap_or(0.0);
        mojang::progress(
            tx,
            key,
            &format!(
                "Downloading Minecraft {mc} server ({:.0} MB)",
                done as f32 / 1_048_576.0
            ),
            base + span * f,
        );
    })?;
    Ok(dest)
}

fn pick_java(preferred: &str, need: u32) -> Result<PathBuf, String> {
    let found = java::detect();
    if !preferred.is_empty() {
        if let Some(j) = found
            .iter()
            .find(|j| j.path.eq_ignore_ascii_case(preferred) && j.major >= need)
        {
            return Ok(java_home(&j.path));
        }
    }
    if let Some(j) = found.iter().find(|j| j.major >= need) {
        return Ok(java_home(&j.path));
    }
    let max = found.iter().map(|j| j.major).max().unwrap_or(0);
    Err(format!(
        "Horizon needs Java {need} to prepare its files, but the newest Java found is Java {max}. Install Java {need} and click Detect Java Again in Settings."
    ))
}

fn java_home(java_exe: &str) -> PathBuf {
    let p = Path::new(java_exe);
    if let Some(bin) = p.parent() {
        if bin
            .file_name()
            .map(|n| n.to_string_lossy().eq_ignore_ascii_case("bin"))
            .unwrap_or(false)
        {
            if let Some(home) = bin.parent() {
                return home.to_path_buf();
            }
        }
    }
    p.parent().map(Path::to_path_buf).unwrap_or_default()
}

fn run_capture(exe: &Path, args: &[&str]) -> Result<String, String> {
    let mut cmd = Command::new(exe);
    cmd.args(args)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let out = cmd
        .output()
        .map_err(|e| format!("Cannot run {}: {e}", exe.display()))?;
    if !out.status.success() {
        let err = String::from_utf8_lossy(&out.stderr);
        let line = err
            .lines()
            .map(str::trim)
            .find(|l| !l.is_empty())
            .unwrap_or("no error message");
        return Err(format!("{} failed: {line}", exe.display()));
    }
    Ok(String::from_utf8_lossy(&out.stdout).to_string())
}

/// Run `horizon-prepare` and follow its JSON progress lines.
fn run_prepare(
    dirs: &Dirs,
    mc: &str,
    server_jar: &Path,
    java_home: &Path,
    tx: &Sender<Event>,
    key: &str,
    base: f32,
    span: f32,
) -> Result<(), String> {
    let mut cmd = Command::new(prepare_exe(dirs));
    cmd.arg("--prepare")
        .arg("--version-json")
        .arg(dirs.version_json(mc))
        .arg("--client-jar")
        .arg(dirs.version_jar(mc))
        .arg("--libraries-dir")
        .arg(&dirs.libraries)
        .arg("--assets-dir")
        .arg(&dirs.assets)
        .arg("--server-jar")
        .arg(server_jar)
        .arg("--java-home")
        .arg(java_home)
        .arg("--output")
        .arg(prepared_dir(dirs))
        .arg("--complete")
        .arg("--progress")
        .arg("json")
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Cannot start horizon-prepare: {e}"))?;

    let stderr = child.stderr.take();
    let err_thread = std::thread::spawn(move || {
        let mut text = String::new();
        if let Some(err) = stderr {
            for line in BufReader::new(err).lines().map_while(|l| l.ok()) {
                text.push_str(&line);
                text.push('\n');
            }
        }
        text
    });

    let mut frac = 0.0f32;
    let mut status = "Preparing Horizon resources".to_string();
    let mut json_error: Option<String> = None;
    if let Some(out) = child.stdout.take() {
        for line in BufReader::new(out).lines().map_while(|l| l.ok()) {
            let t = line.trim();
            if t.is_empty() {
                continue;
            }
            match serde_json::from_str::<serde_json::Value>(t) {
                Ok(v) => {
                    if let Some(e) = v["error"].as_str() {
                        json_error = Some(e.to_string());
                    }
                    if let Some(f) = v["fraction"].as_f64() {
                        frac = f as f32;
                    }
                    if let Some(m) = v["message"].as_str() {
                        status = m.to_string();
                    }
                    mojang::progress(tx, key, &status, base + span * frac.clamp(0.0, 1.0));
                }
                Err(_) => {
                    status = t.to_string();
                    mojang::progress(tx, key, &status, base + span * frac.clamp(0.0, 1.0));
                }
            }
        }
    }
    let code = child
        .wait()
        .map_err(|e| format!("horizon-prepare failed: {e}"))?;
    let err_text = err_thread.join().unwrap_or_default();
    if !code.success() {
        let detail = json_error
            .or_else(|| {
                err_text
                    .lines()
                    .map(str::trim)
                    .filter(|l| !l.is_empty())
                    .last()
                    .map(str::to_owned)
            })
            .unwrap_or_else(|| format!("exit code {code}"));
        return Err(format!("Horizon preparation failed: {detail}"));
    }
    if !prepared_dir(dirs).join("horizon-resources.json").is_file() {
        return Err("Horizon preparation ended but its resources are missing.".to_string());
    }
    Ok(())
}

/// Start Horizon offline in single-player mode under `username`.
pub fn launch(
    inst: &Instance,
    username: &str,
    dirs: &Dirs,
    tx: Sender<Event>,
    key: String,
) -> Result<u32, String> {
    let exe = client_exe(dirs);
    if !exe.is_file() || !prepared_dir(dirs).join("horizon-resources.json").is_file() {
        return Err(
            "Horizon is not installed. Open Version and run Change Version to install it."
                .to_string(),
        );
    }
    let game_dir = inst.minecraft_dir();
    fs::create_dir_all(&game_dir).map_err(|e| e.to_string())?;

    let mut cmd = Command::new(&exe);
    cmd.arg("--resources")
        .arg(prepared_dir(dirs))
        .arg("--game-dir")
        .arg(&game_dir)
        .arg("--home")
        .arg(&game_dir)
        .arg("--developer-single-player");
    if inst.win_width > 0 && inst.win_height > 0 {
        cmd.arg("--width")
            .arg(inst.win_width.to_string())
            .arg("--height")
            .arg(inst.win_height.to_string());
    }
    cmd.env("HORIZON_PLAYER_NAME", username)
        .env_remove("HORIZON_SESSION_FILE")
        .env_remove("HORIZON_ACCOUNT_SESSIONS")
        .env_remove("HORIZON_LAUNCHER_EXE")
        .current_dir(&game_dir)
        .stdin(Stdio::null())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        cmd.creation_flags(0x08000000);
    }
    let mut child = cmd
        .spawn()
        .map_err(|e| format!("Cannot start Horizon ({}): {e}", exe.display()))?;
    let pid = child.id();

    if let Some(stdout) = child.stdout.take() {
        let tx = tx.clone();
        let key = key.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(stdout).lines().map_while(|l| l.ok()) {
                let _ = tx.send(Event::Log {
                    key: key.clone(),
                    line,
                });
            }
        });
    }
    if let Some(stderr) = child.stderr.take() {
        let tx = tx.clone();
        let key = key.clone();
        std::thread::spawn(move || {
            for line in BufReader::new(stderr).lines().map_while(|l| l.ok()) {
                let _ = tx.send(Event::Log {
                    key: key.clone(),
                    line,
                });
            }
        });
    }
    std::thread::spawn(move || {
        let mut c = child;
        let code = c.wait().ok().and_then(|s| s.code());
        let _ = tx.send(Event::Exited { key, code });
    });
    Ok(pid)
}
