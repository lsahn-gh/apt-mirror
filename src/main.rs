mod mirror;

use std::sync::Arc;
use std::time::Duration;
use anyhow::Result;
use clap::Parser;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use tokio::sync::Semaphore;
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

    /// Max concurrent requests
    #[arg(long, default_value_t = 50)]
    concurrent: usize,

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

    let mirror_list = fetch_launchpad_mirrors().await?;

    // create progress bar
    let bar = if !args.compact {
        Some(ProgressBar::new(mirror_list.len() as u64))
    } else {
        None
    };

    // set timeout on http client.
    let http = Client::builder()
               .timeout(Duration::from_secs(args.timeout))
               .build()?;

    let sem = Arc::new(Semaphore::new(args.concurrent));
    // create async tasks
    let mut task_set = JoinSet::new();

    for mirror in mirror_list {
        let http_clone = http.clone();
        let sem_clone = Arc::clone(&sem);

        task_set.spawn(async move {
            let _permit = sem_clone.acquire().await.unwrap();
            test_mirror_latency(&http_clone, mirror).await
        });
    }

    if let Some(progress_bar) = &bar {
        progress_bar.set_style(
            ProgressStyle::default_spinner()
            .template("[{elapsed_precise}] [{bar:40}] {pos}/{len}")
            .unwrap()
            .progress_chars("=>-"),
        );
    };

    let mut result_list: Vec<MirrorResult> = Vec::new();

    // collect results of async tasks.
    while let Some(elem) = task_set.join_next().await {
        if let Some(progress_bar) = &bar {
            progress_bar.inc(1);
        };

        let Ok(result) = elem else { continue };

        if result.status.as_ref().is_ok_and(|s| s.is_success()) {
            result_list.push(result);
        }
    }

    if let Some(progress_bar) = bar {
        progress_bar.finish_with_message("Measurement Done!");
    };

    // sort by success and faster.
    result_list.sort_by(|a, b| match (&a.latency, &b.latency) {
        (Some(a_lat), Some(b_lat)) => a_lat.cmp(b_lat),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });

    for result in result_list.iter().take(args.top) {
        if args.compact {
            println!("{}", result.mirror.url);
        } else if let Some(lat) = result.latency {
            println!("{} - ({} ms)", result.mirror.url, lat.as_millis());
        }
    }

    Ok(())
}
