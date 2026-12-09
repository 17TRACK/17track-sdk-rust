use serde::{Deserialize, Serialize};

fn null_vec<'de, D, T>(deserializer: D) -> Result<Option<Vec<T>>, D::Error>
where
    D: serde::Deserializer<'de>,
    T: serde::de::DeserializeOwned,
{
    let opt: Option<Vec<serde_json::Value>> = Option::deserialize(deserializer)?;
    Ok(opt.map(|items| items.into_iter().filter_map(|value| serde_json::from_value(value).ok()).collect()))
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RegisterItemV1 {
    /// Tracking number (5-50 consecutive letters and digits).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Additional carrier-required parameter (e.g. postal code, ship date, FR-1000AA, or 1-1000000).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub extra_param: Option<String>,
    /// Optional numeric carrier code. Auto-detected for UPU/partner numbers when omitted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    /// Last-mile carrier code (UPU postal numbers only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_carrier: Option<i64>,
    /// Enable automatic carrier detection when carrier is omitted (defaults to false in v1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_detection: Option<bool>,
    /// Custom registration tag (up to 100 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RegisterResponseV1 {
    /// Error status code (0 means success).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<RegisterResponseV1Data>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RegisterResponseV1Data {
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub accepted: Option<Vec<RegisterResponseV1DataAcceptedItem>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub rejected: Option<Vec<RegisterResponseV1DataRejectedItem>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RegisterResponseV1DataAcceptedItem {
    /// Detection method: 1 = accurate detection, 2 = user-supplied, 3 = automatic guess.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RegisterResponseV1DataRejectedItem {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorDetailV1>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ErrorDetailV1 {
    /// 17TRACK negative error code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    /// Error description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackNumberRefV1 {
    /// Tracking number (5-50 consecutive letters and digits).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Carrier code. If omitted and multiple carriers exist for the same number, all records are processed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackInfoResponseV1 {
    /// Error status code (0 means success).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<TrackInfoResponseV1Data>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackInfoResponseV1Data {
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub accepted: Option<Vec<TrackInfoResponseV1DataAcceptedItem>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub rejected: Option<Vec<RegisterResponseV1DataRejectedItem>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackInfoResponseV1DataAcceptedItem {
    /// Tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Custom registration tag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Legacy v1 compact tracking structure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track: Option<TrackInfoResponseV1DataAcceptedItemTrack>,
}

/// Legacy v1 compact tracking structure.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackInfoResponseV1DataAcceptedItemTrack {
    /// First carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w1: Option<i64>,
    /// Second carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w2: Option<i64>,
    /// Origin country numeric code (country.all.json).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub b: Option<i64>,
    /// Destination country numeric code (country.all.json).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub z0: Option<EventV1>,
    /// First carrier event array (descending order).
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub z1: Option<Vec<EventV1>>,
    /// Second carrier event array (descending order).
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub z2: Option<Vec<EventV1>>,
    /// Cooperation e-commerce carrier event array (descending order).
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub z9: Option<Vec<EventV1>>,
    /// First carrier query latency in ms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ygt1: Option<i64>,
    /// Second carrier query latency in ms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ygt2: Option<i64>,
    /// Cooperation e-commerce carrier query latency in ms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ygt9: Option<i64>,
    /// Last tracking time of first carrier (2079-01-01 means invalid).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ylt1: Option<String>,
    /// Last tracking time of second carrier (2079-01-01 means invalid).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ylt2: Option<String>,
    /// Last tracking time of cooperation carrier (2079-01-01 means invalid).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ylt9: Option<String>,
    /// First carrier tracking status (0=UnableToTrack, 1=Normal, 2=NotFound, 10=WebError, 11=ProcessError, 12=ServiceError, 20-22=CacheError).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is1: Option<i64>,
    /// Second carrier tracking status (valid when w2 != 0).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is2: Option<i64>,
    /// First carrier event language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ln1: Option<String>,
    /// Second carrier event language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ln2: Option<String>,
    /// Cooperation carrier event language.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ln9: Option<String>,
    /// Hash value of the latest event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub hs: Option<i64>,
    /// Legacy integer package status (0=NotFound, 10=InTransit, 20=Expired, 30=PickUp, 35=Undelivered, 40=Delivered, 50=Alert).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub e: Option<TrackInfoResponseV1DataAcceptedItemTrackE>,
    /// Delivery transit duration (for delivered parcels; -1 means invalid).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub f: Option<i64>,
    /// Other prompt information.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub yt: Option<String>,
    /// Tracking information extension.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub zex: Option<TrackInfoResponseV1DataAcceptedItemTrackZex>,
}

/// Legacy v1 compact tracking event object.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EventV1 {
    /// Event time string (may not be ISO-formatted; handle as string).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub a: Option<String>,
    /// Location mapping (unused).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub b: Option<String>,
    /// Event location.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c: Option<String>,
    /// Event location extension.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub d: Option<String>,
    /// Event content description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub z: Option<String>,
}

/// Legacy integer package status (0=NotFound, 10=InTransit, 20=Expired, 30=PickUp, 35=Undelivered, 40=Delivered, 50=Alert).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TrackInfoResponseV1DataAcceptedItemTrackE(pub i64);

impl TrackInfoResponseV1DataAcceptedItemTrackE {
    pub const _0: TrackInfoResponseV1DataAcceptedItemTrackE = TrackInfoResponseV1DataAcceptedItemTrackE(0);
    pub const _10: TrackInfoResponseV1DataAcceptedItemTrackE = TrackInfoResponseV1DataAcceptedItemTrackE(10);
    pub const _20: TrackInfoResponseV1DataAcceptedItemTrackE = TrackInfoResponseV1DataAcceptedItemTrackE(20);
    pub const _30: TrackInfoResponseV1DataAcceptedItemTrackE = TrackInfoResponseV1DataAcceptedItemTrackE(30);
    pub const _35: TrackInfoResponseV1DataAcceptedItemTrackE = TrackInfoResponseV1DataAcceptedItemTrackE(35);
    pub const _40: TrackInfoResponseV1DataAcceptedItemTrackE = TrackInfoResponseV1DataAcceptedItemTrackE(40);
    pub const _50: TrackInfoResponseV1DataAcceptedItemTrackE = TrackInfoResponseV1DataAcceptedItemTrackE(50);
}

/// Tracking information extension.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackInfoResponseV1DataAcceptedItemTrackZex {
    /// Original shipping channel code.
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "trC")]
    pub tr_c: Option<i64>,
    /// Original tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "trN")]
    pub tr_n: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackListQueryV1 {
    /// Tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    /// Register time start (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub register_time_from: Option<String>,
    /// Register time end (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub register_time_to: Option<String>,
    /// Latest tracked time start (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_time_from: Option<String>,
    /// Latest tracked time end (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_time_to: Option<String>,
    /// Latest pushed time start (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_time_from: Option<String>,
    /// Latest pushed time end (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_time_to: Option<String>,
    /// Push status: 0 = Not pushed, 1 = Success, 2 = Failure.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_state: Option<TrackListQueryV1PushState>,
    /// Tracking stopped time start (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_time_from: Option<String>,
    /// Tracking stopped time end (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_time_to: Option<String>,
    /// Legacy integer package status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_state: Option<TrackInfoResponseV1DataAcceptedItemTrackE>,
    /// Tracking status: 1 = Automatic tracking, 0 = Tracking stopped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_state: Option<TrackListQueryV1TrackingState>,
    /// Page number (default 1).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_no: Option<i64>,
}

/// Push status: 0 = Not pushed, 1 = Success, 2 = Failure.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TrackListQueryV1PushState(pub i64);

impl TrackListQueryV1PushState {
    pub const _0: TrackListQueryV1PushState = TrackListQueryV1PushState(0);
    pub const _1: TrackListQueryV1PushState = TrackListQueryV1PushState(1);
    pub const _2: TrackListQueryV1PushState = TrackListQueryV1PushState(2);
}

/// Tracking status: 1 = Automatic tracking, 0 = Tracking stopped.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Serialize, Deserialize)]
pub struct TrackListQueryV1TrackingState(pub i64);

impl TrackListQueryV1TrackingState {
    pub const _0: TrackListQueryV1TrackingState = TrackListQueryV1TrackingState(0);
    pub const _1: TrackListQueryV1TrackingState = TrackListQueryV1TrackingState(1);
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackListResponseV1 {
    /// Error status code (0 means success).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<TrackListResponseV1Data>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackListResponseV1Data {
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub accepted: Option<Vec<TrackListResponseV1DataAcceptedItem>>,
    /// Filter condition errors.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub errors: Option<Vec<ErrorDetailV1>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackListResponseV1DataAcceptedItem {
    /// Tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// First carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w1: Option<i64>,
    /// Second carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub w2: Option<i64>,
    /// Origin country numeric code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub b: Option<i64>,
    /// Destination country numeric code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub c: Option<i64>,
    /// Integer package status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub e: Option<i64>,
    /// Register time (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rt: Option<String>,
    /// Latest tracked time (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tt: Option<String>,
    /// Latest pushed time (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pt: Option<String>,
    /// Pushed HTTP status code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ps: Option<i64>,
    /// Tracking stopped time (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub st: Option<String>,
    /// Stop reason: 1 = Expiration rules, 2 = API request, 3 = Manual operation, 4 = Invalid carrier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sr: Option<i64>,
    /// Whether re-track has been used.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ir: Option<bool>,
    /// Tracking status (true = tracking, false = stopped).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ts: Option<bool>,
    /// Carrier modification count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mc: Option<i64>,
    /// Custom tag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BatchResponseV1 {
    /// Error status code (0 means success).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<BatchResponseV1Data>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BatchResponseV1Data {
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub accepted: Option<Vec<TrackNumberRefV1>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub rejected: Option<Vec<RegisterResponseV1DataRejectedItem>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChangeCarrierItemV1 {
    /// Registered tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Old carrier code (required when multiple carriers share the same number).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier_old: Option<i64>,
    /// New carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier_new: Option<i64>,
    /// Old last-mile carrier code (postal logistics only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_carrier_old: Option<i64>,
    /// New last-mile carrier code (postal logistics only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_carrier_new: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChangeInfoItemV1 {
    /// Registered tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    /// Data items to update (tag and param).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<ChangeInfoItemV1Items>,
}

/// Data items to update (tag and param).
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChangeInfoItemV1Items {
    /// Custom tag (up to 100 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Additional tracking parameter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DeleteTrackItemV1 {
    /// Registered tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
}
