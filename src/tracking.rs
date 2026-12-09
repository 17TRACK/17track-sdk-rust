use std::sync::Arc;

use crate::error::Error;
use crate::models::*;
use crate::transport::{Page, Transport};

pub struct Tracking {
    transport: Arc<Transport>,
}

impl Tracking {
    pub(crate) fn new(transport: Arc<Transport>) -> Self {
        Tracking { transport }
    }

    /// Search registered tracking numbers in v1 by carrier, integer package_state, push_state, tracking_state, and UTC time windows. Returns compact keys (`w1`, `w2`, `b`, `c`, `e`, `rt`, `tt`, `pt`, `ps`, `st`, `sr`, `ir`, `ts`, `mc`, `tag`).
    pub async fn list(&self, params: TrackingListParams) -> Result<TrackListResponseV1, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/gettracklist");
        if let Some(value) = &params.number {
            req = req.json_field("number", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.carrier {
            req = req.json_field("carrier", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.register_time_from {
            req = req.json_field("register_time_from", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.register_time_to {
            req = req.json_field("register_time_to", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.tracking_time_from {
            req = req.json_field("tracking_time_from", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.tracking_time_to {
            req = req.json_field("tracking_time_to", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.push_time_from {
            req = req.json_field("push_time_from", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.push_time_to {
            req = req.json_field("push_time_to", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.push_state {
            req = req.json_field("push_state", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.stop_time_from {
            req = req.json_field("stop_time_from", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.stop_time_to {
            req = req.json_field("stop_time_to", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.package_state {
            req = req.json_field("package_state", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.tracking_state {
            req = req.json_field("tracking_state", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.page_no {
            req = req.json_field("page_no", serde_json::to_value(value)?);
        }
        req.send().await
    }

    /// Delete registered tracking numbers from your account in v1.
    pub async fn delete(&self, body: Vec<DeleteTrackItemV1>) -> Result<BatchResponseV1, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/deleteTrack");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Change the primary or last-mile carrier code for up to 40 registered tracking numbers in v1.
    pub async fn change_carrier(&self, body: Vec<ChangeCarrierItemV1>) -> Result<BatchResponseV1, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/changecarrier");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Modify supplementary tracking info (`tag` and `param`) for a registered tracking number in v1. Note: v1 /changeinfo accepts a single JSON object.
    pub async fn change_info(&self, params: TrackingChangeInfoParams) -> Result<BatchResponseV1, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/changeinfo");
        if let Some(value) = &params.number {
            req = req.json_field("number", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.carrier {
            req = req.json_field("carrier", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.items {
            req = req.json_field("items", serde_json::to_value(value)?);
        }
        req.send().await
    }

    /// Retrieve legacy v1 compact tracking information (`w1`, `w2`, `b`, `c`, `e`, `f`, `z0`, `z1`, `z2`, `z9`, `ygt*`, `ylt*`, `is*`, `ln*`, `hs`, `yt`, `zex`) for up to 40 registered tracking numbers.
    pub async fn get_info(&self, body: Vec<TrackNumberRefV1>) -> Result<TrackInfoResponseV1, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/gettrackinfo");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Queue up to 40 registered tracking numbers for manual webhook push delivery in Tracking API v1.
    pub async fn push(&self, body: Vec<TrackNumberRefV1>) -> Result<BatchResponseV1, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/push");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Submit up to 40 tracking numbers per batch for automatic tracking in Tracking API v1 (deprecated; migrate to v2.4).
    pub async fn register(&self, body: Vec<RegisterItemV1>) -> Result<RegisterResponseV1, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/register");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Reactivate automatic tracking for up to 40 stopped tracking numbers in v1 (each number can be re-tracked once).
    pub async fn retrack(&self, body: Vec<TrackNumberRefV1>) -> Result<BatchResponseV1, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/retrack");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Stop automatic tracking for up to 40 tracking numbers in v1.
    pub async fn stop(&self, body: Vec<TrackNumberRefV1>) -> Result<BatchResponseV1, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/stoptrack");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }
}

#[derive(Debug, Clone, Default)]
pub struct TrackingListParams {
    /// Tracking number.
    pub number: Option<String>,
    /// Carrier code.
    pub carrier: Option<i64>,
    /// Register time start (UTC).
    pub register_time_from: Option<String>,
    /// Register time end (UTC).
    pub register_time_to: Option<String>,
    /// Latest tracked time start (UTC).
    pub tracking_time_from: Option<String>,
    /// Latest tracked time end (UTC).
    pub tracking_time_to: Option<String>,
    /// Latest pushed time start (UTC).
    pub push_time_from: Option<String>,
    /// Latest pushed time end (UTC).
    pub push_time_to: Option<String>,
    /// Push status: 0 = Not pushed, 1 = Success, 2 = Failure.
    pub push_state: Option<TrackListQueryV1PushState>,
    /// Tracking stopped time start (UTC).
    pub stop_time_from: Option<String>,
    /// Tracking stopped time end (UTC).
    pub stop_time_to: Option<String>,
    /// Legacy integer package status.
    pub package_state: Option<TrackInfoResponseV1DataAcceptedItemTrackE>,
    /// Tracking status: 1 = Automatic tracking, 0 = Tracking stopped.
    pub tracking_state: Option<TrackListQueryV1TrackingState>,
    /// Page number (default 1).
    pub page_no: Option<i64>,
}

#[derive(Debug, Clone, Default)]
pub struct TrackingChangeInfoParams {
    /// Registered tracking number.
    pub number: Option<String>,
    /// Carrier code.
    pub carrier: Option<i64>,
    /// Data items to update (tag and param).
    pub items: Option<ChangeInfoItemV1Items>,
}
