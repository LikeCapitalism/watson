mod check;
mod cli;
mod client;
mod report;
mod site;

use check::{check_site, probe_baseline_trustworthy, CheckOutcome};
use clap::Parser;
use cli::Args;
use futures::stream::{self, StreamExt};
use std::collections::HashMap;

#[tokio::main]
async fn main() {
    let args = Args::parse();

    let sites = match &args.sites_file {
        Some(path) => site::load_from_path(path).expect("failed to read sites file"),
        None => site::load_embedded(),
    };

    let client = client::build(args.timeout);

    let baseline: HashMap<String, bool> = stream::iter(sites.iter())
        .map(|site| {
            let client = client.clone();
            async move {
                let trustworthy = probe_baseline_trustworthy(&client, site).await;
                (site.name.clone(), trustworthy)
            }
        })
        .buffer_unordered(args.concurrency)
        .collect()
        .await;

    let mut all_results: Vec<(String, Vec<CheckOutcome>)> = Vec::new();

    for username in &args.usernames {
        let outcomes: Vec<CheckOutcome> = stream::iter(sites.iter())
            .map(|site| {
                let client = client.clone();
                let trustworthy = *baseline.get(&site.name).unwrap_or(&false);
                async move { check_site(&client, site, username, trustworthy).await }
            })
            .buffer_unordered(args.concurrency)
            .collect()
            .await;

        all_results.push((username.clone(), outcomes));
    }

    if args.json {
        let value = report::to_json(&all_results);
        println!("{}", serde_json::to_string_pretty(&value).unwrap());
    } else {
        for (username, outcomes) in &all_results {
            report::print_text(username, outcomes, args.all);
        }
    }
}
