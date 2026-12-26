use std::time::Duration;

use semver::Version;
use serde::Serialize;
use serde_json::Value;

use crate::shell::error::{AppError, AppResult};

const MAX_RELEASE_BODY_BYTES: usize = 256 * 1024;
const DEFAULT_TIMEOUT_SECS: u64 = 10;

/// Trusted compile-time GitHub repository identity for manual release checks.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ReleaseRepo {
    pub owner: &'static str,
    pub repo: &'static str,
    pub user_agent_name: &'static str,
}

impl ReleaseRepo {
    pub fn latest_release_api_url(&self) -> String {
        format!(
            "https://api.github.com/repos/{}/{}/releases/latest",
            self.owner, self.repo
        )
    }

    pub fn releases_url(&self) -> String {
        format!("https://github.com/{}/{}/releases", self.owner, self.repo)
    }

    pub fn releases_path_prefix(&self) -> String {
        format!("/{}/{}/releases", self.owner, self.repo)
    }

    pub fn tag_release_url(&self, normalized_version: &str) -> String {
        format!(
            "https://github.com/{}/{}/releases/tag/v{normalized_version}",
            self.owner, self.repo
        )
    }
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct AppUpdateInfo {
    pub current_version: String,
    pub latest_version: String,
    pub has_update: bool,
    pub release_url: String,
    pub published_at: Option<String>,
}

/// Parses a strict SemVer 2.0 string with at most one optional leading `v`/`V`.
pub fn parse_strict_semver(raw: &str) -> Option<Version> {
    let trimmed = raw.trim();
    let stripped = trimmed
        .strip_prefix('v')
        .or_else(|| trimmed.strip_prefix('V'))
        .unwrap_or(trimmed);
    Version::parse(stripped).ok()
}

/// Returns `true` strictly when `latest` has higher SemVer precedence than `current`
/// (ignoring build metadata per SemVer 2.0 `cmp_precedence`).
pub fn is_newer_semver(current: &str, latest: &str) -> AppResult<bool> {
    let cur = parse_strict_semver(current)
        .ok_or_else(|| AppError::InvalidInput(format!("当前版本号格式无效: {current}")))?;
    let lat = parse_strict_semver(latest)
        .ok_or_else(|| AppError::Network(format!("GitHub Release 版本号格式无效: {latest}")))?;
    Ok(lat.cmp_precedence(&cur).is_gt())
}

fn is_valid_release_tag(tag: &str) -> bool {
    !tag.is_empty()
        && !tag.contains('/')
        && !tag.contains('\\')
        && !tag.contains("..")
        && parse_strict_semver(tag).is_some()
}

/// Strictly validates that `raw` points to one of the official GitHub Releases pages:
/// - `https://github.com/{owner}/{repo}/releases`
/// - `https://github.com/{owner}/{repo}/releases/latest`
/// - `https://github.com/{owner}/{repo}/releases/tag/{valid_semver_tag}`
///
/// Rejects download asset paths (`/releases/download/...`), query strings, fragments,
/// custom ports, userinfo, backslashes, or encoded path separators.
pub fn normalize_allowed_release_url(repo: &ReleaseRepo, raw: &str) -> Option<String> {
    let trimmed = raw.trim();
    if trimmed.contains('\\') {
        return None;
    }
    let lower = trimmed.to_ascii_lowercase();
    if lower.contains("%2f") || lower.contains("%5c") {
        return None;
    }

    let parsed = reqwest::Url::parse(trimmed).ok()?;
    if parsed.scheme() != "https" {
        return None;
    }
    if parsed.host_str() != Some("github.com") {
        return None;
    }
    if parsed.port().is_some()
        || !parsed.username().is_empty()
        || parsed.password().is_some()
        || parsed.query().is_some()
        || parsed.fragment().is_some()
    {
        return None;
    }

    let prefix = repo.releases_path_prefix();
    let path = parsed.path().trim_end_matches('/');

    if path == prefix {
        return Some(repo.releases_url());
    }
    if path == format!("{prefix}/latest") {
        return Some(format!("{}/latest", repo.releases_url()));
    }
    if let Some(tag) = path.strip_prefix(&format!("{prefix}/tag/")) {
        if is_valid_release_tag(tag) {
            return Some(format!("{}/tag/{tag}", repo.releases_url()));
        }
    }

    None
}

fn check_release_status(status: reqwest::StatusCode) -> AppResult<()> {
    if status == reqwest::StatusCode::NOT_FOUND {
        return Err(AppError::Network(
            "GitHub 暂无公开发行版或无法获取版本信息（HTTP 404）".into(),
        ));
    }
    if status == reqwest::StatusCode::FORBIDDEN || status == reqwest::StatusCode::TOO_MANY_REQUESTS
    {
        return Err(AppError::Network(format!(
            "GitHub API 访问受限，请稍后重试（HTTP {}）",
            status.as_u16()
        )));
    }
    if !status.is_success() {
        return Err(AppError::Network(format!(
            "检查更新失败: GitHub 返回 HTTP {}",
            status.as_u16()
        )));
    }
    Ok(())
}

/// Builds a hardened default HTTP client for manual release checks
/// (explicit timeout + no automatic redirects).
pub fn build_default_update_client(
    repo: &ReleaseRepo,
    current_version: &str,
) -> AppResult<reqwest::Client> {
    reqwest::Client::builder()
        .timeout(Duration::from_secs(DEFAULT_TIMEOUT_SECS))
        .redirect(reqwest::redirect::Policy::none())
        .user_agent(format!("{}/{current_version}", repo.user_agent_name))
        .build()
        .map_err(|err| AppError::Network(format!("初始化更新请求失败: {err}")))
}

/// Manually checks GitHub Releases for a newer version using the default client.
/// Never auto-runs in the background and never self-replaces binaries.
pub async fn check_app_update(
    repo: &ReleaseRepo,
    current_version: &str,
) -> AppResult<AppUpdateInfo> {
    let client = build_default_update_client(repo, current_version)?;
    check_app_update_with_client(&client, repo, current_version).await
}

/// Manually checks GitHub Releases using a caller-supplied `reqwest::Client`
/// (e.g. for proxy-aware apps like Tide07 that inject explicit proxy/no_proxy rules).
/// Callers MUST configure explicit timeouts and `redirect::Policy::none()` on `client`.
pub async fn check_app_update_with_client(
    client: &reqwest::Client,
    repo: &ReleaseRepo,
    current_version: &str,
) -> AppResult<AppUpdateInfo> {
    // Validate current_version upfront before hitting the network.
    let current_parsed = parse_strict_semver(current_version)
        .ok_or_else(|| AppError::InvalidInput(format!("当前版本号格式无效: {current_version}")))?;

    let mut resp = client
        .get(repo.latest_release_api_url())
        .timeout(Duration::from_secs(DEFAULT_TIMEOUT_SECS))
        .header(reqwest::header::ACCEPT, "application/vnd.github+json")
        .header(
            reqwest::header::USER_AGENT,
            format!("{}/{current_version}", repo.user_agent_name),
        )
        .send()
        .await
        .map_err(|err| {
            let msg = if err.is_timeout() {
                "检查更新超时，请检查网络连接或代理设置".to_string()
            } else {
                format!("检查更新失败: {}", err.without_url())
            };
            AppError::Network(msg)
        })?;

    check_release_status(resp.status())?;

    let mut body = Vec::new();
    while let Some(chunk) = resp.chunk().await.map_err(|err| {
        let msg = if err.is_timeout() {
            "读取版本响应超时，请稍后重试".to_string()
        } else {
            format!("读取版本响应失败: {}", err.without_url())
        };
        AppError::Network(msg)
    })? {
        if body.len().saturating_add(chunk.len()) > MAX_RELEASE_BODY_BYTES {
            return Err(AppError::Network("版本响应体过大，已中止解析".into()));
        }
        body.extend_from_slice(&chunk);
    }

    let json: Value = serde_json::from_slice(&body)
        .map_err(|err| AppError::Network(format!("解析版本响应失败: {err}")))?;

    let tag = json
        .get("tag_name")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .ok_or_else(|| AppError::Network("GitHub Release 缺少 tag_name 字段".into()))?;

    let latest_parsed = parse_strict_semver(tag)
        .ok_or_else(|| AppError::Network(format!("GitHub Release 版本号格式无效: {tag}")))?;

    let latest_version = latest_parsed.to_string();
    let raw_url = json
        .get("html_url")
        .and_then(|v| v.as_str())
        .map(str::trim)
        .unwrap_or("");
    let release_url =
        normalize_allowed_release_url(repo, raw_url).unwrap_or_else(|| repo.releases_url());
    let published_at = json
        .get("published_at")
        .and_then(|v| v.as_str())
        .map(|s| s.trim().to_string())
        .filter(|s| !s.is_empty());

    let has_update = latest_parsed.cmp_precedence(&current_parsed).is_gt();
    Ok(AppUpdateInfo {
        current_version: current_parsed.to_string(),
        latest_version,
        has_update,
        release_url,
        published_at,
    })
}

/// Opens a strictly validated official GitHub Releases page in the system browser.
pub fn open_allowed_release_url(repo: &ReleaseRepo, url: &str) -> AppResult<()> {
    let normalized = normalize_allowed_release_url(repo, url)
        .ok_or_else(|| AppError::InvalidInput("仅允许打开官方 GitHub Release 页面".to_string()))?;

    #[cfg(windows)]
    {
        use std::ffi::OsStr;
        use std::os::windows::ffi::OsStrExt;
        use std::ptr;

        const SW_SHOWNORMAL: i32 = 1;

        #[link(name = "shell32")]
        extern "system" {
            fn ShellExecuteW(
                hwnd: isize,
                lp_operation: *const u16,
                lp_file: *const u16,
                lp_parameters: *const u16,
                lp_directory: *const u16,
                n_show_cmd: i32,
            ) -> isize;
        }

        let op: Vec<u16> = OsStr::new("open")
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();
        let target: Vec<u16> = OsStr::new(&normalized)
            .encode_wide()
            .chain(std::iter::once(0))
            .collect();

        // SAFETY: `op` and `target` are valid NUL-terminated UTF-16 strings; `ShellExecuteW`
        // returns an HINSTANCE > 32 on success.
        let rc = unsafe {
            ShellExecuteW(
                0,
                op.as_ptr(),
                target.as_ptr(),
                ptr::null(),
                ptr::null(),
                SW_SHOWNORMAL,
            )
        };
        if rc <= 32 {
            return Err(AppError::Internal(format!(
                "无法打开浏览器 (ShellExecuteW code={rc})"
            )));
        }
        Ok(())
    }

    #[cfg(target_os = "macos")]
    {
        std::process::Command::new("open")
            .arg(&normalized)
            .spawn()
            .map_err(|err| AppError::Internal(format!("无法打开浏览器: {err}")))?;
        Ok(())
    }

    #[cfg(all(
        unix,
        not(target_os = "macos"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))]
    {
        std::process::Command::new("xdg-open")
            .arg(&normalized)
            .spawn()
            .map_err(|err| AppError::Internal(format!("无法打开浏览器: {err}")))?;
        Ok(())
    }

    #[cfg(not(any(
        windows,
        target_os = "macos",
        all(
            unix,
            not(target_os = "macos"),
            not(target_os = "android"),
            not(target_os = "ios")
        )
    )))]
    {
        let _ = normalized;
        Err(AppError::InvalidInput(
            "当前平台不支持直接打开链接".to_string(),
        ))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DEMO_REPO: ReleaseRepo = ReleaseRepo {
        owner: "KrayZerld",
        repo: "Demo00",
        user_agent_name: "Demo00",
    };

    #[test]
    fn validates_strict_semver_and_precedence() {
        assert!(is_newer_semver("0.3.2", "v0.4.0").unwrap());
        assert!(is_newer_semver("0.3.2", "V0.4.0").unwrap());
        assert!(is_newer_semver("0.3.2-rc.1", "0.3.2").unwrap());
        assert!(is_newer_semver("1.0.0-rc.2", "1.0.0-rc.10").unwrap());
        assert!(!is_newer_semver("0.3.2", "0.3.2").unwrap());
        assert!(!is_newer_semver("0.3.2", "0.3.2-beta.1").unwrap());
        assert!(!is_newer_semver("1.0.0+abc", "1.0.0+xyz").unwrap());
        assert!(parse_strict_semver("vv0.4.0").is_none());
        assert!(parse_strict_semver("01.2.3").is_none());
        assert!(is_newer_semver("not-a-semver", "0.4.0").is_err());
        assert!(is_newer_semver("0.3.2", "not-a-semver").is_err());
    }

    #[test]
    fn strictly_allows_only_official_release_pages() {
        assert_eq!(
            normalize_allowed_release_url(
                &DEMO_REPO,
                "https://github.com/KrayZerld/Demo00/releases"
            )
            .as_deref(),
            Some("https://github.com/KrayZerld/Demo00/releases")
        );
        assert_eq!(
            normalize_allowed_release_url(
                &DEMO_REPO,
                "https://github.com/KrayZerld/Demo00/releases/latest"
            )
            .as_deref(),
            Some("https://github.com/KrayZerld/Demo00/releases/latest")
        );
        assert_eq!(
            normalize_allowed_release_url(
                &DEMO_REPO,
                "https://github.com/KrayZerld/Demo00/releases/tag/v0.4.0"
            )
            .as_deref(),
            Some("https://github.com/KrayZerld/Demo00/releases/tag/v0.4.0")
        );

        // Reject download links, traversal, query strings, wrong repo, non-HTTPS, custom ports
        for bad in [
            "https://github.com/KrayZerld/Demo00/releases/download/v0.4.0/Demo00.zip",
            "https://github.com/KrayZerld/Demo00/releases/tag/not-a-version",
            "https://github.com/KrayZerld/Demo00/releases/../issues",
            "https://github.com/KrayZerld/Demo00/releases?foo=bar",
            "https://github.com/KrayZerld/Demo00/releases#frag",
            "https://github.com/KrayZerld/Demo00/releases/tag/v0.4.0%2fextra",
            "http://github.com/KrayZerld/Demo00/releases/tag/v0.4.0",
            "https://github.com:8443/KrayZerld/Demo00/releases/tag/v0.4.0",
            "https://github.com/KrayZerld/OtherApp/releases/tag/v0.4.0",
        ] {
            assert!(
                normalize_allowed_release_url(&DEMO_REPO, bad).is_none(),
                "expected rejection for {bad}"
            );
        }
    }

    #[test]
    fn maps_release_http_status_codes() {
        assert!(check_release_status(reqwest::StatusCode::NOT_FOUND)
            .unwrap_err()
            .to_string()
            .contains("暂无公开发行版"));
        assert!(check_release_status(reqwest::StatusCode::TOO_MANY_REQUESTS)
            .unwrap_err()
            .to_string()
            .contains("访问受限"));
        assert!(check_release_status(reqwest::StatusCode::FORBIDDEN)
            .unwrap_err()
            .to_string()
            .contains("访问受限"));
        assert!(check_release_status(reqwest::StatusCode::OK).is_ok());
    }
}
