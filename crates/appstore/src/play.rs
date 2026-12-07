//! Google Play: the store listing of an app, read with a service account (Android Publisher API).

use crate::{Error, StoreText};
use jsonwebtoken::{encode, Algorithm, EncodingKey, Header};
use serde::Serialize;
use serde_json::Value;
use std::time::{Duration, SystemTime, UNIX_EPOCH};

const API_URL: &str = "https://androidpublisher.googleapis.com";
const SCOPE: &str = "https://www.googleapis.com/auth/androidpublisher";
const PREFERRED_LANGUAGE: &str = "en-US";

#[derive(Serialize)]
struct Claims<'a> {
  iss: &'a str,
  scope: &'a str,
  aud: &'a str,
  iat: u64,
  exp: u64,
}

pub struct PlayClient {
  agent: ureq::Agent,
  api_url: String,
  /// Replaces the `token_uri` of the key; used by tests.
  token_url: Option<String>,
}

impl Default for PlayClient {
  fn default() -> Self {
    Self::with_urls(API_URL, None)
  }
}

impl PlayClient {
  pub fn with_urls(api_url: &str, token_url: Option<&str>) -> Self {
    let agent: ureq::Agent = ureq::Agent::config_builder().http_status_as_error(false).timeout_global(Some(Duration::from_secs(30))).build().into();
    Self { agent, api_url: api_url.trim_end_matches('/').to_owned(), token_url: token_url.map(str::to_owned) }
  }

  fn failure(status: u16, value: &Value) -> Error {
    let message = value["error"]["message"].as_str().unwrap_or("No details");
    Error::Play(match status {
      401 | 403 => format!("Google Play refused access ({status}): {message}. In Play Console, open Users and permissions, invite the service account and let it edit this app's store listing. A new permission can take a few minutes to apply."),
      404 => format!("the app was not found ({status}): {message}. Check the package name."),
      _ => format!("error {status}: {message}"),
    })
  }

  fn access_token(&self, key: &Value) -> Result<String, Error> {
    let text = |name: &str| key[name].as_str().unwrap_or_default();
    let token_url = self.token_url.clone().unwrap_or_else(|| text("token_uri").to_owned());
    let now = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_secs();
    let claims = Claims { iss: text("client_email"), scope: SCOPE, aud: &token_url, iat: now, exp: now + 3000 };
    let signing = EncodingKey::from_rsa_pem(text("private_key").as_bytes()).map_err(|error| Error::Play(format!("the key is not valid: {error}")))?;
    let assertion = encode(&Header::new(Algorithm::RS256), &claims, &signing).map_err(|error| Error::Play(error.to_string()))?;
    let body = format!("grant_type=urn%3Aietf%3Aparams%3Aoauth%3Agrant-type%3Ajwt-bearer&assertion={assertion}");
    let mut response = self
      .agent
      .post(&token_url)
      .header("Content-Type", "application/x-www-form-urlencoded")
      .send(body)
      .map_err(|error| Error::Network(error.to_string()))?;
    let status = response.status().as_u16();
    let value: Value =
      serde_json::from_str(&response.body_mut().read_to_string().map_err(|error| Error::Network(error.to_string()))?).unwrap_or(Value::Null);
    if status >= 400 {
      let message = value["error_description"].as_str().or_else(|| value["error"].as_str()).unwrap_or("No details");
      return Err(Error::Play(format!("Google rejected the service account ({status}): {message}")));
    }
    value["access_token"].as_str().map(str::to_owned).ok_or_else(|| Error::Play("Google sent no access token".into()))
  }

  fn call(&self, method: &str, url: &str, token: &str) -> Result<Value, Error> {
    self.call_with(method, url, token, serde_json::json!({}))
  }

  fn call_with(&self, method: &str, url: &str, token: &str, body: Value) -> Result<Value, Error> {
    let authorization = format!("Bearer {token}");
    let network = |error: ureq::Error| Error::Network(error.to_string());
    let mut response = match method {
      "POST" => self.agent.post(url).header("Authorization", &authorization).send_json(body),
      "PUT" => self.agent.put(url).header("Authorization", &authorization).send_json(body),
      "DELETE" => self.agent.delete(url).header("Authorization", &authorization).call(),
      _ => self.agent.get(url).header("Authorization", &authorization).call(),
    }
    .map_err(network)?;
    let status = response.status().as_u16();
    let text = response.body_mut().read_to_string().map_err(network)?;
    let value: Value = serde_json::from_str(&text).unwrap_or(Value::Null);
    if status >= 400 {
      return Err(Self::failure(status, &value));
    }
    Ok(value)
  }

  /// The listing of `package` in English (United States) or else the first language it has. It opens an edit, reads, and
  /// deletes the edit again, so nothing is changed.
  pub fn listing(&self, service_account_json: &str, package: &str) -> Result<StoreText, Error> {
    let package = Self::valid_package(package)?;
    let key: Value = serde_json::from_str(service_account_json).map_err(|_| Error::Play("the service account file is not valid JSON".into()))?;
    let token = self.access_token(&key)?;
    let base = format!("{}/androidpublisher/v3/applications/{package}/edits", self.api_url);
    let edit = self.call("POST", &base, &token)?;
    let id = edit["id"].as_str().ok_or_else(|| Error::Play("Google Play sent no edit id".into()))?.to_owned();
    let listings = self.call("GET", &format!("{base}/{id}/listings"), &token);
    let _ = self.call("DELETE", &format!("{base}/{id}"), &token);
    let listings = listings?;
    let all = listings["listings"].as_array().cloned().unwrap_or_default();
    let chosen = all
      .iter()
      .find(|item| item["language"] == PREFERRED_LANGUAGE)
      .or(all.first())
      .ok_or_else(|| Error::Play("this app has no store listing yet".into()))?;
    let text = |name: &str| chosen[name].as_str().unwrap_or_default().to_owned();
    Ok(StoreText { locale: text("language"), name: text("title"), short_description: text("shortDescription"), description: text("fullDescription") })
  }

  /// Writes `text` to the listing of `package` and publishes it. The language is English (United States) or else the first the
  /// app has. The edit is deleted again when anything fails, so a half change is never left behind. Returns the language written.
  pub fn update_listing(&self, service_account_json: &str, package: &str, text: &StoreText) -> Result<String, Error> {
    let package = Self::valid_package(package)?;
    let key: Value = serde_json::from_str(service_account_json).map_err(|_| Error::Play("the service account file is not valid JSON".into()))?;
    let token = self.access_token(&key)?;
    let base = format!("{}/androidpublisher/v3/applications/{package}/edits", self.api_url);
    let edit = self.call("POST", &base, &token)?;
    let id = edit["id"].as_str().ok_or_else(|| Error::Play("Google Play sent no edit id".into()))?.to_owned();
    let result = (|| {
      let listings = self.call("GET", &format!("{base}/{id}/listings"), &token)?;
      let all = listings["listings"].as_array().cloned().unwrap_or_default();
      let language = all
        .iter()
        .find(|item| item["language"] == PREFERRED_LANGUAGE)
        .or(all.first())
        .and_then(|item| item["language"].as_str())
        .unwrap_or(PREFERRED_LANGUAGE)
        .to_owned();
      let body = serde_json::json!({
        "language": language,
        "title": text.name,
        "shortDescription": text.short_description,
        "fullDescription": text.description,
      });
      self.call_with("PUT", &format!("{base}/{id}/listings/{language}"), &token, body)?;
      self.call("POST", &format!("{base}/{id}:commit"), &token)?;
      Ok(language)
    })();
    if result.is_err() {
      let _ = self.call("DELETE", &format!("{base}/{id}"), &token);
    }
    result
  }

  fn valid_package(package: &str) -> Result<&str, Error> {
    let package = package.trim();
    if package.is_empty() || !package.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '_') {
      return Err(Error::Play("the package name is not valid (for example com.example.app)".into()));
    }
    Ok(package)
  }
}
