use axum::http::StatusCode;
use dreamday_backend::infra::storage::{FAKE_PRESIGN_BASE_URL, StorageArea};
use image::{ImageFormat, RgbImage};
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::helpers;
use crate::helpers::images::{
    GREEN, assert_webp_without_metadata, encode, pdf_named_like_an_image, photo_with_gps,
};
use crate::helpers::{MEDIA_PUBLIC_URL, TestApp, TestResponse};
use crate::trips::{
    add_member, assert_not_found, assert_owner_only, create_trip_id, get_as, send_as, sign_in_as,
};

struct Setup {
    app: TestApp,
    owner: String,
    member: String,
    stranger: String,
    id: String,
}

async fn setup(db: PgPool) -> Setup {
    let app = helpers::build_test_app(db);
    let owner = sign_in_as(&app, "an@example.com", "An").await;
    let member = sign_in_as(&app, "binh@example.com", "Bình").await;
    let stranger = sign_in_as(&app, "chi@example.com", "Chi").await;
    let id = create_trip_id(&app, &owner, json!({})).await;
    add_member(&app, &id, "binh@example.com").await;
    Setup {
        app,
        owner,
        member,
        stranger,
        id,
    }
}

fn png(width: u32, height: u32) -> Vec<u8> {
    encode(
        &RgbImage::from_pixel(width, height, GREEN),
        ImageFormat::Png,
    )
}

async fn upload(s: &Setup, token: &str, bytes: Vec<u8>) -> TestResponse {
    s.app
        .send_bytes_with_authorization(
            "PUT",
            &format!("/trips/{}/cover", s.id),
            &format!("Bearer {token}"),
            "image/jpeg",
            bytes,
        )
        .await
}

async fn remove(s: &Setup, token: &str) -> TestResponse {
    s.app
        .send_with_authorization(
            "DELETE",
            &format!("/trips/{}/cover", s.id),
            Some(&format!("Bearer {token}")),
        )
        .await
}

async fn set_visibility(s: &Setup, visibility: &str) -> TestResponse {
    send_as(
        &s.app,
        "PUT",
        &format!("/trips/{}/visibility", s.id),
        &s.owner,
        json!({ "visibility": visibility }),
    )
    .await
}

async fn trip(s: &Setup, token: &str) -> Value {
    get_as(&s.app, &format!("/trips/{}", s.id), Some(token))
        .await
        .json()
}

fn private_key(cover_url: &Value) -> String {
    let url = cover_url.as_str().expect("the cover url is set");
    let rest = url
        .strip_prefix(&format!("{FAKE_PRESIGN_BASE_URL}/"))
        .expect("the cover is a presigned private url");
    let (key, query) = rest.split_once('?').unwrap();
    assert_eq!(query, "expires_in=900");
    key.to_string()
}

fn public_key(cover_url: &Value) -> String {
    cover_url
        .as_str()
        .expect("the cover url is set")
        .strip_prefix(&format!("{MEDIA_PUBLIC_URL}/"))
        .expect("the cover is a public url")
        .to_string()
}

fn stored_in(app: &TestApp, key: &str) -> Vec<StorageArea> {
    [StorageArea::Public, StorageArea::Private]
        .into_iter()
        .filter(|area| app.storage.object(*area, key).is_some())
        .collect()
}

#[sqlx::test]
async fn trips_s26_a_large_photo_becomes_a_1600_wide_webp_without_metadata(db: PgPool) {
    let s = setup(db).await;

    let response = upload(&s, &s.owner, photo_with_gps(3000, 2000)).await;

    assert_eq!(response.status, StatusCode::OK);
    let key = private_key(&response.json()["cover_url"]);
    assert!(
        key.starts_with("covers/") && key.ends_with(".webp"),
        "{key}"
    );
    let (bytes, content_type) = s.app.storage.object(StorageArea::Private, &key).unwrap();
    assert_eq!(content_type, "image/webp");
    assert_webp_without_metadata(&bytes, (1600, 1067));
}

#[sqlx::test]
async fn trips_s27_a_small_image_keeps_its_size(db: PgPool) {
    let s = setup(db).await;

    let response = upload(&s, &s.owner, png(800, 600)).await;

    let key = private_key(&response.json()["cover_url"]);
    let (bytes, _) = s.app.storage.object(StorageArea::Private, &key).unwrap();
    assert_webp_without_metadata(&bytes, (800, 600));
}

#[sqlx::test]
async fn trips_s28_a_too_large_or_fake_image_is_refused_and_the_cover_kept(db: PgPool) {
    let s = setup(db).await;
    let before = upload(&s, &s.owner, png(800, 600)).await.json()["cover_url"].clone();

    let too_large = upload(&s, &s.owner, vec![0; 6 * 1024 * 1024]).await;
    let fake = upload(&s, &s.owner, pdf_named_like_an_image()).await;

    assert_eq!(too_large.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(too_large.json(), json!({ "code": "payload_too_large" }));
    assert_eq!(fake.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        fake.json(),
        json!({ "code": "validation_failed", "fields": { "cover": ["cover_unsupported_format"] } })
    );
    assert_eq!(
        private_key(&trip(&s, &s.owner).await["cover_url"]),
        private_key(&before)
    );
}

#[sqlx::test]
async fn trips_s29_members_see_a_private_cover_by_a_short_lived_url(db: PgPool) {
    let s = setup(db).await;
    let key = private_key(&upload(&s, &s.owner, png(800, 600)).await.json()["cover_url"]);

    let seen_by_member = trip(&s, &s.member).await;
    let listed = get_as(&s.app, "/trips", Some(&s.member)).await.json();

    assert_eq!(private_key(&seen_by_member["cover_url"]), key);
    assert_eq!(private_key(&listed[0]["cover_url"]), key);
    assert_eq!(stored_in(&s.app, &key), [StorageArea::Private]);
}

#[sqlx::test]
async fn trips_s30_the_cover_follows_the_visibility_and_the_trash(db: PgPool) {
    let s = setup(db).await;
    let key = private_key(&upload(&s, &s.owner, png(800, 600)).await.json()["cover_url"]);

    let public = set_visibility(&s, "public").await.json();

    assert_eq!(public_key(&public["cover_url"]), key);
    assert_eq!(stored_in(&s.app, &key), [StorageArea::Public]);
    let (_, content_type) = s.app.storage.public_object(&key).unwrap();
    assert_eq!(content_type, "image/webp");
    let public_view = get_as(&s.app, &format!("/public/trips/{}", s.id), None).await;
    assert_eq!(public_key(&public_view.json()["cover_url"]), key);

    let private = set_visibility(&s, "private").await.json();

    assert_eq!(private_key(&private["cover_url"]), key);
    assert_eq!(stored_in(&s.app, &key), [StorageArea::Private]);

    set_visibility(&s, "public").await;
    s.app
        .send_with_authorization(
            "DELETE",
            &format!("/trips/{}", s.id),
            Some(&format!("Bearer {}", s.owner)),
        )
        .await;

    assert_eq!(stored_in(&s.app, &key), [StorageArea::Private]);
}

#[sqlx::test]
async fn trips_s23_a_restored_public_trip_shows_its_cover_publicly_again(db: PgPool) {
    let s = setup(db).await;
    let key = private_key(&upload(&s, &s.owner, png(800, 600)).await.json()["cover_url"]);
    set_visibility(&s, "public").await;
    let authorization = format!("Bearer {}", s.owner);
    s.app
        .send_with_authorization("DELETE", &format!("/trips/{}", s.id), Some(&authorization))
        .await;

    let restored = s
        .app
        .send_with_authorization(
            "POST",
            &format!("/trips/{}/restore", s.id),
            Some(&authorization),
        )
        .await;

    assert_eq!(public_key(&restored.json()["cover_url"]), key);
    assert_eq!(stored_in(&s.app, &key), [StorageArea::Public]);
}

#[sqlx::test]
async fn trips_s31_a_replaced_or_removed_cover_leaves_its_url_and_is_kept(db: PgPool) {
    let s = setup(db).await;
    upload(&s, &s.owner, png(800, 600)).await;
    let first = public_key(&set_visibility(&s, "public").await.json()["cover_url"]);

    let replaced = upload(&s, &s.owner, png(640, 480)).await.json();
    let second = public_key(&replaced["cover_url"]);

    assert_ne!(first, second);
    assert_eq!(stored_in(&s.app, &first), Vec::<StorageArea>::new());
    assert!(
        s.app
            .storage
            .private_object(&format!("archive/covers/{}/{first}", s.id))
            .is_some()
    );

    let removed = remove(&s, &s.owner).await;

    assert_eq!(removed.status, StatusCode::OK);
    assert_eq!(removed.json()["cover_url"], json!(null));
    assert_eq!(stored_in(&s.app, &second), Vec::<StorageArea>::new());
    assert!(
        s.app
            .storage
            .private_object(&format!("archive/covers/{}/{second}", s.id))
            .is_some()
    );
}

#[sqlx::test]
async fn trips_s32_a_member_or_non_member_cannot_change_the_cover(db: PgPool) {
    let s = setup(db).await;
    let key = private_key(&upload(&s, &s.owner, png(800, 600)).await.json()["cover_url"]);

    assert_owner_only(&upload(&s, &s.member, png(640, 480)).await);
    assert_owner_only(&remove(&s, &s.member).await);
    assert_not_found(&upload(&s, &s.stranger, png(640, 480)).await);
    assert_not_found(&remove(&s, &s.stranger).await);
    assert_eq!(private_key(&trip(&s, &s.owner).await["cover_url"]), key);
    assert_eq!(s.app.storage.keys(StorageArea::Private).len(), 1);
}
