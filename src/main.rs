mod mirror;

use anyhow::Result;
use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use std::time::Duration;
use std::fmt::Write;
use tokio::task::JoinSet;

use mirror:: {
    fetch_launchpad_mirrors,
    test_mirror_latency,
    MirrorResult
};

#[derive(Parser, Debug)]
#[command(about, author, version, long_about = None)]
struct Args {
    /// Architecture
    #[arg(short, long, default_value_t = "arm64".to_string())]
    arch: String,

    /// Compact print out
    #[arg(short, long, default_value_t = false)]
    compact: bool,

    /// Time to wait
    #[arg(long, default_value_t = 2)]
    timeout: u64,

    /// The best top NR entries
    #[arg(long, default_value_t = 5)]
    top: usize,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();

    // set timeout on http client.
    let client = Client::builder()
                 .timeout(Duration::from_secs(args.timeout))
                 .build()?;

    // create async tasks
    let mut set = JoinSet::new();

    let mirrors = fetch_launchpad_mirrors().await?;
    let len = mirrors.len();

    for m in mirrors {
        let client_clone = client.clone();
        set.spawn(async move {
            test_mirror_latency(&client_clone, m).await
        });
    }

    // create progress bar
    let bar = if !args.compact {
        Some(ProgressBar::new(len as u64))
    } else {
        None
    };

    if let Some(progress_bar) = bar.as_ref() {
        progress_bar.set_style(
            ProgressStyle::default_spinner()
            .template("[{elapsed_precise}] [{bar:40}] {pos}/{len}")
            .unwrap()
            .progress_chars("=>-"),
        );
    };

    let mut results: Vec<MirrorResult> = Vec::new();

    // collect results of async tasks.
    while let Some(res) = set.join_next().await {
        if let Ok(mirror_res) = res {
            results.push(mirror_res);
            if let Some(progress_bar) = bar.as_ref() {
                progress_bar.inc(1);
            };
        }
    }

    if let Some(progress_bar) = bar {
        progress_bar.finish_with_message("Measurement Done!");
    };

    // sort by success and faster.
    results.sort_by(|a, b| match (&a.latency, &b.latency) {
        (Some(a_lat), Some(b_lat)) => a_lat.cmp(b_lat),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });

    for res in results.iter().take(args.top) {
        let url = &res.mirror.url;

        if res.status.is_err() {
            continue;
        }

        let mut s = String::new();
        write!(s, "{}", url)?;

        if !args.compact {
            let latency = match &res.latency {
                Some(lat) => { lat.as_millis() }
                None => { u32::MAX.into() }
            };
            write!(s, " - ({} ms)", latency)?;
        }

        println!("{}", s);
    }

    Ok(())
}
