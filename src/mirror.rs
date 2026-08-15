use std::time::{Duration, Instant};
use anyhow::Result;
use regex::Regex;
use reqwest::{Client, StatusCode};

#[derive(Debug, Clone, Eq, Ord, PartialEq, PartialOrd)]
pub struct Mirror {
    pub url: String,
}

#[derive(Debug)]
pub struct MirrorResult {
    pub mirror: Mirror,
    pub latency: Option<Duration>,
    pub status: Result<StatusCode, String>,
}

// list from launchpad
pub async fn fetch_launchpad_mirrors() -> Result<Vec<Mirror>> {
    // TODO: cache the response
    let url = "https://launchpad.net/ubuntu/+archivemirrors";
    let response = Client::builder()
                   .timeout(Duration::from_secs(15))
                   .build()?
                   .get(url)
                   .send().await?
                   .text().await?;

    let rgx = Regex::new(
        r#"href="(https?://[^"]+/(?:ubuntu|ubuntu-ports|archive)/?)""#
    )?;

    // TODO: use hashset instead of vec
    let mut mirrors = Vec::new();

    for cap in rgx.captures_iter(&response) {
        if let Some(url) = cap.get(1) {
            mirrors.push(Mirror { url: url.as_str().to_string() });
        }
    }

    mirrors.sort();
    mirrors.dedup();

    Ok(mirrors)
}

// when 'async' keyword used:
// - return 'Future' instead of call the function.
pub async fn test_mirror_latency(
    http: &Client,
    mirror: Mirror
) -> MirrorResult {
    let start = Instant::now();
    // send HTTP HEAD request, so make the payload smaller than body.
    let response = http.head(&mirror.url).send().await;
    let elapsed = start.elapsed();

    match response {
        Ok(result) => MirrorResult {
            mirror,
            latency: Some(elapsed),
            status: Ok(result.status()),
        },
        Err(err) => MirrorResult {
            mirror,
            latency: None,
            status: Err(err.to_string()),
        },
    }
}
