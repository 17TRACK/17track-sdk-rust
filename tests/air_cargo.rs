#![allow(dead_code, unused_imports)]
mod common;

use common::build_client;
use api17track::*;

#[tokio::test]
async fn test_method_list() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.air_cargo().list(AirCargoListParams::default()).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_list_with_all_params() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.air_cargo().list(AirCargoListParams { number: Some("x".to_string()), icao: Some("x".to_string()), register_time_from: Some("x".to_string()), register_time_to: Some("x".to_string()), track_time_from: Some("x".to_string()), track_time_to: Some("x".to_string()), tracking_status: Some(TrackListQueryTrackingStatus::Tracking), push_time_from: Some("x".to_string()), push_time_to: Some("x".to_string()), push_status: Some(TrackListQueryPushStatus::NotPushed), stop_track_time_from: Some("x".to_string()), stop_track_time_to: Some("x".to_string()), package_status: Some(AwbTrackListQueryPackageStatus::NotFound), order_by: Some(TrackListQueryOrderBy::RegisterTimeAsc), page_no: Some(0), ..Default::default() }).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_delete() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.air_cargo().delete(vec![AwbNumberRef { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_get_info() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.air_cargo().get_info(vec![AwbNumberRef { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_push() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.air_cargo().push(vec![AwbNumberRef { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_register() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.air_cargo().register(vec![AwbRegisterItem { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_retrack() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.air_cargo().retrack(vec![AwbNumberRef { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_stop() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.air_cargo().stop(vec![AwbNumberRef { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}
