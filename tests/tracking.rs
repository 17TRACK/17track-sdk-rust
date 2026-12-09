#![allow(dead_code, unused_imports)]
mod common;

use common::build_client;
use api17track::*;

#[tokio::test]
async fn test_method_list() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().list(TrackingListParams::default()).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_list_with_all_params() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().list(TrackingListParams { number: Some("x".to_string()), carrier: Some(0), data_origin: Some(TrackListQueryDataOrigin::Api), package_status: Some(LatestStatusStatus::NotFound), register_time_from: Some("x".to_string()), register_time_to: Some("x".to_string()), tracking_status: Some(TrackListQueryTrackingStatus::Tracking), sync_status: Some(true), track_time_from: Some("x".to_string()), track_time_to: Some("x".to_string()), push_time_from: Some("x".to_string()), push_time_to: Some("x".to_string()), push_status: Some(TrackListQueryPushStatus::NotPushed), push_status_code: Some(0), stop_track_time_from: Some("x".to_string()), stop_track_time_to: Some("x".to_string()), page_no: Some(0), order_by: Some(TrackListQueryOrderBy::RegisterTimeAsc), ..Default::default() }).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_delete() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().delete(vec![TrackNumberRef { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_change_carrier() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().change_carrier(vec![ChangeCarrierItem { number: Some("x".to_string()), carrier_new: Some(0), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_change_info() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().change_info(vec![ChangeInfoItem { number: Some("x".to_string()), items: Some(ChangeInfoFields::default()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_get_info() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().get_info(vec![TrackNumberRef { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_get_real_time_info() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().get_real_time_info(vec![RealTimeTrackItem { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_push() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().push(vec![TrackNumberRef { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_register() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().register(vec![RegisterItem { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_retrack() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().retrack(vec![TrackNumberRef { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_stop() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().stop(vec![TrackNumberRef { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}
