//! Tricoder: For enumerating subdomains via Crt.sh
//! TODO: Port Scanning!
//! Author: Zac Timberlake
//! Format we are parsing:
//! JSON
// 
// [
//   {
//     "issuer_ca_id": 183267,
//     "common_name": "api.example.com",
//     "name_value": "api.example.com\nwww.api.example.com\n*.dev.example.com"
//   },
//   {
//     "issuer_ca_id": 183267,
//     "common_name": "api.example.com",
//     "name_value": "api.example.com\nold-staging.example.com\nexample.com"
//   }
// ]


use std::collections::HashSet;
use thiserror::Error;

#[derive(Error, Debug, Clone)]
pub enum Error {
    #[error("Usage: tricoder <kerkour.com>")]
    CliUsage,
}

pub fn enumerate(http_client: &Client, target: &str) -> Result<Vec<Subdomain>,
Error> {
    let entries: Vec<CrtShEntry> = http_client
        .get(&format!("https://crt.sh/?q=%25.{}&output=json", target))
        .send()?
        .json()?;
    // Clean and deduplication on results
    let mut subdomains: HashSet<String> = entries
        .into_iter()
        .map(|entry| {
            entry
                .name_value
                .split("\n")
                .map(|subdomain| subdomain.trim().to_string())
                .collect::<Vec<String>>()
        })
        .flatten()
        .filter(|subdomain: &String| subdomain != target)
        .filter(|subdomain: &String| !subdomain.contains("*"))
        .collect();
    subdomains.insert(target.to_string());

    let subdomains: Vec<Subdomain> = subdomains
        .into_iter()
        .map(|domain| Subdomain {
            domain,
            open_ports: Vec::new(),
        })
        .filter(resolves)
        .collect();
    Ok(subdomains)
}
fn main() -> Result<(), anyhow::Error> {
    println!("Hello, world!");
    Ok(())
}
