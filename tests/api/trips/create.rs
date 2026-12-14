use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use crate::auth::assert_unauthenticated;
use crate::helpers;
use crate::trips::{assert_field_errors, create_trip, sign_in_as, trip_body, trip_body_with};

async fn count_trips(db: &PgPool) -> i64 {
    sqlx::query_scalar("SELECT count(*) FROM trips")
        .fetch_one(db)
        .await
        .unwrap()
}

#[sqlx::test]
async fn trips_s1_a_valid_trip_is_created_private_with_its_creator_as_owner(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = sign_in_as(&app, "an@example.com", "An").await;

    let response = create_trip(&app, &token, trip_body()).await;

    assert_eq!(response.status, StatusCode::CREATED);
    let body = response.json();
    let id = body["id"].as_str().expect("the id is a string");
    assert_eq!(
        body,
        json!({
            "id": id,
            "name": "Đà Lạt mùa hoa",
            "destination": "Đà Lạt",
            "description": "Ngắm hoa mai anh đào",
            "start_date": "2027-01-10",
            "end_date": "2027-01-14",
            "default_timezone": "Asia/Ho_Chi_Minh",
            "currency": "VND",
            "visibility": "private",
            "role": "owner",
            "cover_url": null,
            "created_at": "2026-01-15T09:00:00Z",
            "updated_at": "2026-01-15T09:00:00Z",
            "deleted_at": null,
        })
    );
    let role: String = sqlx::query_scalar(
        "SELECT m.role FROM trip_members m JOIN trips t ON t.id = m.trip_id WHERE t.id = $1::uuid AND m.user_id = t.owner_id",
    )
    .bind(id)
    .fetch_one(&app.db)
    .await
    .unwrap();
    assert_eq!(role, "owner");
}

#[sqlx::test]
async fn trips_s2_a_guest_cannot_create_a_trip(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = app.post_json("/trips", "vi", trip_body()).await;

    assert_unauthenticated(&response);
    assert_eq!(count_trips(&app.db).await, 0);
}

#[sqlx::test]
async fn trips_s3_the_name_is_trimmed_and_empty_optional_texts_are_stored_as_none(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = sign_in_as(&app, "an@example.com", "An").await;

    let response = create_trip(
        &app,
        &token,
        trip_body_with(json!({ "name": "  Hội An  ", "destination": "  ", "description": "" })),
    )
    .await;

    assert_eq!(response.status, StatusCode::CREATED);
    let body = response.json();
    assert_eq!(body["name"], "Hội An");
    assert_eq!(body["destination"], json!(null));
    assert_eq!(body["description"], json!(null));
}

#[sqlx::test]
async fn trips_s4_an_empty_or_too_long_name_is_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = sign_in_as(&app, "an@example.com", "An").await;

    for name in ["   ".to_string(), "a".repeat(101)] {
        let response = create_trip(&app, &token, trip_body_with(json!({ "name": name }))).await;

        assert_field_errors(&response, json!({ "name": ["name_length"] }));
    }
    assert_eq!(count_trips(&app.db).await, 0);
}

#[sqlx::test]
async fn trips_s4_a_name_of_one_hundred_characters_is_accepted(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = sign_in_as(&app, "an@example.com", "An").await;

    let response = create_trip(
        &app,
        &token,
        trip_body_with(json!({ "name": "ă".repeat(100) })),
    )
    .await;

    assert_eq!(response.status, StatusCode::CREATED);
}

#[sqlx::test]
async fn trips_s5_an_end_date_before_the_start_date_is_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = sign_in_as(&app, "an@example.com", "An").await;

    let response = create_trip(
        &app,
        &token,
        trip_body_with(json!({ "start_date": "2027-01-14", "end_date": "2027-01-10" })),
    )
    .await;

    assert_field_errors(&response, json!({ "end_date": ["end_date_before_start"] }));
}

#[sqlx::test]
async fn trips_s6_a_trip_longer_than_a_year_is_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = sign_in_as(&app, "an@example.com", "An").await;

    let too_long = create_trip(
        &app,
        &token,
        trip_body_with(json!({ "start_date": "2027-01-01", "end_date": "2028-01-02" })),
    )
    .await;
    let longest = create_trip(
        &app,
        &token,
        trip_body_with(json!({ "start_date": "2027-01-01", "end_date": "2027-12-31" })),
    )
    .await;

    assert_field_errors(&too_long, json!({ "end_date": ["trip_too_long"] }));
    assert_eq!(longest.status, StatusCode::CREATED);
}

#[sqlx::test]
async fn trips_s7_an_unknown_time_zone_and_currency_are_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = sign_in_as(&app, "an@example.com", "An").await;

    let response = create_trip(
        &app,
        &token,
        trip_body_with(json!({ "default_timezone": "GMT+7", "currency": "ABC" })),
    )
    .await;

    assert_field_errors(
        &response,
        json!({ "default_timezone": ["timezone_invalid"], "currency": ["currency_invalid"] }),
    );
}

#[sqlx::test]
async fn trips_s7_a_lowercase_currency_is_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = sign_in_as(&app, "an@example.com", "An").await;

    let response = create_trip(&app, &token, trip_body_with(json!({ "currency": "vnd" }))).await;

    assert_field_errors(&response, json!({ "currency": ["currency_invalid"] }));
}

#[sqlx::test]
async fn trips_s8_a_too_long_destination_and_description_are_rejected(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = sign_in_as(&app, "an@example.com", "An").await;

    let response = create_trip(
        &app,
        &token,
        trip_body_with(json!({ "destination": "a".repeat(101), "description": "a".repeat(2001) })),
    )
    .await;

    assert_field_errors(
        &response,
        json!({ "destination": ["destination_length"], "description": ["description_length"] }),
    );
}

#[sqlx::test]
async fn trips_s8_optional_texts_may_be_omitted(db: PgPool) {
    let app = helpers::build_test_app(db);
    let token = sign_in_as(&app, "an@example.com", "An").await;
    let mut body = trip_body();
    body.as_object_mut().unwrap().remove("destination");
    body.as_object_mut().unwrap().remove("description");

    let response = create_trip(&app, &token, body).await;

    assert_eq!(response.status, StatusCode::CREATED);
}
