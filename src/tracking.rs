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

    /// Query registered tracking numbers filtered by number list (up to 200 comma-separated), carrier, upload source, package status, tracking status, push status, and UTC time windows. Returns 1 page of up to 40 records; does not initiate a carrier fetch.
    pub async fn list(&self, params: TrackingListParams) -> Result<TrackListResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/gettracklist");
        if let Some(value) = &params.number {
            req = req.json_field("number", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.carrier {
            req = req.json_field("carrier", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.data_origin {
            req = req.json_field("data_origin", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.package_status {
            req = req.json_field("package_status", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.register_time_from {
            req = req.json_field("register_time_from", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.register_time_to {
            req = req.json_field("register_time_to", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.tracking_status {
            req = req.json_field("tracking_status", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.sync_status {
            req = req.json_field("sync_status", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.track_time_from {
            req = req.json_field("track_time_from", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.track_time_to {
            req = req.json_field("track_time_to", serde_json::to_value(value)?);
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
        if let Some(value) = &params.push_status_code {
            req = req.json_field("push_status_code", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.stop_track_time_from {
            req = req.json_field("stop_track_time_from", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.stop_track_time_to {
            req = req.json_field("stop_track_time_to", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.page_no {
            req = req.json_field("page_no", serde_json::to_value(value)?);
        }
        if let Some(value) = &params.order_by {
            req = req.json_field("order_by", serde_json::to_value(value)?);
        }
        req.send().await
    }

    /// Permanently delete up to 40 registered tracking numbers from your account. Deletion cannot be undone; re-registering a deleted number consumes a new quota.
    pub async fn delete(&self, body: Vec<TrackNumberRef>) -> Result<BatchOperationResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/deletetrack");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Reassign the primary or last-mile carrier code for up to 40 actively tracked shipments. Each tracking number may change carriers at most 5 times.
    pub async fn change_carrier(&self, body: Vec<ChangeCarrierItem>) -> Result<ChangeCarrierResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/changecarrier");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Update attached registration metadata (tag, additional tracking fields, lang, translation_mode, remark, order_no, order_time) for up to 40 registered tracking numbers.
    pub async fn change_info(&self, body: Vec<ChangeInfoItem>) -> Result<BatchOperationResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/changeinfo");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Retrieve the latest standardized status, 9-stage milestone timeline, shipping addresses, timeliness metrics, misc parcel info, and full carrier event history for up to 40 registered tracking numbers. Does not initiate a new carrier fetch.
    pub async fn get_info(&self, body: Vec<TrackNumberRef>) -> Result<TrackInfoResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/gettrackinfo");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Synchronously query tracking details for 1 tracking number per request (maximum timeout: 30 seconds). Unregistered numbers are not saved to your account; registered numbers trigger a webhook if tracking data changes. Supports cacheLevel=0 (Standard, 3h cache, default, 1 quota) and cacheLevel=1 (Instant, live carrier fetch, 10 quotas). Unsupported carriers: USPS (21051), Royal Mail (11031), Australia Post (1151), Direct Freight Express (101066), DHL eCommerce US (7047), and DHL Global Forwarding (100766).
    pub async fn get_real_time_info(&self, body: Vec<RealTimeTrackItem>) -> Result<TrackInfoResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/getRealTimeTrackInfo");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Queue up to 40 registered tracking numbers for manual webhook delivery through the universal push scheduler.
    pub async fn push(&self, body: Vec<TrackNumberRef>) -> Result<BatchOperationResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/push");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Submit up to 40 tracking numbers per batch (~400,000 numbers/hour capacity) for automated background tracking. Pass all known additional fields (destination postal code, ship date, etc.) and 17TRACK automatically selects what each carrier requires.
    pub async fn register(&self, body: Vec<RegisterItem>) -> Result<RegisterResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/register");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Restart automatic background tracking for up to 40 stopped tracking numbers. Each tracking number can only be restarted once.
    pub async fn retrack(&self, body: Vec<TrackNumberRef>) -> Result<BatchOperationResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/retrack");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }

    /// Stop automatic background tracking and webhook notifications for up to 40 actively tracked shipments. Opposite of /retrack.
    pub async fn stop(&self, body: Vec<TrackNumberRef>) -> Result<BatchOperationResponse, Error> {
        let mut req = self.transport.request(reqwest::Method::POST, "/stoptrack");
        req = req.json_body(serde_json::to_value(&body)?);
        req.send().await
    }
}

#[derive(Debug, Clone, Default)]
pub struct TrackingListParams {
    /// Comma-separated tracking numbers to filter (up to 200 numbers).
    pub number: Option<String>,
    /// Filter by 17TRACK numeric carrier code.
    pub carrier: Option<i64>,
    /// Filter by upload source (Api, Manual, or Import).
    pub data_origin: Option<TrackListQueryDataOrigin>,
    /// Filter by standardized main package status.
    pub package_status: Option<LatestStatusStatus>,
    /// Filter start time for registration (UTC, e.g. 2026-01-01).
    pub register_time_from: Option<String>,
    /// Filter end time for registration (UTC, e.g. 2026-02-01).
    pub register_time_to: Option<String>,
    /// Filter by automatic tracking state (Tracking or Stopped).
    pub tracking_status: Option<TrackListQueryTrackingStatus>,
    /// Filter by latest carrier data synchronization result (true = sync successful, false = sync failed; added in v2.4).
    pub sync_status: Option<bool>,
    /// Filter start time for latest carrier tracking attempt (UTC).
    pub track_time_from: Option<String>,
    /// Filter end time for latest carrier tracking attempt (UTC).
    pub track_time_to: Option<String>,
    /// Filter start time for latest webhook push (UTC).
    pub push_time_from: Option<String>,
    /// Filter end time for latest webhook push (UTC).
    pub push_time_to: Option<String>,
    /// Filter by webhook push status (NotPushed, Success, or Failure).
    pub push_status: Option<TrackListQueryPushStatus>,
    /// Filter by HTTP status code returned by your webhook endpoint (e.g. 200).
    pub push_status_code: Option<i64>,
    /// Filter start time when automatic tracking stopped (UTC).
    pub stop_track_time_from: Option<String>,
    /// Filter end time when automatic tracking stopped (UTC).
    pub stop_track_time_to: Option<String>,
    /// Page index (40 records per page).
    pub page_no: Option<i64>,
    /// Sort order for returned tracking records.
    pub order_by: Option<TrackListQueryOrderBy>,
}
