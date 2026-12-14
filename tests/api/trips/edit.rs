use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::helpers;
use crate::helpers::TestApp;
use crate::trips::{
    add_member, assert_field_errors, assert_not_found, assert_owner_only, create_trip_id, get_as,
    send_as, set_visibility_in_db, sign_in_as, trip_body_with,
};

async fn trip_as_owner(app: &TestApp, owner: &str, id: &str) -> Value {
    get_as(app, &format!("/trips/{id}"), Some(owner))
        .await
        .json()
}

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

#[sqlx::test]
async fn trips_s15_the_owner_edits_the_trip(db: PgPool) {
    let s = setup(db).await;
    s.app
        .clock
        .set(helpers::get_start_time() + chrono::Duration::minutes(5));

    let response = send_as(
        &s.app,
        "PUT",
        &format!("/trips/{}", s.id),
        &s.owner,
        trip_body_with(json!({
            "name": "Đà Lạt tháng Giêng",
            "end_date": "2027-01-15",
            "default_timezone": "Asia/Bangkok",
            "currency": "THB",
        })),
    )
    .await;

    assert_eq!(response.status, StatusCode::OK);
    let body = response.json();
    assert_eq!(body["name"], "Đà Lạt tháng Giêng");
    assert_eq!(body["end_date"], "2027-01-15");
    assert_eq!(body["default_timezone"], "Asia/Bangkok");
    assert_eq!(body["currency"], "THB");
    assert_eq!(body["role"], "owner");
    assert_eq!(body["created_at"], "2026-01-15T09:00:00Z");
    assert_eq!(body["updated_at"], "2026-01-15T09:05:00Z");
    assert_eq!(trip_as_owner(&s.app, &s.owner, &s.id).await, body);
}

#[sqlx::test]
async fn trips_s16_an_invalid_edit_is_rejected_and_the_trip_kept(db: PgPool) {
    let s = setup(db).await;
    let before = trip_as_owner(&s.app, &s.owner, &s.id).await;

    let response = send_as(
        &s.app,
        "PUT",
        &format!("/trips/{}", s.id),
        &s.owner,
        trip_body_with(json!({ "name": "" })),
    )
    .await;

    assert_field_errors(&response, json!({ "name": ["name_length"] }));
    assert_eq!(trip_as_owner(&s.app, &s.owner, &s.id).await, before);
}

#[sqlx::test]
async fn trips_s17_a_member_cannot_edit_the_trip(db: PgPool) {
    let s = setup(db).await;
    let before = trip_as_owner(&s.app, &s.owner, &s.id).await;

    let response = send_as(
        &s.app,
        "PUT",
        &format!("/trips/{}", s.id),
        &s.member,
        trip_body_with(json!({ "name": "Của Bình" })),
    )
    .await;

    assert_owner_only(&response);
    assert_eq!(trip_as_owner(&s.app, &s.owner, &s.id).await, before);
}

#[sqlx::test]
async fn trips_s18_a_non_member_cannot_edit_a_private_or_public_trip(db: PgPool) {
    let s = setup(db).await;
    let before = trip_as_owner(&s.app, &s.owner, &s.id).await;

    for visibility in ["private", "public"] {
        set_visibility_in_db(&s.app, &s.id, visibility).await;
        let response = send_as(
            &s.app,
            "PUT",
            &format!("/trips/{}", s.id),
            &s.stranger,
            trip_body_with(json!({ "name": "Của Chi" })),
        )
        .await;

        assert_not_found(&response);
    }
    assert_eq!(
        trip_as_owner(&s.app, &s.owner, &s.id).await["name"],
        before["name"]
    );
}

#[sqlx::test]
async fn trips_s19_the_owner_makes_the_trip_public(db: PgPool) {
    let s = setup(db).await;
    let before = trip_as_owner(&s.app, &s.owner, &s.id).await;

    let response = send_as(
        &s.app,
        "PUT",
        &format!("/trips/{}/visibility", s.id),
        &s.owner,
        json!({ "visibility": "public" }),
    )
    .await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json()["visibility"], "public");
    assert_eq!(response.json()["name"], before["name"]);
    let public = get_as(&s.app, &format!("/public/trips/{}", s.id), None).await;
    assert_eq!(public.status, StatusCode::OK);
}

#[sqlx::test]
async fn trips_s20_the_owner_makes_the_trip_private_again(db: PgPool) {
    let s = setup(db).await;
    set_visibility_in_db(&s.app, &s.id, "public").await;

    let response = send_as(
        &s.app,
        "PUT",
        &format!("/trips/{}/visibility", s.id),
        &s.owner,
        json!({ "visibility": "private" }),
    )
    .await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json()["visibility"], "private");
    assert_not_found(&get_as(&s.app, &format!("/public/trips/{}", s.id), None).await);
    assert_not_found(
        &get_as(
            &s.app,
            &format!("/public/trips/{}", s.id),
            Some(&s.stranger),
        )
        .await,
    );
}

#[sqlx::test]
async fn trips_s21_a_member_or_non_member_cannot_change_the_visibility(db: PgPool) {
    let s = setup(db).await;
    let path = format!("/trips/{}/visibility", s.id);
    let body = json!({ "visibility": "public" });

    let member = send_as(&s.app, "PUT", &path, &s.member, body.clone()).await;
    let stranger = send_as(&s.app, "PUT", &path, &s.stranger, body).await;

    assert_owner_only(&member);
    assert_not_found(&stranger);
    assert_eq!(
        trip_as_owner(&s.app, &s.owner, &s.id).await["visibility"],
        "private"
    );
}

#[sqlx::test]
async fn trips_s21_an_unknown_visibility_is_an_invalid_body(db: PgPool) {
    let s = setup(db).await;

    let response = send_as(
        &s.app,
        "PUT",
        &format!("/trips/{}/visibility", s.id),
        &s.owner,
        json!({ "visibility": "friends" }),
    )
    .await;

    assert_eq!(response.status, StatusCode::BAD_REQUEST);
    assert_eq!(response.json(), json!({ "code": "invalid_body" }));
}
