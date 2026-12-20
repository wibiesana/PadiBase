use anyhow::{anyhow, Context, Result};
use serde::Deserialize;
use std::fs;
use std::io;
use std::path::{Path, PathBuf};

const GITHUB_LATEST_RELEASE_URL: &str =
    "https://api.github.com/repos/wibiesana/PadiBase/releases/latest";

#[derive(Debug, Deserialize)]
struct GithubRelease {
    tag_name: String,
    name: Option<String>,
    html_url: Option<String>,
    #[serde(default)]
    assets: Vec<GithubAsset>,
}

#[derive(Debug, Deserialize)]
struct GithubAsset {
    name: String,
    browser_download_url: String,
    size: u64,
}

fn parse_semver(raw: &str) -> Option<(u64, u64, u64)> {
    let trimmed = raw.trim().trim_start_matches(['v', 'V']);
    let core = trimmed.split(['-', '+']).next().unwrap_or(trimmed);
    let mut parts = core.split('.');
    let major = parts.next()?.parse::<u64>().ok()?;
    let minor = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    let patch = parts.next().unwrap_or("0").parse::<u64>().ok()?;
    Some((major, minor, patch))
}

/// Human-readable label of the platform this binary is running on.
fn platform_label() -> String {
    let os = match std::env::consts::OS {
        "windows" => "Windows",
        "linux" => "Linux",
        "macos" => "macOS",
        other => other,
    };
    format!("{} ({})", os, std::env::consts::ARCH)
}

fn contains_any(haystack: &str, needles: &[&str]) -> bool {
    needles.iter().any(|n| haystack.contains(n))
}

const WINDOWS_TOKENS: &[&str] = &["windows", "win64", "win32", "-win-", "_win_", "pc-windows"];
const LINUX_TOKENS: &[&str] = &["linux"];
const MACOS_TOKENS: &[&str] = &["macos", "darwin", "apple", "osx", "-mac-", "_mac_"];
const X86_64_TOKENS: &[&str] = &["x86_64", "x86-64", "amd64", "x64"];
const AARCH64_TOKENS: &[&str] = &["aarch64", "arm64"];

/// Scores a release asset for the current OS/arch. Returns -1 when the asset
/// must not be used on this platform (different OS, different architecture,
/// or a checksum/signature file).
fn score_asset(asset_name: &str) -> i32 {
    let lower = asset_name.to_lowercase();
    let os = std::env::consts::OS;
    let arch = std::env::consts::ARCH;

    // Skip checksum / signature / metadata files
    if contains_any(&lower, &[".sha256", ".sha512", ".sig", ".asc", ".md5", "checksums", ".txt", ".json"]) {
        return -1;
    }

    let is_windows_asset = contains_any(&lower, WINDOWS_TOKENS) || lower.ends_with(".exe");
    let is_linux_asset = contains_any(&lower, LINUX_TOKENS);
    let is_macos_asset = contains_any(&lower, MACOS_TOKENS);

    let os_match = match os {
        "windows" => is_windows_asset && !is_linux_asset && !is_macos_asset,
        "linux" => is_linux_asset && !is_windows_asset && !is_macos_asset,
        "macos" => is_macos_asset && !is_windows_asset && !is_linux_asset,
        _ => lower.contains(os),
    };
    if !os_match {
        return -1;
    }

    let is_x86_64_asset = contains_any(&lower, X86_64_TOKENS);
    let is_aarch64_asset = contains_any(&lower, AARCH64_TOKENS);

    // Reject assets explicitly built for a different CPU architecture
    let arch_conflict = match arch {
        "x86_64" => is_aarch64_asset && !is_x86_64_asset,
        "aarch64" => is_x86_64_asset && !is_aarch64_asset,
        _ => false,
    };
    if arch_conflict {
        return -1;
    }

    let arch_match = match arch {
        "x86_64" => is_x86_64_asset,
        "aarch64" => is_aarch64_asset,
        _ => lower.contains(arch),
    };

    let mut score = 10;
    if arch_match {
        score += 20;
    }
    if lower.contains("universal") && os == "macos" {
        score += 15;
    }
    if lower.ends_with(".zip") {
        score += 10;
    } else if os == "windows" && lower.ends_with(".exe") {
        score += 8;
    } else if lower.ends_with(".tar.gz") || lower.ends_with(".tgz") {
        score += if os == "windows" { 2 } else { 12 };
    }
    score
}

fn select_best_asset(assets: &[GithubAsset]) -> Option<&GithubAsset> {
    assets
        .iter()
        .filter_map(|a| {
            let s = score_asset(&a.name);
            if s >= 0 { Some((s, a)) } else { None }
        })
        .max_by_key(|(s, _)| *s)
        .map(|(_, a)| a)
}

fn extract_binary_from_zip(zip_bytes: &[u8], dest_path: &Path) -> Result<()> {
    let reader = io::Cursor::new(zip_bytes);
    let mut archive = zip::ZipArchive::new(reader).context("Failed to read downloaded ZIP archive")?;

    let expected_name = if cfg!(windows) { "padibase.exe" } else { "padibase" };
    let mut chosen_idx: Option<usize> = None;

    for i in 0..archive.len() {
        let file = archive.by_index(i)?;
        if file.is_dir() {
            continue;
        }
        let file_name = Path::new(file.name())
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_lowercase();
        if file_name == expected_name {
            chosen_idx = Some(i);
            break;
        }
        if chosen_idx.is_none()
            && file_name.starts_with("padibase")
            && if cfg!(windows) { file_name.ends_with(".exe") } else { !file_name.contains('.') }
        {
            chosen_idx = Some(i);
        }
    }

    let idx = chosen_idx.ok_or_else(|| anyhow!("No executable binary found inside ZIP archive"))?;
    let mut entry = archive.by_index(idx)?;
    let mut out_file = fs::File::create(dest_path)
        .with_context(|| format!("Failed to create temp binary at {}", dest_path.display()))?;
    io::copy(&mut io::Read::take(&mut entry, 256 * 1024 * 1024), &mut out_file)?;
    Ok(())
}

fn extract_binary_from_targz(bytes: &[u8], dest_path: &Path) -> Result<()> {
    let tmp_dir = dest_path
        .parent()
        .unwrap_or_else(|| Path::new("."))
        .join(format!(".padibase_extract_{}", uuid::Uuid::new_v4().simple()));
    fs::create_dir_all(&tmp_dir)?;

    let archive_path = tmp_dir.join("release.tar.gz");
    fs::write(&archive_path, bytes)?;

    let status = std::process::Command::new("tar")
        .arg("-xzf")
        .arg(&archive_path)
        .arg("-C")
        .arg(&tmp_dir)
        .status()
        .context("Failed to invoke 'tar' to extract .tar.gz release")?;

    if !status.success() {
        let _ = fs::remove_dir_all(&tmp_dir);
        anyhow::bail!("'tar -xzf' exited with status {}", status);
    }

    let expected_name = if cfg!(windows) { "padibase.exe" } else { "padibase" };
    let mut found: Option<PathBuf> = None;
    for entry in fs::read_dir(&tmp_dir)? {
        let p = entry?.path();
        if p.is_file() {
            let name = p.file_name().and_then(|n| n.to_str()).unwrap_or("").to_lowercase();
            if name == expected_name {
                found = Some(p);
                break;
            }
        }
    }

    let res = match found {
        Some(src) => fs::copy(&src, dest_path).map(|_| ()).map_err(anyhow::Error::from),
        None => Err(anyhow!("Could not find '{}' inside .tar.gz archive", expected_name)),
    };
    let _ = fs::remove_dir_all(&tmp_dir);
    res
}

fn build_backup_path(current_exe: &Path, current_version: &str) -> PathBuf {
    let parent = current_exe.parent().unwrap_or_else(|| Path::new("."));
    let stem = current_exe
        .file_stem()
        .and_then(|s| s.to_str())
        .unwrap_or("padiBase");
    let ext = current_exe
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| format!(".{}", e))
        .unwrap_or_default();
    parent.join(format!("{}.v{}.bak{}", stem, current_version, ext))
}

pub async fn run_self_update(check_only: bool, force: bool) -> Result<()> {
    let current_ver_str = env!("CARGO_PKG_VERSION");
    println!("🔍 Checking for updates (current: v{})...", current_ver_str);
    println!("🖥️  Detected platform: {}", platform_label());

    let client = reqwest::Client::builder()
        .https_only(true)
        .connect_timeout(std::time::Duration::from_secs(15))
        .timeout(std::time::Duration::from_secs(120))
        .user_agent(format!("padiBase/{}", current_ver_str))
        .build()?;

    let resp = client
        .get(GITHUB_LATEST_RELEASE_URL)
        .header("Accept", "application/vnd.github+json")
        .send()
        .await
        .context("Failed to connect to GitHub Releases API")?;

    if resp.status() == reqwest::StatusCode::NOT_FOUND {
        anyhow::bail!(
            "No published release found at github.com/wibiesana/PadiBase (repository private or no releases yet)."
        );
    }
    if resp.status() == reqwest::StatusCode::FORBIDDEN {
        anyhow::bail!("GitHub API rate limit reached. Please try again later.");
    }
    if !resp.status().is_success() {
        let status = resp.status();
        let body = resp.text().await.unwrap_or_default();
        anyhow::bail!("GitHub API returned {}: {}", status, body);
    }

    let release: GithubRelease = resp
        .json()
        .await
        .context("Failed to parse GitHub release metadata")?;

    let remote_ver_str = release.tag_name.trim_start_matches(['v', 'V']);
    let current_sem = parse_semver(current_ver_str);
    let remote_sem = parse_semver(remote_ver_str);

    let is_newer = match (remote_sem, current_sem) {
        (Some(r), Some(c)) => r > c,
        _ => remote_ver_str != current_ver_str,
    };

    if !is_newer && !force {
        println!("✅ padiBase is already up to date (v{}).", current_ver_str);
        return Ok(());
    }

    println!(
        "🆕 {} available: v{} (current: v{})",
        release.name.as_deref().unwrap_or("New release"),
        remote_ver_str,
        current_ver_str
    );
    if let Some(url) = &release.html_url {
        println!("   Release URL: {}", url);
    }

    if check_only {
        println!("Run 'padiBase update' to download and install this version.");
        return Ok(());
    }

    let asset = select_best_asset(&release.assets).ok_or_else(|| {
        let names: Vec<&str> = release.assets.iter().map(|a| a.name.as_str()).collect();
        anyhow!(
            "No compatible release asset found for {}. Available assets: {:?}",
            platform_label(),
            names
        )
    })?;

    println!(
        "⬇️  Downloading {} for {} ({:.2} MB)...",
        asset.name,
        platform_label(),
        (asset.size as f64) / (1024.0 * 1024.0)
    );

    if !(asset.browser_download_url.starts_with("https://github.com/")
        || asset.browser_download_url.starts_with("https://objects.githubusercontent.com/"))
    {
        anyhow::bail!(
            "Refusing to download release asset from unexpected URL: {}",
            asset.browser_download_url
        );
    }

    let dl_resp = client
        .get(&asset.browser_download_url)
        .send()
        .await
        .context("Failed to download release asset")?;
    if !dl_resp.status().is_success() {
        anyhow::bail!("Download failed with HTTP {}", dl_resp.status());
    }
    const MAX_ASSET_BYTES: u64 = 256 * 1024 * 1024;
    if dl_resp.content_length().map(|l| l > MAX_ASSET_BYTES).unwrap_or(false) {
        anyhow::bail!("Release asset exceeds maximum allowed size (256 MiB).");
    }
    let bytes = dl_resp.bytes().await.context("Failed to read asset bytes")?;
    if bytes.len() as u64 > MAX_ASSET_BYTES {
        anyhow::bail!("Release asset exceeds maximum allowed size (256 MiB).");
    }

    let current_exe = std::env::current_exe().context("Cannot locate current executable path")?;
    let exe_dir = current_exe.parent().unwrap_or_else(|| Path::new("."));
    let tmp_ext = if cfg!(windows) { ".exe" } else { "" };
    let tmp_new_exe = exe_dir.join(format!(".padibase_update_{}{}", uuid::Uuid::new_v4().simple(), tmp_ext));

    let lower_asset = asset.name.to_lowercase();
    let extract_res = if lower_asset.ends_with(".zip") {
        println!("📦 Extracting {}...", asset.name);
        extract_binary_from_zip(&bytes, &tmp_new_exe)
    } else if lower_asset.ends_with(".tar.gz") || lower_asset.ends_with(".tgz") {
        println!("📦 Extracting {}...", asset.name);
        extract_binary_from_targz(&bytes, &tmp_new_exe)
    } else {
        fs::write(&tmp_new_exe, &bytes).map_err(anyhow::Error::from)
    };
    if let Err(e) = extract_res {
        let _ = fs::remove_file(&tmp_new_exe);
        return Err(e);
    }
    if fs::metadata(&tmp_new_exe).map(|m| m.len()).unwrap_or(0) == 0 {
        let _ = fs::remove_file(&tmp_new_exe);
        anyhow::bail!("Extracted binary is empty; aborting update (current binary untouched).");
    }

    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        let mut perms = fs::metadata(&tmp_new_exe)?.permissions();
        perms.set_mode(0o755);
        fs::set_permissions(&tmp_new_exe, perms)?;
    }

    let backup_path = build_backup_path(&current_exe, current_ver_str);
    if backup_path.exists() {
        let _ = fs::remove_file(&backup_path);
    }

    println!("💾 Backing up current binary to {}...", backup_path.display());

    #[cfg(windows)]
    {
        fs::rename(&current_exe, &backup_path).with_context(|| {
            format!(
                "Failed to rename running executable {} to backup {}",
                current_exe.display(),
                backup_path.display()
            )
        })?;
        if let Err(e) = fs::rename(&tmp_new_exe, &current_exe) {
            let _ = fs::rename(&backup_path, &current_exe);
            let _ = fs::remove_file(&tmp_new_exe);
            return Err(e).context("Failed to place new executable; restored backup");
        }
    }

    #[cfg(not(windows))]
    {
        fs::copy(&current_exe, &backup_path).with_context(|| {
            format!(
                "Failed to copy current executable {} to backup {}",
                current_exe.display(),
                backup_path.display()
            )
        })?;
        if let Err(e) = fs::rename(&tmp_new_exe, &current_exe) {
            let _ = fs::remove_file(&tmp_new_exe);
            return Err(e).context("Failed to replace executable with new version");
        }
    }

    println!(
        "✅ Updated padiBase to v{}! Backup saved at: {}",
        remote_ver_str,
        backup_path.display()
    );
    println!("ℹ️  Restart any running 'padiBase serve' process to use the new version.");
    Ok(())
}
