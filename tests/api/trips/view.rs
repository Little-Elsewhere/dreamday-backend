use axum::http::StatusCode;
use serde_json::json;
use sqlx::PgPool;

use crate::helpers;
use crate::helpers::TestApp;
use crate::trips::{
    add_member, assert_not_found, create_trip_id, delete_in_db, get_as, set_visibility_in_db,
    sign_in_as,
};

struct Cast {
    an: String,
    binh: String,
    chi: String,
}

async fn cast(app: &TestApp) -> Cast {
    Cast {
        an: sign_in_as(app, "an@example.com", "An").await,
        binh: sign_in_as(app, "binh@example.com", "Bình").await,
        chi: sign_in_as(app, "chi@example.com", "Chi").await,
    }
}

fn names_and_roles(response: &crate::helpers::TestResponse) -> Vec<(String, String)> {
    response
        .json()
        .as_array()
        .unwrap()
        .iter()
        .map(|trip| {
            (
                trip["name"].as_str().unwrap().to_string(),
                trip["role"].as_str().unwrap().to_string(),
            )
        })
        .collect()
}

#[sqlx::test]
async fn trips_s9_the_list_has_only_my_trips_with_my_role_latest_start_first(db: PgPool) {
    let app = helpers::build_test_app(db);
    let people = cast(&app).await;
    create_trip_id(
        &app,
        &people.an,
        json!({ "name": "A", "start_date": "2027-01-10", "end_date": "2027-01-12" }),
    )
    .await;
    let b = create_trip_id(
        &app,
        &people.binh,
        json!({ "name": "B", "start_date": "2027-03-01", "end_date": "2027-03-02" }),
    )
    .await;
    add_member(&app, &b, "an@example.com").await;
    let c = create_trip_id(&app, &people.binh, json!({ "name": "C" })).await;
    set_visibility_in_db(&app, &c, "public").await;

    let response = get_as(&app, "/trips", Some(&people.an)).await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(
        names_and_roles(&response),
        [
            ("B".to_string(), "member".to_string()),
            ("A".to_string(), "owner".to_string())
        ]
    );
}

#[sqlx::test]
async fn trips_s9_the_list_needs_a_session(db: PgPool) {
    let app = helpers::build_test_app(db);

    let response = get_as(&app, "/trips", None).await;

    crate::auth::assert_unauthenticated(&response);
}

#[sqlx::test]
async fn trips_s10_a_deleted_trip_is_not_listed(db: PgPool) {
    let app = helpers::build_test_app(db);
    let people = cast(&app).await;
    let a = create_trip_id(&app, &people.an, json!({ "name": "A" })).await;
    add_member(&app, &a, "binh@example.com").await;
    delete_in_db(&app, &a).await;

    for token in [&people.an, &people.binh] {
        let response = get_as(&app, "/trips", Some(token)).await;

        assert_eq!(response.json(), json!([]));
    }
}

#[sqlx::test]
async fn trips_s11_the_owner_and_a_member_see_the_private_trip_with_their_role(db: PgPool) {
    let app = helpers::build_test_app(db);
    let people = cast(&app).await;
    let id = create_trip_id(&app, &people.an, json!({})).await;
    add_member(&app, &id, "binh@example.com").await;

    let owner = get_as(&app, &format!("/trips/{id}"), Some(&people.an)).await;
    let member = get_as(&app, &format!("/trips/{id}"), Some(&people.binh)).await;

    assert_eq!(owner.status, StatusCode::OK);
    assert_eq!(owner.json()["role"], "owner");
    assert_eq!(owner.json()["name"], "Đà Lạt mùa hoa");
    assert_eq!(member.status, StatusCode::OK);
    assert_eq!(member.json()["role"], "member");
    assert_eq!(member.json()["description"], "Ngắm hoa mai anh đào");
}

#[sqlx::test]
async fn trips_s12_a_private_trip_is_not_found_for_non_members_and_guests(db: PgPool) {
    let app = helpers::build_test_app(db);
    let people = cast(&app).await;
    let id = create_trip_id(&app, &people.an, json!({})).await;
    let unknown = "01900000-0000-7000-8000-000000000000";

    for trip in [id.as_str(), unknown, "not-a-uuid"] {
        assert_not_found(&get_as(&app, &format!("/trips/{trip}"), Some(&people.chi)).await);
        assert_not_found(&get_as(&app, &format!("/public/trips/{trip}"), Some(&people.chi)).await);
        assert_not_found(&get_as(&app, &format!("/public/trips/{trip}"), None).await);
    }
}

#[sqlx::test]
async fn trips_s13_a_non_member_and_a_guest_see_the_same_public_view(db: PgPool) {
    let app = helpers::build_test_app(db);
    let people = cast(&app).await;
    let id = create_trip_id(&app, &people.an, json!({})).await;
    set_visibility_in_db(&app, &id, "public").await;

    let signed_in = get_as(&app, &format!("/public/trips/{id}"), Some(&people.chi)).await;
    let guest = get_as(&app, &format!("/public/trips/{id}"), None).await;
    let internal = get_as(&app, &format!("/trips/{id}"), Some(&people.chi)).await;

    assert_eq!(signed_in.status, StatusCode::OK);
    assert_eq!(signed_in.json(), guest.json());
    assert_not_found(&internal);
}

#[sqlx::test]
async fn trips_s14_a_deleted_trip_is_not_found_for_anyone_but_the_trash(db: PgPool) {
    let app = helpers::build_test_app(db);
    let people = cast(&app).await;
    let id = create_trip_id(&app, &people.an, json!({})).await;
    add_member(&app, &id, "binh@example.com").await;
    set_visibility_in_db(&app, &id, "public").await;
    delete_in_db(&app, &id).await;

    for token in [&people.an, &people.binh, &people.chi] {
        assert_not_found(&get_as(&app, &format!("/trips/{id}"), Some(token)).await);
        assert_not_found(&get_as(&app, &format!("/public/trips/{id}"), Some(token)).await);
    }
    assert_not_found(&get_as(&app, &format!("/public/trips/{id}"), None).await);
}

#[sqlx::test]
async fn trips_s33_the_public_view_has_only_public_fields_and_the_author(db: PgPool) {
    let app = helpers::build_test_app(db);
    let people = cast(&app).await;
    let id = create_trip_id(&app, &people.an, json!({})).await;
    add_member(&app, &id, "binh@example.com").await;
    set_visibility_in_db(&app, &id, "public").await;

    let response = get_as(&app, &format!("/public/trips/{id}"), None).await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(
        response.json(),
        json!({
            "id": id,
            "name": "Đà Lạt mùa hoa",
            "destination": "Đà Lạt",
            "description": "Ngắm hoa mai anh đào",
            "start_date": "2027-01-10",
            "end_date": "2027-01-14",
            "default_timezone": "Asia/Ho_Chi_Minh",
            "currency": "VND",
            "cover_url": null,
            "author": { "display_name": "An", "avatar_url": null },
        })
    );
    assert!(!String::from_utf8_lossy(&response.body).contains("@example.com"));
}
