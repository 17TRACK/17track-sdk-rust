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
pub struct RegisterItem {
    /// Shipment tracking number (5-50 consecutive letters, digits, or hyphens).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Language code for logistics event descriptions (carrier official multilingual support or 32 third-party translation languages, e.g. en, zh-hans, de).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Fallback behavior when lang is not officially supported by the carrier: Denied (fail registration), UseDefaultLang (default, use carrier default language), or UseThirdPartyServices (use 3rd-party translation; consumes 1 extra quota upon first successful translation per number and language).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translation_mode: Option<RegisterItemTranslationMode>,
    /// Recipient email address (up to 250 characters). When email notifications are enabled, status updates are sent here.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Merchant order number (3-50 characters: letters, digits, or hyphens).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_no: Option<String>,
    /// Order placed timestamp used to compute scan performance (e.g. 2026/01/15).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_time: Option<String>,
    /// Optional 17TRACK numeric carrier code (e.g. 3011 for China Post, 100001 for DHL, 21051 for USPS). Auto-detected if omitted; returns -18019903 if unidentifiable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    /// Optional last-mile destination carrier code (UPU postal numbers only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_carrier: Option<i64>,
    /// Enable automatic carrier detection (true by default). Ignored if a valid carrier code is supplied.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub auto_detection: Option<bool>,
    /// Origin country code in ISO 3166-1 alpha-2 format. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_country: Option<String>,
    /// Shipping date in YYYY/MM/DD format. Additional field required by some carriers to retrieve tracking details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_date: Option<String>,
    /// Destination postal code. Additional field required by some carriers to retrieve tracking details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_postal_code: Option<String>,
    /// Destination country code in ISO 3166-1 alpha-2 format. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_country: Option<String>,
    /// Destination city name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_city: Option<String>,
    /// Shipper name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipper: Option<String>,
    /// Consignee name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consignee: Option<String>,
    /// Last 4 digits of the shipper's or recipient's phone number. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number_last_4: Option<String>,
    /// Full phone number of the shipper or recipient. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Brazilian Individual Taxpayer Registry (CPF) or National Registry of Legal Entities (CNPJ). Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpf_or_cnpj: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub special_tracking_info: Option<SpecialTrackingInfo>,
    /// Custom tag for notes or internal order correlation (up to 100 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Custom remark describing the shipment (up to 1,000 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
}

/// Fallback behavior when lang is not officially supported by the carrier: Denied (fail registration), UseDefaultLang (default, use carrier default language), or UseThirdPartyServices (use 3rd-party translation; consumes 1 extra quota upon first successful translation per number and language).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum RegisterItemTranslationMode {
    #[serde(rename = "Denied")]
    Denied,
    #[serde(rename = "UseDefaultLang")]
    UseDefaultLang,
    #[serde(rename = "UseThirdPartyServices")]
    UseThirdPartyServices,
    /// A value the SDK does not yet know about.
    #[serde(other)]
    Unknown,
}

/// Carrier-specific query channel selector and value required by certain carriers with multiple lookup modes.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SpecialTrackingInfo {
    /// Available query channel type provided by the carrier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number_type: Option<String>,
    /// Parameter value corresponding to the chosen query channel.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub parameter: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RegisterResponse {
    /// 0 indicates request succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<RegisterResponseData>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RegisterResponseData {
    /// Tracking numbers successfully accepted for registration.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub accepted: Option<Vec<AcceptedItem>>,
    /// Tracking numbers rejected with per-item error codes.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub rejected: Option<Vec<RejectedItem>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AcceptedItem {
    /// Carrier identification origin: 1 = accurately detected or corrected by 17TRACK, 2 = user-supplied valid carrier code, 3 = auto-detected best guess.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<i64>,
    /// Registered tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Confirmed 17TRACK numeric carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    /// Custom tag attached during registration.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Recipient email for status change notifications.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Translating language code assigned to the shipment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RejectedItem {
    /// Tracking number that failed processing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Numeric carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<ErrorDetail>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ErrorDetail {
    /// 17TRACK negative error code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    /// Human-readable error explanation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackNumberRef {
    /// Registered tracking number (5-50 consecutive letters, digits, or hyphens).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Optional 17TRACK numeric carrier code. If omitted and multiple carriers are registered under the same number, all matching records are processed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackInfoResponse {
    /// 0 indicates request succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<TrackInfoResponseData>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackInfoResponseData {
    /// Tracking details for successfully processed numbers.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub accepted: Option<Vec<TrackInfoDetail>>,
    /// Tracking numbers rejected with per-item error details.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub rejected: Option<Vec<RejectedItem>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackInfoDetail {
    /// Tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// 17TRACK numeric carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    /// Legacy additional parameter retained for backward compatibility.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param: Option<String>,
    /// Configured translation language code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Origin country code in ISO 3166-1 alpha-2 format. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_country: Option<String>,
    /// Shipping date in YYYY/MM/DD format. Additional field required by some carriers to retrieve tracking details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_date: Option<String>,
    /// Destination postal code. Additional field required by some carriers to retrieve tracking details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_postal_code: Option<String>,
    /// Destination country code in ISO 3166-1 alpha-2 format. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_country: Option<String>,
    /// Destination city name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_city: Option<String>,
    /// Shipper name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipper: Option<String>,
    /// Consignee name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consignee: Option<String>,
    /// Last 4 digits of the shipper's or recipient's phone number. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number_last_4: Option<String>,
    /// Full phone number of the shipper or recipient. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Brazilian Individual Taxpayer Registry (CPF) or National Registry of Legal Entities (CNPJ). Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpf_or_cnpj: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub special_tracking_info: Option<SpecialTrackingInfo>,
    /// Custom tag attached to the shipment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Normalized shipment tracking payload.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_info: Option<TrackInfoDetailTrackInfo>,
}

/// Normalized shipment tracking payload.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackInfoDetailTrackInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_info: Option<ShippingInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_status: Option<LatestStatus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_event: Option<TrackEvent>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_metrics: Option<TimeMetrics>,
    /// Ordered set of 9 shipping lifecycle milestones.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub milestone: Option<Vec<MilestoneItem>>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub misc_info: Option<MiscInfo>,
    /// Carrier-level tracking records and event histories.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking: Option<TrackInfoDetailTrackInfoTracking>,
}

/// Origin and destination location details.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ShippingInfo {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipper_address: Option<AddressInfo>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipient_address: Option<AddressInfo>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AddressInfo {
    /// Country or region code in uppercase ISO 3166-1 alpha-2 format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
    /// State or province.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub state: Option<String>,
    /// City name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub city: Option<String>,
    /// Street address.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub street: Option<String>,
    /// Postal or ZIP code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub postal_code: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub coordinates: Option<GeoCoordinates>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct GeoCoordinates {
    /// Longitude coordinate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub longitude: Option<String>,
    /// Latitude coordinate.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latitude: Option<String>,
}

/// Latest standardized package status and sub-status.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LatestStatus {
    /// Standardized main package status (9 enum values).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<LatestStatusStatus>,
    /// Granular package sub-status explaining the current main status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub_status: Option<LatestStatusSubStatus>,
    /// Optional human-readable status description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub_status_descr: Option<String>,
}

/// Standardized main package status (9 enum values).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LatestStatusStatus {
    #[serde(rename = "NotFound")]
    NotFound,
    #[serde(rename = "InfoReceived")]
    InfoReceived,
    #[serde(rename = "InTransit")]
    InTransit,
    #[serde(rename = "Expired")]
    Expired,
    #[serde(rename = "AvailableForPickup")]
    AvailableForPickup,
    #[serde(rename = "OutForDelivery")]
    OutForDelivery,
    #[serde(rename = "DeliveryFailure")]
    DeliveryFailure,
    #[serde(rename = "Delivered")]
    Delivered,
    #[serde(rename = "Exception")]
    Exception,
    /// A value the SDK does not yet know about.
    #[serde(other)]
    Unknown,
}

/// Granular package sub-status explaining the current main status.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum LatestStatusSubStatus {
    #[serde(rename = "NotFound_Other")]
    NotFoundOther,
    #[serde(rename = "NotFound_InvalidCode")]
    NotFoundInvalidCode,
    #[serde(rename = "InfoReceived")]
    InfoReceived,
    #[serde(rename = "InTransit_PickedUp")]
    InTransitPickedUp,
    #[serde(rename = "InTransit_Other")]
    InTransitOther,
    #[serde(rename = "InTransit_Departure")]
    InTransitDeparture,
    #[serde(rename = "InTransit_Arrival")]
    InTransitArrival,
    #[serde(rename = "InTransit_CustomsProcessing")]
    InTransitCustomsProcessing,
    #[serde(rename = "InTransit_CustomsReleased")]
    InTransitCustomsReleased,
    #[serde(rename = "InTransit_CustomsRequiringInformation")]
    InTransitCustomsRequiringInformation,
    #[serde(rename = "Expired_Other")]
    ExpiredOther,
    #[serde(rename = "AvailableForPickup_Other")]
    AvailableForPickupOther,
    #[serde(rename = "OutForDelivery_Other")]
    OutForDeliveryOther,
    #[serde(rename = "DeliveryFailure_Other")]
    DeliveryFailureOther,
    #[serde(rename = "DeliveryFailure_NoBody")]
    DeliveryFailureNoBody,
    #[serde(rename = "DeliveryFailure_Security")]
    DeliveryFailureSecurity,
    #[serde(rename = "DeliveryFailure_Rejected")]
    DeliveryFailureRejected,
    #[serde(rename = "DeliveryFailure_InvalidAddress")]
    DeliveryFailureInvalidAddress,
    #[serde(rename = "Delivered_Other")]
    DeliveredOther,
    #[serde(rename = "Exception_Other")]
    ExceptionOther,
    #[serde(rename = "Exception_Returning")]
    ExceptionReturning,
    #[serde(rename = "Exception_Returned")]
    ExceptionReturned,
    #[serde(rename = "Exception_NoBody")]
    ExceptionNoBody,
    #[serde(rename = "Exception_Security")]
    ExceptionSecurity,
    #[serde(rename = "Exception_Damage")]
    ExceptionDamage,
    #[serde(rename = "Exception_Rejected")]
    ExceptionRejected,
    #[serde(rename = "Exception_Delayed")]
    ExceptionDelayed,
    #[serde(rename = "Exception_Lost")]
    ExceptionLost,
    #[serde(rename = "Exception_Destroyed")]
    ExceptionDestroyed,
    #[serde(rename = "Exception_Cancel")]
    ExceptionCancel,
    /// A value the SDK does not yet know about.
    #[serde(other)]
    Unknown,
}

/// Single carrier tracking event.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackEvent {
    /// Event timestamp in ISO-8601 format with carrier local timezone (falls back to raw time if unparseable).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_iso: Option<String>,
    /// Event timestamp converted to UTC (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_utc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_raw: Option<TimeRaw>,
    /// Original carrier event description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description_translation: Option<DescriptionTranslation>,
    /// Event location text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub location: Option<String>,
    /// Milestone stage mapped to this event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stage: Option<String>,
    /// Standardized sub-status associated with this event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sub_status: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub address: Option<AddressInfo>,
}

/// Original un-normalized date, time, and timezone provided by the carrier.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TimeRaw {
    /// Date string in YYYY-MM-DD format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Time string in HH:MM:SS format.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time: Option<String>,
    /// Timezone offset (null if not supplied by carrier; if null while time_iso is valid, 17TRACK inferred the timezone).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub timezone: Option<String>,
}

/// Translated event description node.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct DescriptionTranslation {
    /// Translation language code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Translated event description text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
}

/// Transit timeliness metrics and estimated delivery window.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TimeMetrics {
    /// Days elapsed from first event to delivery (or current date if undelivered).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_after_order: Option<i64>,
    /// Transit duration in days calculated from pickup or first post-InfoReceived event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_of_transit: Option<i64>,
    /// Total transit days for delivered shipments (0 for non-delivered shipments).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_of_transit_done: Option<i64>,
    /// Days elapsed since the latest event (0 for delivered, returned, or not-found packages).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_after_last_update: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub estimated_delivery_date: Option<EstimatedDeliveryDate>,
}

/// Estimated delivery date window.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct EstimatedDeliveryDate {
    /// Provider of the estimated delivery range: Official (carrier-provided), 17TRACK (predicted by 17TRACK), or null.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source: Option<String>,
    /// Earliest estimated delivery timestamp (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub from: Option<String>,
    /// Latest estimated delivery timestamp (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub to: Option<String>,
}

/// Key shipping lifecycle milestone node.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MilestoneItem {
    /// Milestone stage name (InfoReceived, PickedUp, Departure, Arrival, AvailableForPickup, OutForDelivery, Delivered, Returning, Returned).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key_stage: Option<MilestoneItemKeyStage>,
    /// Stage timestamp in ISO-8601 local timezone format (null if not yet reached).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_iso: Option<String>,
    /// Stage timestamp in UTC format (null if not yet reached).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_utc: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub time_raw: Option<TimeRaw>,
}

/// Milestone stage name (InfoReceived, PickedUp, Departure, Arrival, AvailableForPickup, OutForDelivery, Delivered, Returning, Returned).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum MilestoneItemKeyStage {
    #[serde(rename = "InfoReceived")]
    InfoReceived,
    #[serde(rename = "PickedUp")]
    PickedUp,
    #[serde(rename = "Departure")]
    Departure,
    #[serde(rename = "Arrival")]
    Arrival,
    #[serde(rename = "AvailableForPickup")]
    AvailableForPickup,
    #[serde(rename = "OutForDelivery")]
    OutForDelivery,
    #[serde(rename = "Delivered")]
    Delivered,
    #[serde(rename = "Returning")]
    Returning,
    #[serde(rename = "Returned")]
    Returned,
    /// A value the SDK does not yet know about.
    #[serde(other)]
    Unknown,
}

/// Supplementary physical parcel metadata and last-mile carrier references.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct MiscInfo {
    /// Package risk factor score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub risk_factor: Option<i64>,
    /// Carrier service level or product name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_type: Option<String>,
    /// Original weight string reported by the carrier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_raw: Option<String>,
    /// Weight normalized to kilograms.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_kg: Option<String>,
    /// Total parcel piece count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pieces: Option<String>,
    /// Package dimensions (length x width x height, typically in cm).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub dimensions: Option<String>,
    /// Customer account or consignment identifier.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub customer_number: Option<String>,
    /// Carrier reference number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub reference_number: Option<String>,
    /// Last-mile destination carrier tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_number: Option<String>,
    /// Last-mile destination carrier name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_provider: Option<String>,
    /// Last-mile destination carrier numeric code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub local_key: Option<i64>,
}

/// Carrier-level tracking records and event histories.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackInfoDetailTrackInfoTracking {
    /// Hash across all providers' events for change detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub providers_hash: Option<i64>,
    /// Carriers participating in the shipment. For postal shipments, providers[0] and providers[1] represent origin/destination carriers.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub providers: Option<Vec<ProviderTracking>>,
}

/// Carrier-specific tracking channel and event timeline.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProviderTracking {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider: Option<ProviderMeta>,
    /// Carrier service type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub service_type: Option<String>,
    /// Latest data synchronization status with the carrier (Success or Failure).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_sync_status: Option<ProviderTrackingLatestSyncStatus>,
    /// UTC timestamp of the latest synchronization attempt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_sync_time: Option<String>,
    /// Carrier's current tracking event language code (null if undetermined).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_lang: Option<String>,
    /// Official carrier notice or explanation for tracking anomalies (added in v2.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provider_tips: Option<String>,
    /// Hash computed over this provider's events array for change detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub events_hash: Option<i64>,
    /// Tracking events returned by this carrier in reverse chronological order.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub events: Option<Vec<TrackEvent>>,
}

/// Carrier metadata.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ProviderMeta {
    /// 17TRACK numeric carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub key: Option<i64>,
    /// Carrier name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Carrier display alias.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub alias: Option<String>,
    /// Carrier customer support phone number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tel: Option<String>,
    /// Carrier official website URL.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub homepage: Option<String>,
    /// Carrier country code (ISO 3166-1 alpha-2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub country: Option<String>,
}

/// Latest data synchronization status with the carrier (Success or Failure).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum ProviderTrackingLatestSyncStatus {
    #[serde(rename = "Success")]
    Success,
    #[serde(rename = "Failure")]
    Failure,
    /// A value the SDK does not yet know about.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RealTimeTrackItem {
    /// Tracking number to query synchronously (strictly 1 tracking number per request).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Optional 17TRACK numeric carrier code. Auto-detected if omitted; returns -18019903 if unidentifiable.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    /// Optional last-mile destination carrier code (UPU postal numbers only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_carrier: Option<i64>,
    /// Origin country code in ISO 3166-1 alpha-2 format. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_country: Option<String>,
    /// Shipping date in YYYY/MM/DD format. Additional field required by some carriers to retrieve tracking details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_date: Option<String>,
    /// Destination postal code. Additional field required by some carriers to retrieve tracking details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_postal_code: Option<String>,
    /// Destination country code in ISO 3166-1 alpha-2 format. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_country: Option<String>,
    /// Destination city name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_city: Option<String>,
    /// Shipper name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipper: Option<String>,
    /// Consignee name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consignee: Option<String>,
    /// Last 4 digits of the shipper's or recipient's phone number. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number_last_4: Option<String>,
    /// Full phone number of the shipper or recipient. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Brazilian Individual Taxpayer Registry (CPF) or National Registry of Legal Entities (CNPJ). Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpf_or_cnpj: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub special_tracking_info: Option<SpecialTrackingInfo>,
    /// Query freshness mode: 0 = Standard (default, returns carrier tracking data cached within the past 3 hours, 1 quota); 1 = Instant (triggers an immediate live carrier fetch, 10 quotas).
    #[serde(default, skip_serializing_if = "Option::is_none", rename = "cacheLevel")]
    pub cache_level: Option<i32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackListQuery {
    /// Comma-separated tracking numbers to filter (up to 200 numbers).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Filter by 17TRACK numeric carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    /// Filter by upload source (Api, Manual, or Import).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_origin: Option<TrackListQueryDataOrigin>,
    /// Filter by standardized main package status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_status: Option<LatestStatusStatus>,
    /// Filter start time for registration (UTC, e.g. 2026-01-01).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub register_time_from: Option<String>,
    /// Filter end time for registration (UTC, e.g. 2026-02-01).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub register_time_to: Option<String>,
    /// Filter by automatic tracking state (Tracking or Stopped).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_status: Option<TrackListQueryTrackingStatus>,
    /// Filter by latest carrier data synchronization result (true = sync successful, false = sync failed; added in v2.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sync_status: Option<bool>,
    /// Filter start time for latest carrier tracking attempt (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_time_from: Option<String>,
    /// Filter end time for latest carrier tracking attempt (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_time_to: Option<String>,
    /// Filter start time for latest webhook push (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_time_from: Option<String>,
    /// Filter end time for latest webhook push (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_time_to: Option<String>,
    /// Filter by webhook push status (NotPushed, Success, or Failure).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_status: Option<TrackListQueryPushStatus>,
    /// Filter by HTTP status code returned by your webhook endpoint (e.g. 200).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_status_code: Option<i64>,
    /// Filter start time when automatic tracking stopped (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_track_time_from: Option<String>,
    /// Filter end time when automatic tracking stopped (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_track_time_to: Option<String>,
    /// Page index (40 records per page).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_no: Option<i64>,
    /// Sort order for returned tracking records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_by: Option<TrackListQueryOrderBy>,
}

/// Filter by upload source (Api, Manual, or Import).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TrackListQueryDataOrigin {
    #[serde(rename = "Api")]
    Api,
    #[serde(rename = "Manual")]
    Manual,
    #[serde(rename = "Import")]
    Import,
    /// A value the SDK does not yet know about.
    #[serde(other)]
    Unknown,
}

/// Filter by automatic tracking state (Tracking or Stopped).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TrackListQueryTrackingStatus {
    #[serde(rename = "Tracking")]
    Tracking,
    #[serde(rename = "Stopped")]
    Stopped,
    /// A value the SDK does not yet know about.
    #[serde(other)]
    Unknown,
}

/// Filter by webhook push status (NotPushed, Success, or Failure).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TrackListQueryPushStatus {
    #[serde(rename = "NotPushed")]
    NotPushed,
    #[serde(rename = "Success")]
    Success,
    #[serde(rename = "Failure")]
    Failure,
    /// A value the SDK does not yet know about.
    #[serde(other)]
    Unknown,
}

/// Sort order for returned tracking records.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TrackListQueryOrderBy {
    #[serde(rename = "RegisterTimeAsc")]
    RegisterTimeAsc,
    #[serde(rename = "RegisterTimeDesc")]
    RegisterTimeDesc,
    #[serde(rename = "PushTimeAsc")]
    PushTimeAsc,
    #[serde(rename = "PushTimeDesc")]
    PushTimeDesc,
    #[serde(rename = "TrackTimeAsc")]
    TrackTimeAsc,
    #[serde(rename = "TrackTimeDesc")]
    TrackTimeDesc,
    /// A value the SDK does not yet know about.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackListResponse {
    /// Pagination metadata.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<TrackListResponsePage>,
    /// 0 indicates request succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<TrackListResponseData>,
}

/// Pagination metadata.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackListResponsePage {
    /// Total matching records.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_total: Option<i64>,
    /// Total page count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_total: Option<i64>,
    /// Current page index.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_no: Option<i64>,
    /// Records per page (default 40, maximum 40).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackListResponseData {
    /// Matching tracking records on the requested page.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub accepted: Option<Vec<TrackListItem>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TrackListItem {
    /// Tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Legacy additional parameter retained for backward compatibility.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param: Option<String>,
    /// Type of legacy additional tracking parameter.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub param_type: Option<TrackListItemParamType>,
    /// Origin country code in ISO 3166-1 alpha-2 format. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_country: Option<String>,
    /// Shipping date in YYYY/MM/DD format. Additional field required by some carriers to retrieve tracking details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_date: Option<String>,
    /// Destination postal code. Additional field required by some carriers to retrieve tracking details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_postal_code: Option<String>,
    /// Destination country code in ISO 3166-1 alpha-2 format. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_country: Option<String>,
    /// Destination city name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_city: Option<String>,
    /// Shipper name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipper: Option<String>,
    /// Consignee name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consignee: Option<String>,
    /// Last 4 digits of the shipper's or recipient's phone number. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number_last_4: Option<String>,
    /// Full phone number of the shipper or recipient. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Brazilian Individual Taxpayer Registry (CPF) or National Registry of Legal Entities (CNPJ). Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpf_or_cnpj: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub special_tracking_info: Option<SpecialTrackingInfo>,
    /// Upload source (Api, Manual, or Import).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_origin: Option<TrackListQueryDataOrigin>,
    /// 17TRACK numeric carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    /// Last-mile carrier code (0 if unset).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_carrier: Option<i64>,
    /// Standardized main package status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_status: Option<LatestStatusStatus>,
    /// Origin country code (ISO 3166-1 alpha-2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipping_country: Option<String>,
    /// Destination country code (ISO 3166-1 alpha-2).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub recipient_country: Option<String>,
    /// UTC registration timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub register_time: Option<String>,
    /// Current automatic tracking state (Tracking or Stopped).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_status: Option<TrackListQueryTrackingStatus>,
    /// Latest carrier data synchronization status (true = successful, false = failed; added in v2.4).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sync_status: Option<bool>,
    /// UTC timestamp of the latest tracking attempt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_time: Option<String>,
    /// UTC timestamp of the latest webhook push.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_time: Option<String>,
    /// Latest webhook push status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_status: Option<TrackListQueryPushStatus>,
    /// HTTP status code returned by the webhook endpoint.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_status_code: Option<i64>,
    /// UTC timestamp when automatic tracking stopped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_track_time: Option<String>,
    /// Reason automatic tracking stopped (Expired, ByRequest, or InvalidCarrier).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_track_reason: Option<TrackListItemStopTrackReason>,
    /// Whether the tracking number has been re-tracked.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_retracked: Option<bool>,
    /// Number of times the carrier was changed (maximum 5).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier_change_count: Option<i64>,
    /// Custom tag attached to the shipment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Associated order number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_no: Option<String>,
    /// Order placed timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_time: Option<String>,
    /// Recipient notification email.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub email: Option<String>,
    /// Translation language code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Custom shipment remark.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
    /// Timestamp of the latest carrier event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_event_time: Option<String>,
    /// Description text of the latest carrier event.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_event_info: Option<String>,
    /// Order transit duration in days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_after_order: Option<i64>,
    /// Days elapsed without a new tracking update.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_after_last_update: Option<i64>,
    /// Transit duration in days.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_of_transit: Option<i64>,
    /// Total delivery duration in days for delivered shipments (0 otherwise).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub days_of_transit_done: Option<i64>,
    /// Delivery timestamp in UTC (exact API property name: delievery_time).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub delievery_time: Option<String>,
    /// Carrier pickup timestamp (empty string if carrier event description is incomplete).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pickup_time: Option<String>,
}

/// Type of legacy additional tracking parameter.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TrackListItemParamType {
    #[serde(rename = "None")]
    None,
    #[serde(rename = "PostalCode")]
    PostalCode,
    #[serde(rename = "PhoneLast4Digits")]
    PhoneLast4Digits,
    #[serde(rename = "CountryPostalCode")]
    CountryPostalCode,
    #[serde(rename = "OriginOffice")]
    OriginOffice,
    #[serde(rename = "Client")]
    Client,
    /// A value the SDK does not yet know about.
    #[serde(other)]
    Unknown,
}

/// Reason automatic tracking stopped (Expired, ByRequest, or InvalidCarrier).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum TrackListItemStopTrackReason {
    #[serde(rename = "Expired")]
    Expired,
    #[serde(rename = "ByRequest")]
    ByRequest,
    #[serde(rename = "InvalidCarrier")]
    InvalidCarrier,
    /// A value the SDK does not yet know about.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BatchOperationResponse {
    /// 0 indicates request succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<BatchOperationResponseData>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct BatchOperationResponseData {
    /// Items accepted and processed successfully.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub accepted: Option<Vec<TrackNumberRef>>,
    /// Items that failed processing.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub rejected: Option<Vec<RejectedItem>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChangeCarrierItem {
    /// Registered tracking number to reassign.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Existing carrier code to replace. Required only when multiple carriers are registered under the same tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier_old: Option<i64>,
    /// New 17TRACK numeric carrier code to bind.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier_new: Option<i64>,
    /// Existing last-mile carrier code to replace (UPU postal services only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_carrier_old: Option<i64>,
    /// New last-mile carrier code to bind (UPU postal services only).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_carrier_new: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChangeCarrierResponse {
    /// 0 indicates request succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<ChangeCarrierResponseData>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChangeCarrierResponseData {
    /// Tracking numbers whose carrier binding was updated.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub accepted: Option<Vec<ChangeCarrierAcceptedItem>>,
    /// Tracking numbers that failed carrier update.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub rejected: Option<Vec<RejectedItem>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChangeCarrierAcceptedItem {
    /// Tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Updated numeric carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    /// Updated last-mile carrier code (0 if unset).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub final_carrier: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChangeInfoItem {
    /// Registered tracking number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// 17TRACK numeric carrier code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub items: Option<ChangeInfoFields>,
}

/// Set of supplementary fields to update on a registered shipment.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ChangeInfoFields {
    /// Custom tag (up to 100 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    /// Origin country code in ISO 3166-1 alpha-2 format. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_country: Option<String>,
    /// Shipping date in YYYY/MM/DD format. Additional field required by some carriers to retrieve tracking details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ship_date: Option<String>,
    /// Destination postal code. Additional field required by some carriers to retrieve tracking details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_postal_code: Option<String>,
    /// Destination country code in ISO 3166-1 alpha-2 format. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_country: Option<String>,
    /// Destination city name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_city: Option<String>,
    /// Shipper name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipper: Option<String>,
    /// Consignee name. Helps 17TRACK enhance tracking accuracy and carrier auto-detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consignee: Option<String>,
    /// Last 4 digits of the shipper's or recipient's phone number. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number_last_4: Option<String>,
    /// Full phone number of the shipper or recipient. Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub phone_number: Option<String>,
    /// Brazilian Individual Taxpayer Registry (CPF) or National Registry of Legal Entities (CNPJ). Additional field required by some carriers.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cpf_or_cnpj: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub special_tracking_info: Option<SpecialTrackingInfo>,
    /// Target translation language code for logistics events.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub lang: Option<String>,
    /// Fallback translation behavior when the carrier does not officially support lang (Denied, UseDefaultLang, or UseThirdPartyServices).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub translation_mode: Option<RegisterItemTranslationMode>,
    /// Custom shipment remark (up to 1,000 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub remark: Option<String>,
    /// Merchant order number (3-50 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_no: Option<String>,
    /// Order placed date (e.g. 2026/01/15).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_time: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuotaResponse {
    /// 0 indicates request succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<QuotaResponseData>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct QuotaResponseData {
    /// Current total quota allocated to the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quota_total: Option<i64>,
    /// Total quota consumed so far.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quota_used: Option<i64>,
    /// Remaining usable tracking quota.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub quota_remain: Option<i64>,
    /// Tracking quota consumed today.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub today_used: Option<i64>,
    /// User-configured daily tracking quota limit (0 means no limit).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_track_daily: Option<i64>,
    /// Free email notification quota allocated to the account.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free_email_quota: Option<i64>,
    /// Email notification quota consumed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub free_email_quotaused: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbRegisterItem {
    /// Standard 11-digit Air Waybill number (`3 digits + hyphen + 8 digits`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Optional custom order reference (up to 100 characters).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbBatchResponse {
    /// 0 indicates request succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<AwbBatchResponseData>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbBatchResponseData {
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub accepted: Option<Vec<AwbAcceptedItem>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub rejected: Option<Vec<AwbRejectedItem>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbAcceptedItem {
    /// Air Waybill number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Custom tag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbRejectedItem {
    /// Rejected Air Waybill number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub error: Option<AwbErrorDetail>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbErrorDetail {
    /// Air Cargo error code (e.g. -18019602).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    /// Error explanation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub message: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackListQuery {
    /// Air Waybill number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Airline ICAO code (e.g. QTR for Qatar Airways).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icao: Option<String>,
    /// Registration start date (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub register_time_from: Option<String>,
    /// Registration end date (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub register_time_to: Option<String>,
    /// Latest tracking start date (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_time_from: Option<String>,
    /// Latest tracking end date (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_time_to: Option<String>,
    /// Auto-tracking status (Tracking or Stopped).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_status: Option<TrackListQueryTrackingStatus>,
    /// Latest push start date (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_time_from: Option<String>,
    /// Latest push end date (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_time_to: Option<String>,
    /// Latest webhook push status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_status: Option<TrackListQueryPushStatus>,
    /// Stop tracking start date (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_track_time_from: Option<String>,
    /// Stop tracking end date (UTC).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_track_time_to: Option<String>,
    /// Air Waybill main status (7 enum values).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_status: Option<AwbTrackListQueryPackageStatus>,
    /// Result sort order.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub order_by: Option<TrackListQueryOrderBy>,
    /// Page index (40 records per page).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_no: Option<i64>,
}

/// Air Waybill main status (7 enum values).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AwbTrackListQueryPackageStatus {
    #[serde(rename = "NotFound")]
    NotFound,
    #[serde(rename = "Booked")]
    Booked,
    #[serde(rename = "Received")]
    Received,
    #[serde(rename = "InTransit")]
    InTransit,
    #[serde(rename = "Arrived")]
    Arrived,
    #[serde(rename = "Notified")]
    Notified,
    #[serde(rename = "Delivered")]
    Delivered,
    /// A value the SDK does not yet know about.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackListResponse {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page: Option<AwbTrackListResponsePage>,
    /// 0 indicates request succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<AwbTrackListResponseData>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackListResponsePage {
    /// Total matching waybills.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data_total: Option<i64>,
    /// Total pages.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_total: Option<i64>,
    /// Current page index.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_no: Option<i64>,
    /// Records per page (40).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub page_size: Option<i64>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackListResponseData {
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub accepted: Option<Vec<AwbTrackListItem>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackListItem {
    /// Air Waybill number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// Airline ICAO code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icao: Option<String>,
    /// Departure airport or city name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// Departure airport IATA code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_iata: Option<String>,
    /// Arrival airport or city name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    /// Arrival airport IATA code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_iata: Option<String>,
    /// Number of cargo pieces.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pieces: Option<String>,
    /// Cargo weight with unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<String>,
    /// Cargo volume.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,
    /// Split shipment indicator.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_house_awb: Option<String>,
    /// Registration UTC timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub register_time: Option<String>,
    /// Auto-tracking status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tracking_status: Option<TrackListQueryTrackingStatus>,
    /// Air Waybill main status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub package_status: Option<AwbTrackListQueryPackageStatus>,
    /// Latest tracking UTC timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_time: Option<String>,
    /// Latest push UTC timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_time: Option<String>,
    /// Latest push status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_status: Option<String>,
    /// Webhook HTTP status code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub push_status_code: Option<i64>,
    /// Stop tracking UTC timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_track_time: Option<String>,
    /// Reason auto-tracking stopped.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_track_reason: Option<TrackListItemStopTrackReason>,
    /// Whether tracking has been restarted.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_retracked: Option<bool>,
    /// User-defined custom tag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbNumberRef {
    /// Air Waybill number (`3 digits + hyphen + 8 digits`).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackInfoResponse {
    /// 0 indicates request succeeded.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub code: Option<i64>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub data: Option<AwbTrackInfoResponseData>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackInfoResponseData {
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub accepted: Option<Vec<AwbTrackInfoDetail>>,
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub rejected: Option<Vec<AwbRejectedItem>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackInfoDetail {
    /// Air Waybill number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub number: Option<String>,
    /// 17TRACK numeric airline code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub carrier: Option<i64>,
    /// Airline ICAO code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub icao: Option<String>,
    /// Custom tag.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tag: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub track_info: Option<AwbTrackInfoDetailTrackInfo>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackInfoDetailTrackInfo {
    /// Active flight summary and airport routing.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub active: Option<AwbTrackInfoDetailTrackInfoActive>,
    /// Full shipment synchronization status, basic AWB info, flight segments, and tracking events.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipment: Option<AwbTrackInfoDetailTrackInfoShipment>,
}

/// Active flight summary and airport routing.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackInfoDetailTrackInfoActive {
    /// Current or most recent flight leg.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_flight: Option<AwbTrackInfoDetailTrackInfoActiveLatestFlight>,
    /// Whether the shipment is split (House AWB).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub is_house_awb: Option<bool>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flight_routes: Option<AwbTrackInfoDetailTrackInfoActiveFlightRoutes>,
}

/// Current or most recent flight leg.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackInfoDetailTrackInfoActiveLatestFlight {
    /// Flight number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flight_no: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub departure: Option<AwbFlightTimestamp>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub arrived: Option<AwbFlightTimestamp>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbFlightTimestamp {
    /// Key time type: STD, STA, ETD, ETA, ATD, ATA, UTD, or UTA.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date_type: Option<AwbFlightTimestampDateType>,
    /// Flight departure or arrival timestamp (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
}

/// Key time type: STD, STA, ETD, ETA, ATD, ATA, UTD, or UTA.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub enum AwbFlightTimestampDateType {
    #[serde(rename = "STD")]
    Std,
    #[serde(rename = "STA")]
    Sta,
    #[serde(rename = "ETD")]
    Etd,
    #[serde(rename = "ETA")]
    Eta,
    #[serde(rename = "ATD")]
    Atd,
    #[serde(rename = "ATA")]
    Ata,
    #[serde(rename = "UTD")]
    Utd,
    #[serde(rename = "UTA")]
    Uta,
    /// A value the SDK does not yet know about.
    #[serde(other)]
    Unknown,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackInfoDetailTrackInfoActiveFlightRoutes {
    /// Flight routing strings (e.g. CAN > IST > OSL).
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub airport_routes: Option<Vec<String>>,
}

/// Full shipment synchronization status, basic AWB info, flight segments, and tracking events.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackInfoDetailTrackInfoShipment {
    /// Hash of shipment data for change detection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_hash: Option<i64>,
    /// Latest tracking synchronization status (Success).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_sync_status: Option<String>,
    /// Last tracking synchronization UTC timestamp.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_sync_time: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub latest_status: Option<AwbTrackInfoDetailTrackInfoShipmentLatestStatus>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub awb_info: Option<AwbBasicInfo>,
    /// Flight segment schedule and actual departure/arrival records.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub awb_transport_infos: Option<Vec<AwbTransportLeg>>,
    /// Detailed airline cargo tracking event history.
    #[serde(default, skip_serializing_if = "Option::is_none", deserialize_with = "null_vec")]
    pub awb_tracking_infos: Option<Vec<AwbTrackingEvent>>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackInfoDetailTrackInfoShipmentLatestStatus {
    /// Standardized Air Waybill main status.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<AwbTrackListQueryPackageStatus>,
}

/// Basic Air Waybill metadata.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbBasicInfo {
    /// Air Waybill name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Number of cargo pieces.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pieces: Option<i64>,
    /// Cargo weight value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<String>,
    /// Weight unit (e.g. kg).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_unit: Option<String>,
    /// Cargo volume value.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,
    /// Volume unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume_unit: Option<String>,
    /// Origin airport IATA code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_iata: Option<String>,
    /// Origin airport or city name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// Destination airport IATA code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_iata: Option<String>,
    /// Destination airport or city name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    /// Shipper name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipper: Option<String>,
    /// Shipper phone number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub shipper_phone: Option<String>,
    /// Consignee name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consignee: Option<String>,
    /// Consignee phone number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub consignee_phone: Option<String>,
    /// Raw airline AWB status text.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// Flight segment schedule and actual timestamps.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTransportLeg {
    /// Flight number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flight_no: Option<String>,
    /// Scheduled departure time (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub std: Option<String>,
    /// Scheduled arrival time (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sta: Option<String>,
    /// Estimated departure time (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub etd: Option<String>,
    /// Estimated arrival time (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub eta: Option<String>,
    /// Actual departure time (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub atd: Option<String>,
    /// Actual arrival time (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub ata: Option<String>,
    /// Unknown-type departure time (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub utd: Option<String>,
    /// Unknown-type arrival time (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub uta: Option<String>,
    /// Segment origin airport IATA code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin_iata: Option<String>,
    /// Segment origin airport or city name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub origin: Option<String>,
    /// Segment destination airport IATA code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination_iata: Option<String>,
    /// Segment destination airport or city name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub destination: Option<String>,
    /// Piece count on this flight segment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pieces: Option<i64>,
    /// Weight on this flight segment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<String>,
    /// Weight unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_unit: Option<String>,
    /// Volume on this flight segment.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,
    /// Volume unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume_unit: Option<String>,
    /// Segment status text provided by airline.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status: Option<String>,
}

/// Airline cargo milestone or IATA Cargo-IMP status event.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct AwbTrackingEvent {
    /// Associated flight number.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub flight_no: Option<String>,
    /// IATA Cargo-IMP status code (e.g. MAN, DEP, ARR, DLV).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub status_code: Option<String>,
    /// Tracking event details.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Event occurrence timestamp (ISO-8601).
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub date: Option<String>,
    /// Whether this event is planned rather than actual.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub planned: Option<bool>,
    /// Airport station IATA code.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub station: Option<String>,
    /// Piece count.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub pieces: Option<i64>,
    /// Cargo weight.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight: Option<String>,
    /// Weight unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub weight_unit: Option<String>,
    /// Cargo volume.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume: Option<String>,
    /// Volume unit.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub volume_unit: Option<String>,
}
