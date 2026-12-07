mod common;

use common::{client, serve};

#[test]
fn the_listing_of_an_app_is_read_by_its_bundle_id_in_the_primary_locale() {
  let (url, _) = serve(&[
    (
      "GET /v1/apps",
      200,
      r#"{"data":[{"id":"7","attributes":{"name":"Other","bundleId":"com.other","primaryLocale":"en-US"}},{"id":"100","attributes":{"name":"Hexumi","bundleId":"com.example.hexumi","primaryLocale":"tr"}}]}"#,
    ),
    ("GET /v1/apps/100/appInfos", 200, r#"{"data":[{"id":"i1","attributes":{"appStoreState":"PREPARE_FOR_SUBMISSION"}}]}"#),
    (
      "GET /v1/appInfos/i1/appInfoLocalizations",
      200,
      r#"{"data":[{"id":"a","attributes":{"locale":"en-US","name":"Hexumi EN","subtitle":"Sub EN"}},{"id":"b","attributes":{"locale":"tr","name":"Hexumi TR","subtitle":"Alt TR"}}]}"#,
    ),
    (
      "GET /v1/apps/100/appStoreVersions",
      200,
      r#"{"data":[{"id":"v1","attributes":{"versionString":"1.0","appVersionState":"PREPARE_FOR_SUBMISSION"}}]}"#,
    ),
    (
      "GET /v1/appStoreVersions/v1/appStoreVersionLocalizations",
      200,
      r#"{"data":[{"id":"x","attributes":{"locale":"en-US","description":"English text"}},{"id":"y","attributes":{"locale":"tr","description":"Türkçe metin"}}]}"#,
    ),
    ("GET /v1/appStoreVersions/v1/appStoreReviewDetail", 200, r#"{"data":null}"#),
  ]);
  let text = client(&url).listing_by_bundle_id("com.example.hexumi").unwrap();
  assert_eq!(
    (text.locale.as_str(), text.name.as_str(), text.short_description.as_str(), text.description.as_str()),
    ("tr", "Hexumi TR", "Alt TR", "Türkçe metin")
  );
}

#[test]
fn an_unknown_bundle_id_is_reported() {
  let (url, _) = serve(&[("GET /v1/apps", 200, r#"{"data":[]}"#)]);
  let error = client(&url).listing_by_bundle_id("com.missing").unwrap_err().to_string();
  assert!(error.contains("com.missing"), "{error}");
}

#[test]
fn updating_a_listing_patches_the_changed_fields_of_the_version_in_preparation() {
  let (url, seen) = serve(&[
    ("GET /v1/apps", 200, r#"{"data":[{"id":"100","attributes":{"name":"Hexumi","bundleId":"com.example.hexumi","primaryLocale":"en-US"}}]}"#),
    ("GET /v1/apps/100/appInfos", 200, r#"{"data":[{"id":"i1","attributes":{"appStoreState":"PREPARE_FOR_SUBMISSION"}}]}"#),
    ("GET /v1/appInfos/i1/appInfoLocalizations", 200, r#"{"data":[{"id":"a","attributes":{"locale":"en-US","name":"Old","subtitle":"Old sub"}}]}"#),
    (
      "GET /v1/apps/100/appStoreVersions",
      200,
      r#"{"data":[{"id":"v1","attributes":{"versionString":"1.1","appVersionState":"PREPARE_FOR_SUBMISSION"}}]}"#,
    ),
    (
      "GET /v1/appStoreVersions/v1/appStoreVersionLocalizations",
      200,
      r#"{"data":[{"id":"x","attributes":{"locale":"en-US","description":"Old text"}}]}"#,
    ),
    ("GET /v1/appStoreVersions/v1/appStoreReviewDetail", 200, r#"{"data":null}"#),
    ("PATCH /v1/appInfoLocalizations/a", 200, r#"{"data":{}}"#),
    ("PATCH /v1/appStoreVersionLocalizations/x", 200, r#"{"data":{}}"#),
  ]);
  let text =
    appforge_appstore::StoreText { name: "New".into(), short_description: "New sub".into(), description: "New text".into(), ..Default::default() };
  assert!(client(&url).update_listing_by_bundle_id("com.example.hexumi", &text).unwrap());
  let seen = seen.lock().unwrap();
  assert_eq!(seen.iter().filter(|request| request.method == "PATCH").count(), 2);
}

#[test]
fn a_live_version_refuses_listing_edits_with_a_clear_message() {
  let (url, _) = serve(&[
    ("GET /v1/apps", 200, r#"{"data":[{"id":"100","attributes":{"name":"Hexumi","bundleId":"com.example.hexumi","primaryLocale":"en-US"}}]}"#),
    ("GET /v1/apps/100/appInfos", 200, r#"{"data":[]}"#),
    ("GET /v1/apps/100/appStoreVersions", 200, r#"{"data":[{"id":"v1","attributes":{"versionString":"1.0","appStoreState":"READY_FOR_SALE"}}]}"#),
    ("GET /v1/appStoreVersions/v1/appStoreVersionLocalizations", 200, r#"{"data":[]}"#),
    ("GET /v1/appStoreVersions/v1/appStoreReviewDetail", 200, r#"{"data":null}"#),
  ]);
  let error = client(&url).update_listing_by_bundle_id("com.example.hexumi", &Default::default()).unwrap_err().to_string();
  assert!(error.contains("in preparation"), "{error}");
}
