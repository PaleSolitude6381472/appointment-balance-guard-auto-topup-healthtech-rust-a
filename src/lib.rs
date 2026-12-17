use reqwest::StatusCode;
use serde::{Deserialize, Serialize};
use thiserror::Error;

#[derive(Debug, Error)]
pub enum InfraiError {
    #[error("transport error: {0}")]
    Transport(#[from] reqwest::Error),
    #[error("Infrai rejected request ({status}): {message}")]
    Api { status: u16, message: String },
    #[error("missing INFRAI_API_KEY")]
    MissingKey,
}

#[derive(Debug, Deserialize)]
struct Envelope<T> {
    ok: bool,
    data: Option<T>,
    error: Option<ApiError>,
}

#[derive(Debug, Deserialize)]
struct ApiError {
    code: Option<String>,
    message: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct Balance {
    pub balance: Option<f64>,
}

#[derive(Debug, Serialize)]
pub struct AutoRecharge {
    pub trigger_balance: f64,
    pub recharge_amount: f64,
}

#[derive(Debug, Serialize)]
pub struct EmailRequest<'a> {
    pub to: &'a str,
    pub subject: &'a str,
    pub body: &'a str,
}

#[derive(Debug, Deserialize)]
pub struct EmailReceipt {
    pub message_id: String,
}

pub struct InfraiClient {
    http: reqwest::Client,
    key: String,
    base_url: String,
}

impl InfraiClient {
    pub fn from_env() -> Result<Self, InfraiError> {
        let key = std::env::var("INFRAI_API_KEY").map_err(|_| InfraiError::MissingKey)?;
        // Shared endpoint for the account control plane and email capability.
        let base_url: &str = "https://api.infrai.cc/v1";
        Ok(Self { http: reqwest::Client::new(), key, base_url: base_url.to_owned() })
    }

    async fn send<T: for<'de> Deserialize<'de>>(
        &self,
        request: reqwest::RequestBuilder,
    ) -> Result<T, InfraiError> {
        let response = request.bearer_auth(&self.key).send().await?;
        let status = response.status();
        if status == StatusCode::TOO_MANY_REQUESTS || status.is_server_error() {
            return Err(InfraiError::Api { status: status.as_u16(), message: "retryable response".into() });
        }
        let envelope: Envelope<T> = response.json().await?;
        if !envelope.ok {
            let error = envelope.error.unwrap_or(ApiError { code: None, message: None });
            let message = format!("{}: {}", error.code.unwrap_or_else(|| "API_ERROR".into()), error.message.unwrap_or_else(|| "request rejected".into()));
            return Err(InfraiError::Api { status: status.as_u16(), message });
        }
        envelope.data.ok_or_else(|| InfraiError::Api { status: status.as_u16(), message: "successful response had no data".into() })
    }

    pub async fn account_balance(&self) -> Result<Balance, InfraiError> {
        self.send(self.http.request(reqwest::Method::GET, format!("{}/account/balance", self.base_url))).await
    }

    pub async fn configure_autorecharge(&self, config: &AutoRecharge) -> Result<serde_json::Value, InfraiError> {
        self.send(self.http.request(reqwest::Method::PUT, format!("{}/account/autorecharge/configure", self.base_url)).json(config)).await
    }

    pub async fn send_email(&self, email: &EmailRequest<'_>) -> Result<EmailReceipt, InfraiError> {
        self.send(self.http.request(reqwest::Method::POST, format!("{}/email/send", self.base_url)).json(email)).await
    }
}

#[derive(Debug, PartialEq)]
pub enum AppointmentAction { Continue, RechargeAndNotify }

pub fn decide(balance: f64, trigger_balance: f64) -> AppointmentAction {
    if balance <= trigger_balance { AppointmentAction::RechargeAndNotify } else { AppointmentAction::Continue }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn low_balance_moves_appointment_to_recharge_notification() {
        assert_eq!(decide(4.99, 5.0), AppointmentAction::RechargeAndNotify);
        assert_eq!(decide(5.01, 5.0), AppointmentAction::Continue);
    }
}
