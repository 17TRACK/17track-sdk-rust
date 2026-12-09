use std::sync::Arc;

use crate::error::Error;
use crate::models::*;
use crate::transport::{Page, Transport};

pub struct AirCargo {
    transport: Arc<Transport>,
}

impl AirCargo {
    pub(crate) fn new(transport: Arc<Transport>) -> Self {
        AirCargo { transport }
    }

    /// Query registered Air Waybills (1 page per call, 40 records per page) filtered by number, airline ICAO code, package status, auto-tracking status, push status, and timestamps. Does not initiate a new airline fetch.
    pub async fn list(&self, params: AirCargoListParams) -> Result<AwbTrackListResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/awb/v2/gettracklist");
        if let Some(value) = &params.number {
            req = req.json_field("number", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.icao {
            req = req.json_field("icao", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.register_time_from {
            req = req.json_field("register_time_from", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.register_time_to {
            req = req.json_field("register_time_to", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.track_time_from {
            req = req.json_field("track_time_from", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.track_time_to {
            req = req.json_field("track_time_to", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.tracking_status {
            req = req.json_field("tracking_status", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.push_time_from {
            req = req.json_field("push_time_from", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.push_time_to {
            req = req.json_field("push_time_to", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.push_status {
            req = req.json_field("push_status", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.stop_track_time_from {
            req = req.json_field("stop_track_time_from", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.stop_track_time_to {
            req = req.json_field("stop_track_time_to", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.package_status {
            req = req.json_field("package_status", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.order_by {
            req = req.json_field("order_by", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.page_no {
            req = req.json_field("page_no", serde_json::to_value(value)?);
        }
        req.send().await
    }

    /// Delete up to 40 registered Air Waybill numbers. Deleted waybills stop tracking and no longer trigger push notifications.
    pub async fn delete(&self, body: Vec<AwbNumberRef>) -> Result<AwbBatchResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/awb/v2/deletetrack");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Retrieve complete Air Waybill details including active latest flight, airport routes, basic AWB info, flight transport legs (`std`/`sta`/`etd`/`eta`/`atd`/`ata`/`utd`/`uta`), and airline cargo tracking events for up to 40 AWB numbers. Does not start a new query.
    pub async fn get_info(&self, body: Vec<AwbNumberRef>) -> Result<AwbTrackInfoResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/awb/v2/gettrackinfo");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Trigger an immediate `AWB_UPDATED` webhook push to your configured endpoint for up to 40 Air Waybill numbers.
    pub async fn push(&self, body: Vec<AwbNumberRef>) -> Result<AwbBatchResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/awb/v2/push");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Register up to 40 Air Waybill numbers (`3 digits + hyphen + 8 digits`, e.g. `172-56846414`) in 17TRACK's automatic tracking system. Airline is resolved automatically from the 3-digit IATA prefix.
    pub async fn register(&self, body: Vec<AwbRegisterItem>) -> Result<AwbBatchResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/awb/v2/register");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Reactivate automatic airline tracking for up to 40 stopped Air Waybill numbers. Each waybill can only be reactivated once.
    pub async fn retrack(&self, body: Vec<AwbNumberRef>) -> Result<AwbBatchResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/awb/v2/retrack");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Stop automatic airline tracking and webhook notifications for up to 40 Air Waybill numbers. Stopped waybills can be reactivated once via /retrack.
    pub async fn stop(&self, body: Vec<AwbNumberRef>) -> Result<AwbBatchResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/awb/v2/stoptrack");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }
}

#[derive(Debug, Clone, Default)]
pub struct AirCargoListParams {
    /// Air Waybill number.
    pub number: Option<String>,
    /// Airline ICAO code (e.g. QTR for Qatar Airways).
    pub icao: Option<String>,
    /// Registration start date (UTC).
    pub register_time_from: Option<String>,
    /// Registration end date (UTC).
    pub register_time_to: Option<String>,
    /// Latest tracking start date (UTC).
    pub track_time_from: Option<String>,
    /// Latest tracking end date (UTC).
    pub track_time_to: Option<String>,
    /// Auto-tracking status (Tracking or Stopped).
    pub tracking_status: Option<TrackListQueryTrackingStatus>,
    /// Latest push start date (UTC).
    pub push_time_from: Option<String>,
    /// Latest push end date (UTC).
    pub push_time_to: Option<String>,
    /// Latest webhook push status.
    pub push_status: Option<TrackListQueryPushStatus>,
    /// Stop tracking start date (UTC).
    pub stop_track_time_from: Option<String>,
    /// Stop tracking end date (UTC).
    pub stop_track_time_to: Option<String>,
    /// Air Waybill main status (7 enum values).
    pub package_status: Option<AwbTrackListQueryPackageStatus>,
    /// Result sort order.
    pub order_by: Option<TrackListQueryOrderBy>,
    /// Page index (40 records per page).
    pub page_no: Option<i64>,
}
