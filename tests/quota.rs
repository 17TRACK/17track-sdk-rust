#![allow(dead_code, unused_imports)]
mod common;

use common::build_client;
use api17track::*;

#[tokio::test]
async fn test_method_get() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.quota().get().await?;
    Ok(())
}
