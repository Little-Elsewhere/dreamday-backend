use axum::extract::State;
use axum::http::StatusCode;

use crate::app::AppState;
use crate::features::auth::dto::ForgotPasswordRequest;
use crate::features::auth::model::EmailAddress;
use crate::features::auth::service;
use crate::http::error::AppError;
use crate::http::extract::AppJson;
use crate::shared::locale::Locale;

pub(crate) async fn forgot_password(
    State(state): State<AppState>,
    locale: Locale,
    AppJson(request): AppJson<ForgotPasswordRequest>,
) -> Result<StatusCode, AppError> {
    let email = EmailAddress::try_from(request)?;
    service::forgot_password(&state, email, locale).await?;
    Ok(StatusCode::ACCEPTED)
}
