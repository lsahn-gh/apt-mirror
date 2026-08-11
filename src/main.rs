mod mirror;

use anyhow::Result;
use clap::Parser;
use comfy_table::{Cell, Color, Table};
use colored::*;
use indicatif::{ProgressBar, ProgressStyle};
use reqwest::Client;
use std::time::Duration;
use tokio::task::JoinSet;

use mirror::{get_default_mirrors, test_mirror_latency, MirrorResult};

#[derive(Parser, Debug)]
#[command(author, version, about, long_about = None)]
struct Args {
    /// test1

    #[arg(long, default_value_t = 5)]
    top: usize,

    /// test2

    #[arg(long, default_value_t = 2)]
    timeout: u64,
}

#[tokio::main]
async fn main() -> Result<()> {
    let args = Args::parse();
    let mirrors = get_default_mirrors();

    // set timeout on http client.
    let client = Client::builder()
                 .timeout(Duration::from_secs(args.timeout))
                 .build()?;

    let bar = ProgressBar::new(mirrors.len() as u64);
    bar.set_style(
        ProgressStyle::default_spinner()
        .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len}")
        .unwrap(),
    );

    // create async tasks
    let mut set = JoinSet::new();

    for m in mirrors {
        let client_clone = client.clone();
        set.spawn(async move {
            test_mirror_latency(&client_clone, m).await
        });
    }

    let mut results: Vec<MirrorResult> = Vec::new();

    // collect results of async tasks.
    while let Some(res) = set.join_next().await {
        if let Ok(mirror_res) = res {
            results.push(mirror_res);
            bar.inc(1);
        }
    }

    bar.finish_with_message("Measurement Done!");

    // sort by success and faster.
    results.sort_by(|a, b| match (&a.latency, &b.latency) {
        (Some(a_lat), Some(b_lat)) => a_lat.cmp(b_lat),
        (Some(_), None) => std::cmp::Ordering::Less,
        (None, Some(_)) => std::cmp::Ordering::Greater,
        (None, None) => std::cmp::Ordering::Equal,
    });

    for (idx, res) in results.iter().take(args.top).enumerate() {
        let rank = (idx + 1).to_string();
        let url = res.mirror.url;
        let country = res.mirror.country;
        let name = res.mirror.name;

        let latency = match &res.latency {
            Some(lat) => { lat.as_millis() }
            None => { u32::MAX.into() }
        };

        println!("{} - ({} ms, {}, {})", url, latency, country, name);
    }

    Ok(())
}
