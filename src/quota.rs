use std::sync::Arc;

use crate::error::Error;
use crate::models::*;
use crate::transport::{Page, Transport};

pub struct Quota {
    transport: Arc<Transport>,
}

impl Quota {
    pub(crate) fn new(transport: Arc<Transport>) -> Self {
        Quota { transport }
    }

    /// Query total quota, used quota, remaining quota, today's usage, daily quota limit, and free email quota for the authenticated 17TRACK API key. No request parameters required.
    pub async fn get(&self) -> Result<QuotaResponse, Error> {
        let req = self.transport.request(reqwest::Method::POST, "/getquota");
        req.send().await
    }
}
