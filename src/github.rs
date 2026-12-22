//! Helpers for retrieving the optional yt-dlp dependency from GitHub.

use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

/// A release asset's SHA-256 as GitHub's API gives it (`"digest": "sha256:<hex>"`), in
/// lowercase hex.
pub(crate) fn asset_sha256(asset: &serde_json::Value) -> Option<String> {
    asset["digest"]
        .as_str()?
        .strip_prefix("sha256:")
        .map(str::to_ascii_lowercase)
}

/// GitHub's API turned a request down for its rate limit, until then.
#[derive(Debug)]
pub(crate) struct RateLimited(pub Instant);

impl std::fmt::Display for RateLimited {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        write!(
            f,
            "GitHub's rate limit (retry in {} seconds)",
            self.0.saturating_duration_since(Instant::now()).as_secs()
        )
    }
}

impl std::error::Error for RateLimited {}

/// A GitHub token for a higher API rate limit. Not `GITHUB_TOKEN`: plenty of people have
/// one of those set for other tools, with more access than this needs.
const TOKEN_VAR: &str = "YTM_GITHUB_TOKEN";

/// GET `url`, with the token in `YTM_GITHUB_TOKEN` if it's for GitHub's API (never for a
/// download or another feed). A refusal for the rate limit is a [`RateLimited`] error.
pub(crate) async fn github_api(
    http: &reqwest::Client,
    url: &str,
) -> anyhow::Result<reqwest::Response> {
    let token = std::env::var(TOKEN_VAR)
        .ok()
        .map(|t| t.trim().to_owned())
        .filter(|t| !t.is_empty() && url.starts_with("https://api.github.com/"));
    let mut req = http.get(url).timeout(Duration::from_secs(60));
    if let Some(t) = &token {
        req = req.bearer_auth(t);
    }
    let resp = req.send().await?;
    let status = resp.status();
    if let Some(wait) = rate_limit_wait(status, resp.headers(), SystemTime::now()) {
        return Err(RateLimited(Instant::now() + wait).into());
    }
    if status == reqwest::StatusCode::UNAUTHORIZED && token.is_some() {
        anyhow::bail!("GitHub didn't accept the token in {TOKEN_VAR}");
    }
    // A secondary limit can come without its headers: the body says so.
    if status == reqwest::StatusCode::FORBIDDEN {
        if resp.text().await.unwrap_or_default().contains("rate limit") {
            return Err(RateLimited(Instant::now() + Duration::from_secs(60)).into());
        }
        anyhow::bail!("{status} from {url}");
    }
    Ok(resp.error_for_status()?)
}

/// How long until a refusal for GitHub's rate limit ends, if this is one: `retry-after`
/// for a secondary limit, else `x-ratelimit-reset` once `x-ratelimit-remaining` is 0,
/// else a minute for a 429. Between a minute and an hour, whatever the clocks say.
fn rate_limit_wait(
    status: reqwest::StatusCode,
    headers: &reqwest::header::HeaderMap,
    now: SystemTime,
) -> Option<Duration> {
    if !matches!(status.as_u16(), 403 | 429) {
        return None;
    }
    let num = |name: &str| headers.get(name)?.to_str().ok()?.trim().parse::<u64>().ok();
    let wait = match num("retry-after") {
        Some(secs) => secs,
        None if num("x-ratelimit-remaining") == Some(0) => {
            num("x-ratelimit-reset").map_or(3600, |reset| {
                reset.saturating_sub(now.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs())
            })
        }
        None if status == reqwest::StatusCode::TOO_MANY_REQUESTS => 60,
        None => return None,
    };
    Some(Duration::from_secs(wait.clamp(60, 3600)))
}
