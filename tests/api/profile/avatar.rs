use std::io::Cursor;

use axum::http::StatusCode;
use image::{ImageFormat, Rgb, RgbImage};
use serde_json::json;
use sqlx::PgPool;

use crate::auth::{register_verified_account, start_session};
use crate::helpers;
use crate::helpers::{MEDIA_PUBLIC_URL, TestApp, TestResponse};

const GREEN: Rgb<u8> = Rgb([40, 160, 90]);
const RED: Rgb<u8> = Rgb([200, 30, 30]);

fn encode(image: &RgbImage, format: ImageFormat) -> Vec<u8> {
    let mut bytes = Vec::new();
    image
        .write_to(&mut Cursor::new(&mut bytes), format)
        .unwrap();
    bytes
}

fn gps_exif_segment() -> Vec<u8> {
    let mut tiff = b"II*\0\x08\0\0\0".to_vec();
    tiff.extend([1, 0, 0x25, 0x88, 4, 0, 1, 0, 0, 0, 26, 0, 0, 0, 0, 0, 0, 0]);
    tiff.extend([1, 0, 1, 0, 2, 0, 2, 0, 0, 0, b'N', 0, 0, 0, 0, 0, 0, 0]);
    let mut payload = b"Exif\0\0".to_vec();
    payload.extend(tiff);
    let length = u16::try_from(payload.len() + 2).unwrap();
    let mut segment = vec![0xFF, 0xE1];
    segment.extend(length.to_be_bytes());
    segment.extend(payload);
    segment
}

fn phone_photo_with_gps() -> Vec<u8> {
    let jpeg = encode(&RgbImage::from_pixel(1200, 800, GREEN), ImageFormat::Jpeg);
    let mut with_exif = jpeg[..2].to_vec();
    with_exif.extend(gps_exif_segment());
    with_exif.extend(&jpeg[2..]);
    with_exif
}

fn landscape_with_red_edges() -> Vec<u8> {
    let image = RgbImage::from_fn(1200, 800, |x, _| {
        if (200..1000).contains(&x) { GREEN } else { RED }
    });
    encode(&image, ImageFormat::Png)
}

async fn upload(app: &TestApp, token: &str, bytes: Vec<u8>, content_type: &str) -> TestResponse {
    app.send_bytes_with_authorization(
        "PUT",
        "/me/avatar",
        &format!("Bearer {token}"),
        content_type,
        bytes,
    )
    .await
}

async fn remove(app: &TestApp, token: &str) -> TestResponse {
    app.send_with_authorization("DELETE", "/me/avatar", Some(&format!("Bearer {token}")))
        .await
}

async fn signed_in(app: &TestApp) -> String {
    register_verified_account(app, "an@example.com").await;
    start_session(app, "an@example.com").await
}

fn avatar_key(response: &TestResponse) -> String {
    let url = response.json()["avatar_url"]
        .as_str()
        .expect("the avatar url is set")
        .to_string();
    url.strip_prefix(&format!("{MEDIA_PUBLIC_URL}/"))
        .expect("the avatar is served from the public media url")
        .to_string()
}

async fn get_user_id(app: &TestApp) -> String {
    sqlx::query_scalar::<_, uuid::Uuid>("SELECT id FROM users")
        .fetch_one(&app.db)
        .await
        .unwrap()
        .to_string()
}

#[sqlx::test]
async fn user_profile_s6_a_photo_becomes_a_512_webp_without_metadata(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = signed_in(&app).await;
    let photo = phone_photo_with_gps();
    assert!(photo.windows(4).any(|window| window == b"Exif"));

    let response = upload(&app, &token, photo, "image/jpeg").await;

    assert_eq!(response.status, StatusCode::OK);
    let key = avatar_key(&response);
    assert!(
        key.starts_with("avatars/") && key.ends_with(".webp"),
        "{key}"
    );
    let (bytes, content_type) = app
        .storage
        .public_object(&key)
        .expect("the avatar is stored");
    assert_eq!(content_type, "image/webp");
    assert_eq!(image::guess_format(&bytes).unwrap(), ImageFormat::WebP);
    let stored = image::load_from_memory(&bytes).unwrap();
    assert_eq!((stored.width(), stored.height()), (512, 512));
    for marker in [b"Exif".as_slice(), b"EXIF", b"XMP ", b"ICCP"] {
        assert!(!bytes.windows(4).any(|window| window == marker));
    }
}

#[sqlx::test]
async fn user_profile_s7_a_landscape_photo_is_cropped_to_its_center(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = signed_in(&app).await;

    let response = upload(&app, &token, landscape_with_red_edges(), "image/png").await;

    let (bytes, _) = app.storage.public_object(&avatar_key(&response)).unwrap();
    let stored = image::load_from_memory(&bytes).unwrap().to_rgb8();
    assert_eq!(stored.dimensions(), (512, 512));
    for (x, y) in [(2, 2), (509, 2), (2, 509), (509, 509), (256, 256)] {
        let Rgb([red, green, _]) = *stored.get_pixel(x, y);
        assert!(green > red, "pixel ({x}, {y}) is from the green center");
    }
}

#[sqlx::test]
async fn user_profile_s8_a_file_over_5_mb_is_refused(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = signed_in(&app).await;

    let response = upload(&app, &token, vec![0; 6 * 1024 * 1024], "image/jpeg").await;

    assert_eq!(response.status, StatusCode::PAYLOAD_TOO_LARGE);
    assert_eq!(response.json(), json!({ "code": "payload_too_large" }));
    assert!(app.storage.public_keys().is_empty());
}

#[sqlx::test]
async fn user_profile_s9_a_pdf_named_like_an_image_is_refused(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = signed_in(&app).await;
    let pdf = b"%PDF-1.7\n1 0 obj << /Type /Catalog >> endobj\n%%EOF".to_vec();

    let response = upload(&app, &token, pdf, "image/png").await;

    assert_eq!(response.status, StatusCode::UNPROCESSABLE_ENTITY);
    assert_eq!(
        response.json(),
        json!({ "code": "validation_failed", "fields": { "avatar": ["avatar_unsupported_format"] } })
    );
    assert!(app.storage.public_keys().is_empty());
}

#[sqlx::test]
async fn user_profile_s10_the_profile_points_at_the_public_avatar(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = signed_in(&app).await;
    let uploaded = upload(&app, &token, landscape_with_red_edges(), "image/png").await;

    let me = app
        .send_with_authorization("GET", "/me", Some(&format!("Bearer {token}")))
        .await;

    assert_eq!(me.json()["avatar_url"], uploaded.json()["avatar_url"]);
    assert!(app.storage.public_object(&avatar_key(&me)).is_some());
}

#[sqlx::test]
async fn user_profile_s11_a_replaced_avatar_leaves_its_url_and_is_kept_privately(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = signed_in(&app).await;
    let first = avatar_key(&upload(&app, &token, landscape_with_red_edges(), "image/png").await);

    let second = avatar_key(&upload(&app, &token, phone_photo_with_gps(), "image/jpeg").await);

    assert_ne!(first, second);
    assert!(app.storage.public_object(&first).is_none());
    assert!(app.storage.public_object(&second).is_some());
    let user_id = get_user_id(&app).await;
    assert!(
        app.storage
            .private_object(&format!("archive/avatars/{user_id}/{first}"))
            .is_some()
    );
}

#[sqlx::test]
async fn user_profile_s12_removing_the_avatar_falls_back_to_the_default(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = signed_in(&app).await;
    let key = avatar_key(&upload(&app, &token, landscape_with_red_edges(), "image/png").await);

    let response = remove(&app, &token).await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json()["avatar_url"], json!(null));
    assert!(app.storage.public_object(&key).is_none());
    let user_id = get_user_id(&app).await;
    assert!(
        app.storage
            .private_object(&format!("archive/avatars/{user_id}/{key}"))
            .is_some()
    );
}

#[sqlx::test]
async fn user_profile_r3_webp_uploads_are_accepted(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = signed_in(&app).await;
    let webp = encode(&RgbImage::from_pixel(300, 300, GREEN), ImageFormat::WebP);

    let response = upload(&app, &token, webp, "application/octet-stream").await;

    assert_eq!(response.status, StatusCode::OK);
}
