//! Stable Aira mod releases published by the fork.

use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use anyhow::{Context, bail, ensure};
use serde::Deserialize;
use sha2::{Digest, Sha256};
use tokio::io::AsyncWriteExt;

pub const RELEASES: &str = "https://github.com/13felixlopez/Aerimod/releases";
const LATEST: &str = "https://api.github.com/repos/13felixlopez/Aerimod/releases/latest";
const MAX_INSTALLER_BYTES: u64 = 150 * 1024 * 1024;

#[derive(Clone, Default)]
pub enum Status {
    #[default]
    Idle,
    Checking,
    Current,
    Available(Update),
    Downloading,
    Ready(PathBuf),
    Failed,
}

#[derive(Clone)]
pub struct Update {
    pub version: String,
    installer: Option<Installer>,
}

impl Update {
    pub fn can_install(&self) -> bool {
        self.installer.is_some() && crate::install::installed()
    }

    /// Direct asset URL for portable builds, which cannot replace themselves.
    pub fn download_url(&self) -> Option<String> {
        let installer = self.installer.as_ref()?;
        Some(format!("{RELEASES}/download/v{}/{}", self.version, installer.name))
    }
}

#[derive(Clone)]
struct Installer {
    name: String,
    size: u64,
    digest: String,
}

#[derive(Deserialize)]
struct Release {
    tag_name: String,
    draft: bool,
    prerelease: bool,
    assets: Vec<Asset>,
}

#[derive(Deserialize)]
struct Asset {
    name: String,
    size: u64,
    digest: Option<String>,
}

#[derive(Default)]
pub struct Updater {
    state: Arc<Mutex<Status>>,
    checked: bool,
    announced: bool,
}

impl Updater {
    pub fn status(&self) -> Status {
        self.state.lock().unwrap().clone()
    }

    pub fn tick(&mut self, backend: &crate::backend::Backend, ctx: &egui::Context) -> Option<String> {
        if !self.checked {
            self.check(backend, ctx);
        }
        if !self.announced && let Status::Available(update) = self.status() {
            self.announced = true;
            return Some(update.version);
        }
        None
    }

    pub fn check(&mut self, backend: &crate::backend::Backend, ctx: &egui::Context) {
        self.checked = true;
        self.run(backend, ctx, Status::Checking, async move {
            let response = client()?
                .get(LATEST)
                .header(reqwest::header::ACCEPT, "application/vnd.github+json")
                .send().await?.error_for_status()?;
            let release: Release = response.json().await?;
            Ok(update_for(release, env!("CARGO_PKG_VERSION")).map_or(Status::Current, Status::Available))
        });
    }

    pub fn download(&mut self, backend: &crate::backend::Backend, ctx: &egui::Context, update: Update) {
        if !update.can_install() {
            return;
        }
        let Some(installer) = update.installer else { return };
        let dir = backend.data_dir().join("updates");
        self.run(backend, ctx, Status::Downloading, async move {
            download(&dir, &update.version, &installer).await.map(Status::Ready)
        });
    }

    fn run(
        &self,
        backend: &crate::backend::Backend,
        ctx: &egui::Context,
        progress: Status,
        work: impl Future<Output = anyhow::Result<Status>> + Send + 'static,
    ) {
        let mut current = self.state.lock().unwrap();
        if matches!(*current, Status::Checking | Status::Downloading) {
            return;
        }
        *current = progress;
        let state = self.state.clone();
        let ctx = ctx.clone();
        backend.spawn(async move {
            let status = match work.await {
                Ok(status) => status,
                Err(error) => {
                    log::warn!("Aira mod update: {error:#}");
                    Status::Failed
                }
            };
            *state.lock().unwrap() = status;
            ctx.request_repaint();
        });
    }
}

fn client() -> anyhow::Result<reqwest::Client> {
    Ok(crate::proxy::apply(reqwest::Client::builder())
        .https_only(true)
        .user_agent(concat!("Aira-mod/", env!("CARGO_PKG_VERSION")))
        .connect_timeout(Duration::from_secs(10))
        .timeout(Duration::from_secs(180))
        .build()?)
}

fn version(text: &str) -> Option<[u32; 3]> {
    let parts = text.split('.').collect::<Vec<_>>();
    let [a, b, c] = parts.as_slice() else { return None };
    let number = |part: &str| {
        let value = part.parse::<u32>().ok()?;
        (part == value.to_string()).then_some(value)
    };
    Some([number(a)?, number(b)?, number(c)?])
}

fn update_for(release: Release, current: &str) -> Option<Update> {
    let candidate = release.tag_name.strip_prefix('v')?;
    if release.draft || release.prerelease || version(candidate)? <= version(current)? {
        return None;
    }
    let installer_name = installer_name(candidate);
    let installer = release.assets.into_iter().find_map(|asset| {
        if installer_name.as_deref() != Some(asset.name.as_str()) || !(1..=MAX_INSTALLER_BYTES).contains(&asset.size) {
            return None;
        }
        let digest = asset.digest?.strip_prefix("sha256:")?.to_ascii_lowercase();
        if digest.len() != 64 || !digest.bytes().all(|byte| byte.is_ascii_hexdigit()) {
            return None;
        }
        Some(Installer { name: asset.name, size: asset.size, digest })
    });
    Some(Update { version: candidate.to_owned(), installer })
}

fn installer_name(version: &str) -> Option<String> {
    if cfg!(all(windows, target_arch = "x86_64")) {
        Some(format!("aira-mod-setup-{version}.exe"))
    } else if cfg!(all(windows, target_arch = "aarch64")) {
        Some(format!("aira-mod-setup-{version}-arm64.exe"))
    } else {
        None
    }
}

async fn download(dir: &Path, version: &str, installer: &Installer) -> anyhow::Result<PathBuf> {
    tokio::fs::create_dir_all(dir).await?;
    let mut token = [0u8; 16];
    getrandom::fill(&mut token).map_err(|error| anyhow::anyhow!("{error}"))?;
    let stage = dir.join(format!("{:032x}", u128::from_le_bytes(token)));
    tokio::fs::create_dir(&stage).await?;
    let path = stage.join(&installer.name);
    let result = write_installer(&path, version, installer).await;
    if result.is_err() {
        let _ = tokio::fs::remove_file(&path).await;
        let _ = tokio::fs::remove_dir(&stage).await;
    }
    result.map(|()| path)
}

async fn write_installer(path: &Path, version: &str, installer: &Installer) -> anyhow::Result<()> {
    let url = format!("{RELEASES}/download/v{version}/{}", installer.name);
    let mut response = client()?.get(url).send().await?.error_for_status()?;
    let mut file = tokio::fs::OpenOptions::new().create_new(true).write(true).open(path).await?;
    let mut hash = Sha256::new();
    let mut size = 0;
    while let Some(bytes) = response.chunk().await? {
        size += bytes.len() as u64;
        if size > installer.size {
            bail!("installer larger than the release asset");
        }
        hash.update(&bytes);
        file.write_all(&bytes).await?;
    }
    let actual = format!("{:x}", hash.finalize());
    ensure!(size == installer.size && actual == installer.digest, "installer size or checksum mismatch");
    file.sync_all().await.context("saving the installer")
}
