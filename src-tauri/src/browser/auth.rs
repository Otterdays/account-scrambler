use serde::{Deserialize, Serialize};
use thiserror::Error;

use crate::accounts::model::ServiceType;

#[derive(Error, Debug)]
pub enum AuthError {
    #[error("OAuth error: {0}")]
    OAuthError(String),
    #[error("HTTP error: {0}")]
    HttpError(String),
    #[error("Unsupported service: {0}")]
    UnsupportedService(String),
}

/// GitHub OAuth device flow response
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GitHubDeviceCode {
    pub device_code: String,
    pub user_code: String,
    pub verification_uri: String,
    pub expires_in: i64,
    pub interval: i64,
}

/// OAuth token response (common for both GitHub and Google)
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OAuthTokens {
    pub access_token: String,
    pub refresh_token: Option<String>,
    pub token_type: String,
    pub expires_in: Option<i64>,
    pub scope: Option<String>,
}

/// Start GitHub device flow authentication
/// Returns the URL the user should visit and the device code for polling
pub async fn start_github_device_flow() -> Result<GitHubDeviceCode, AuthError> {
    let client = reqwest::Client::new();

    // Note: In production, you'd use your own OAuth app client_id
    let response = client
        .post("https://github.com/login/device/code")
        .header("Accept", "application/json")
        .form(&[
            ("client_id", "PLACEHOLDER_CLIENT_ID"),
            ("scope", "repo user"),
        ])
        .send()
        .await
        .map_err(|e| AuthError::HttpError(e.to_string()))?;

    if !response.status().is_success() {
        return Err(AuthError::OAuthError(format!(
            "GitHub device flow failed: {}",
            response.status()
        )));
    }

    let device_code: GitHubDeviceCode = response
        .json()
        .await
        .map_err(|e| AuthError::OAuthError(e.to_string()))?;

    Ok(device_code)
}

/// Poll GitHub for token after user authorizes
pub async fn poll_github_token(
    device_code: &str,
    _interval: i64,
) -> Result<OAuthTokens, AuthError> {
    let client = reqwest::Client::new();

    let response = client
        .post("https://github.com/login/oauth/access_token")
        .header("Accept", "application/json")
        .form(&[
            ("client_id", "PLACEHOLDER_CLIENT_ID"),
            ("device_code", device_code),
            ("grant_type", "urn:ietf:params:oauth:grant-type:device_code"),
        ])
        .send()
        .await
        .map_err(|e| AuthError::HttpError(e.to_string()))?;

    if !response.status().is_success() {
        return Err(AuthError::OAuthError(format!(
            "Token exchange failed: {}",
            response.status()
        )));
    }

    let tokens: OAuthTokens = response
        .json()
        .await
        .map_err(|e| AuthError::OAuthError(e.to_string()))?;

    Ok(tokens)
}

/// Generate Google OAuth authorization URL
pub fn generate_google_auth_url(state: &str) -> String {
    let params = [
        ("client_id", "PLACEHOLDER_CLIENT_ID"),
        ("redirect_uri", "http://localhost:8080/callback"),
        ("response_type", "code"),
        ("scope", "openid email profile"),
        ("access_type", "offline"),
        ("prompt", "consent"),
        ("state", state),
    ];

    let query_string: String = params
        .iter()
        .map(|(k, v)| format!("{}={}", k, urlencoded(v)))
        .collect::<Vec<_>>()
        .join("&");

    format!("https://accounts.google.com/o/oauth2/v2/auth?{}", query_string)
}

/// Exchange Google authorization code for tokens
pub async fn exchange_google_code(code: &str) -> Result<OAuthTokens, AuthError> {
    let client = reqwest::Client::new();

    let response = client
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("client_id", "PLACEHOLDER_CLIENT_ID"),
            ("client_secret", "PLACEHOLDER_CLIENT_SECRET"),
            ("code", code),
            ("grant_type", "authorization_code"),
            ("redirect_uri", "http://localhost:8080/callback"),
        ])
        .send()
        .await
        .map_err(|e| AuthError::HttpError(e.to_string()))?;

    if !response.status().is_success() {
        return Err(AuthError::OAuthError(format!(
            "Google token exchange failed: {}",
            response.status()
        )));
    }

    let tokens: OAuthTokens = response
        .json()
        .await
        .map_err(|e| AuthError::OAuthError(e.to_string()))?;

    Ok(tokens)
}

/// Refresh a Google access token using a refresh token
pub async fn refresh_google_token(refresh_token: &str) -> Result<OAuthTokens, AuthError> {
    let client = reqwest::Client::new();

    let response = client
        .post("https://oauth2.googleapis.com/token")
        .form(&[
            ("client_id", "PLACEHOLDER_CLIENT_ID"),
            ("client_secret", "PLACEHOLDER_CLIENT_SECRET"),
            ("refresh_token", refresh_token),
            ("grant_type", "refresh_token"),
        ])
        .send()
        .await
        .map_err(|e| AuthError::HttpError(e.to_string()))?;

    if !response.status().is_success() {
        return Err(AuthError::OAuthError(format!(
            "Token refresh failed: {}",
            response.status()
        )));
    }

    let tokens: OAuthTokens = response
        .json()
        .await
        .map_err(|e| AuthError::OAuthError(e.to_string()))?;

    Ok(tokens)
}

/// Get the login URL for a given service
pub fn get_login_url(service: &ServiceType, state: &str) -> Result<String, AuthError> {
    match service {
        ServiceType::Github => {
            // GitHub uses device flow, so we return the verification URI
            Ok("https://github.com/login/device".to_string())
        }
        ServiceType::Google => Ok(generate_google_auth_url(state)),
    }
}

/// Simple URL encoding for OAuth parameters
fn urlencoded(s: &str) -> String {
    s.replace('&', "%26")
        .replace('=', "%3D")
        .replace(' ', "%20")
        .replace('+', "%2B")
}
