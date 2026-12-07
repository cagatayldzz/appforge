mod common;

use appforge_appstore::PlayClient;
use common::serve;

fn key() -> String {
  serde_json::json!({
    "type": "service_account",
    "client_email": "bot@example.iam.gserviceaccount.com",
    "private_key": include_str!("test_rsa.pem"),
    "token_uri": "http://unused.invalid/token",
  })
  .to_string()
}

#[test]
fn the_listing_is_read_in_a_throwaway_edit_that_is_deleted_again() {
  let (url, seen) = serve(&[
    ("POST /token", 200, r#"{"access_token":"tok"}"#),
    ("POST /androidpublisher/v3/applications/com.example.app/edits", 200, r#"{"id":"e1"}"#),
    (
      "GET /androidpublisher/v3/applications/com.example.app/edits/e1/listings",
      200,
      r#"{"listings":[{"language":"de-DE","title":"Titel","shortDescription":"Kurz","fullDescription":"Lang"},{"language":"en-US","title":"Title","shortDescription":"Short","fullDescription":"Long"}]}"#,
    ),
    ("DELETE /androidpublisher/v3/applications/com.example.app/edits/e1", 200, "{}"),
  ]);
  let text = PlayClient::with_urls(&url, Some(&format!("{url}/token"))).listing(&key(), "com.example.app").unwrap();
  assert_eq!(
    (text.locale.as_str(), text.name.as_str(), text.short_description.as_str(), text.description.as_str()),
    ("en-US", "Title", "Short", "Long")
  );
  let seen = seen.lock().unwrap();
  assert!(seen.iter().any(|request| request.method == "DELETE"), "the edit is deleted");
  assert!(seen.iter().filter(|request| request.path.contains("/applications/")).all(|request| request.authorization == "Bearer tok"));
}

#[test]
fn a_package_name_that_could_change_the_path_is_refused_before_any_request() {
  let error = PlayClient::default().listing(&key(), "../x").unwrap_err().to_string();
  assert!(error.contains("package name"), "{error}");
}

#[test]
fn a_refused_service_account_says_to_check_play_console() {
  let (url, _) = serve(&[
    ("POST /token", 200, r#"{"access_token":"tok"}"#),
    ("POST /androidpublisher/v3/applications/com.example.app/edits", 403, r#"{"error":{"message":"The caller does not have permission"}}"#),
  ]);
  let error = PlayClient::with_urls(&url, Some(&format!("{url}/token"))).listing(&key(), "com.example.app").unwrap_err().to_string();
  assert!(error.contains("Play Console"), "{error}");
}
