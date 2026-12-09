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
    let _ = client.tracking().list(TrackingListParams { number: Some("x".to_string()), carrier: Some(0), register_time_from: Some("x".to_string()), register_time_to: Some("x".to_string()), tracking_time_from: Some("x".to_string()), tracking_time_to: Some("x".to_string()), push_time_from: Some("x".to_string()), push_time_to: Some("x".to_string()), push_state: Some(TrackListQueryV1PushState(0)), stop_time_from: Some("x".to_string()), stop_time_to: Some("x".to_string()), package_state: Some(TrackInfoResponseV1DataAcceptedItemTrackE(0)), tracking_state: Some(TrackListQueryV1TrackingState(0)), page_no: Some(0), ..Default::default() }).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_delete() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().delete(vec![DeleteTrackItemV1 { number: Some("x".to_string()), carrier: Some(0), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_change_carrier() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().change_carrier(vec![ChangeCarrierItemV1 { number: Some("x".to_string()), carrier_new: Some(0), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_change_info() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().change_info(TrackingChangeInfoParams { number: Some("x".to_string()), items: Some(ChangeInfoItemV1Items::default()), ..Default::default() }).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_change_info_with_all_params() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().change_info(TrackingChangeInfoParams { number: Some("x".to_string()), items: Some(ChangeInfoItemV1Items { tag: Some("x".to_string()), param: Some("x".to_string()), ..Default::default() }), carrier: Some(0), ..Default::default() }).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_get_info() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().get_info(vec![TrackNumberRefV1 { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_push() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().push(vec![TrackNumberRefV1 { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_register() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().register(vec![RegisterItemV1 { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_retrack() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().retrack(vec![TrackNumberRefV1 { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}

#[tokio::test]
async fn test_method_stop() -> Result<(), Box<dyn std::error::Error>> {
    let client = build_client();
    let _ = client.tracking().stop(vec![TrackNumberRefV1 { number: Some("x".to_string()), ..Default::default() }]).await?;
    Ok(())
}
