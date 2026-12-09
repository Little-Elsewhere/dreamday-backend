use axum::http::StatusCode;

use crate::features::auth::extract::CurrentUser;

pub(crate) async fn session(_current_user: CurrentUser) -> StatusCode {
    StatusCode::NO_CONTENT
}
