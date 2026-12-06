use axum::extract::State;
use axum::http::StatusCode;

use crate::app::AppState;
use crate::features::auth::dto::ResendVerificationRequest;
use crate::features::auth::model::EmailAddress;
use crate::features::auth::service;
use crate::http::error::AppError;
use crate::http::extract::AppJson;
use crate::shared::locale::Locale;

pub(crate) async fn resend_verification(
    State(state): State<AppState>,
    locale: Locale,
    AppJson(request): AppJson<ResendVerificationRequest>,
) -> Result<StatusCode, AppError> {
    let email = EmailAddress::try_from(request)?;
    service::resend_verification(&state, email, locale).await?;
    Ok(StatusCode::ACCEPTED)
}
