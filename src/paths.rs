use std::path::PathBuf;

/// All folders used by remc. The layout is the same as a MultiMC data folder.
#[derive(Clone, Debug)]
pub struct Dirs {
    pub data: PathBuf,
    pub instances: PathBuf,
    pub libraries: PathBuf,
    pub versions: PathBuf,
    pub assets: PathBuf,
    pub meta: PathBuf,
    pub logs: PathBuf,
    pub java: PathBuf,
}

impl Dirs {
    pub fn new() -> Self {
        let data = data_dir();
        let d = Dirs {
            instances: data.join("instances"),
            libraries: data.join("libraries"),
            versions: data.join("versions"),
            assets: data.join("assets"),
            meta: data.join("meta"),
            logs: data.join("logs"),
            java: data.join("java"),
            data,
        };
        for p in [
            &d.data,
            &d.instances,
            &d.libraries,
            &d.versions,
            &d.assets,
            &d.meta,
            &d.logs,
            &d.java,
        ] {
            let _ = std::fs::create_dir_all(p);
        }
        d
    }

    pub fn manifest_cache(&self) -> PathBuf {
        self.meta.join("version_manifest_v2.json")
    }

    /// List of instance folders that live outside the remc instances folder.
    pub fn links_file(&self) -> PathBuf {
        self.data.join("links.json")
    }

    pub fn version_json(&self, id: &str) -> PathBuf {
        self.versions.join(id).join(format!("{id}.json"))
    }

    pub fn version_jar(&self, id: &str) -> PathBuf {
        self.versions.join(id).join(format!("{id}.jar"))
    }

    pub fn asset_index_file(&self, id: &str) -> PathBuf {
        self.assets.join("indexes").join(format!("{id}.json"))
    }

    pub fn assets_objects(&self) -> PathBuf {
        self.assets.join("objects")
    }

    pub fn log_configs(&self) -> PathBuf {
        self.assets.join("log_configs")
    }
}

fn data_dir() -> PathBuf {
    if let Ok(p) = std::env::var("REMC_DATA") {
        if !p.is_empty() {
            return PathBuf::from(p);
        }
    }
    if cfg!(windows) {
        if let Ok(p) = std::env::var("APPDATA") {
            return PathBuf::from(p).join("remc");
        }
    } else if cfg!(target_os = "macos") {
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join("Library")
                .join("Application Support")
                .join("remc");
        }
    } else {
        if let Ok(p) = std::env::var("XDG_DATA_HOME") {
            if !p.is_empty() {
                return PathBuf::from(p).join("remc");
            }
        }
        if let Ok(home) = std::env::var("HOME") {
            return PathBuf::from(home)
                .join(".local")
                .join("share")
                .join("remc");
        }
    }
    PathBuf::from("remc-data")
}
