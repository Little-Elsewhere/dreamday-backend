use axum::http::StatusCode;
use serde_json::{Value, json};
use sqlx::PgPool;

use crate::helpers;
use crate::helpers::{TestApp, TestResponse};
use crate::trips::{
    add_member, assert_not_found, assert_owner_only, create_trip_id, get_as, set_visibility_in_db,
    sign_in_as,
};

async fn send(app: &TestApp, method: &str, path: &str, token: &str) -> TestResponse {
    app.send_with_authorization(method, path, Some(&format!("Bearer {token}")))
        .await
}

fn names(response: &TestResponse) -> Vec<String> {
    response
        .json()
        .as_array()
        .unwrap()
        .iter()
        .map(|trip| trip["name"].as_str().unwrap().to_string())
        .collect()
}

#[sqlx::test]
async fn trips_s22_the_owner_deletes_the_trip_into_the_trash(db: PgPool) {
    let app = helpers::build_test_app(db);
    let owner = sign_in_as(&app, "an@example.com", "An").await;
    let member = sign_in_as(&app, "binh@example.com", "Bình").await;
    let id = create_trip_id(&app, &owner, json!({ "name": "A" })).await;
    add_member(&app, &id, "binh@example.com").await;
    app.clock
        .set(helpers::get_start_time() + chrono::Duration::hours(1));

    let response = send(&app, "DELETE", &format!("/trips/{id}"), &owner).await;

    assert_eq!(response.status, StatusCode::NO_CONTENT);
    assert_eq!(get_as(&app, "/trips", Some(&owner)).await.json(), json!([]));
    assert_eq!(
        get_as(&app, "/trips", Some(&member)).await.json(),
        json!([])
    );
    let trash = get_as(&app, "/trips/deleted", Some(&owner)).await;
    assert_eq!(trash.status, StatusCode::OK);
    assert_eq!(names(&trash), ["A"]);
    assert_eq!(trash.json()[0]["deleted_at"], "2026-01-15T10:00:00Z");
    assert_eq!(trash.json()[0]["role"], "owner");
}

#[sqlx::test]
async fn trips_s22_the_trash_lists_the_latest_deletion_first(db: PgPool) {
    let app = helpers::build_test_app(db);
    let owner = sign_in_as(&app, "an@example.com", "An").await;
    let first = create_trip_id(&app, &owner, json!({ "name": "First" })).await;
    let second = create_trip_id(&app, &owner, json!({ "name": "Second" })).await;
    send(&app, "DELETE", &format!("/trips/{first}"), &owner).await;
    app.clock
        .set(helpers::get_start_time() + chrono::Duration::hours(1));
    send(&app, "DELETE", &format!("/trips/{second}"), &owner).await;

    let trash = get_as(&app, "/trips/deleted", Some(&owner)).await;

    assert_eq!(names(&trash), ["Second", "First"]);
}

#[sqlx::test]
async fn trips_s23_the_owner_restores_the_trip_as_it_was(db: PgPool) {
    let app = helpers::build_test_app(db);
    let owner = sign_in_as(&app, "an@example.com", "An").await;
    let member = sign_in_as(&app, "binh@example.com", "Bình").await;
    let id = create_trip_id(&app, &owner, json!({})).await;
    add_member(&app, &id, "binh@example.com").await;
    set_visibility_in_db(&app, &id, "public").await;
    let before = get_as(&app, &format!("/trips/{id}"), Some(&owner))
        .await
        .json();
    send(&app, "DELETE", &format!("/trips/{id}"), &owner).await;

    let response = send(&app, "POST", &format!("/trips/{id}/restore"), &owner).await;

    assert_eq!(response.status, StatusCode::OK);
    assert_eq!(response.json(), before);
    assert_eq!(
        get_as(&app, &format!("/trips/{id}"), Some(&owner))
            .await
            .json(),
        before
    );
    assert_eq!(
        get_as(&app, &format!("/trips/{id}"), Some(&member))
            .await
            .json()["role"],
        "member"
    );
    assert_eq!(
        get_as(&app, &format!("/public/trips/{id}"), None)
            .await
            .status,
        StatusCode::OK
    );
    assert_eq!(
        get_as(&app, "/trips/deleted", Some(&owner)).await.json(),
        json!([])
    );
}

#[sqlx::test]
async fn trips_s23_restoring_a_trip_that_is_not_deleted_is_not_found(db: PgPool) {
    let app = helpers::build_test_app(db);
    let owner = sign_in_as(&app, "an@example.com", "An").await;
    let id = create_trip_id(&app, &owner, json!({})).await;

    let response = send(&app, "POST", &format!("/trips/{id}/restore"), &owner).await;

    assert_not_found(&response);
}

#[sqlx::test]
async fn trips_s24_a_member_or_non_member_cannot_delete_the_trip(db: PgPool) {
    let app = helpers::build_test_app(db);
    let owner = sign_in_as(&app, "an@example.com", "An").await;
    let member = sign_in_as(&app, "binh@example.com", "Bình").await;
    let stranger = sign_in_as(&app, "chi@example.com", "Chi").await;
    let id = create_trip_id(&app, &owner, json!({})).await;
    add_member(&app, &id, "binh@example.com").await;
    set_visibility_in_db(&app, &id, "public").await;

    let by_member = send(&app, "DELETE", &format!("/trips/{id}"), &member).await;
    let by_stranger = send(&app, "DELETE", &format!("/trips/{id}"), &stranger).await;

    assert_owner_only(&by_member);
    assert_not_found(&by_stranger);
    assert_eq!(
        get_as(&app, &format!("/trips/{id}"), Some(&owner))
            .await
            .status,
        StatusCode::OK
    );
}

#[sqlx::test]
async fn trips_s25_the_trash_belongs_to_the_owner_only(db: PgPool) {
    let app = helpers::build_test_app(db);
    let owner = sign_in_as(&app, "an@example.com", "An").await;
    let member = sign_in_as(&app, "binh@example.com", "Bình").await;
    let id = create_trip_id(&app, &owner, json!({})).await;
    add_member(&app, &id, "binh@example.com").await;
    send(&app, "DELETE", &format!("/trips/{id}"), &owner).await;

    let trash = get_as(&app, "/trips/deleted", Some(&member)).await;
    let restore = send(&app, "POST", &format!("/trips/{id}/restore"), &member).await;

    assert_eq!(trash.json(), Value::Array(vec![]));
    assert_not_found(&restore);
    assert_eq!(
        names(&get_as(&app, "/trips/deleted", Some(&owner)).await).len(),
        1
    );
}
