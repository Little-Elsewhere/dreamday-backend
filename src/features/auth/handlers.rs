use axum::Json;
use axum::extract::State;
use axum::http::StatusCode;

use crate::app::AppState;
use crate::features::auth::dto::{
    ChangePasswordRequest, EmailRequest, LoginRequest, LoginResponse, RegisterRequest,
    ResetPasswordRequest, VerifyEmailRequest,
};
use crate::features::auth::extract::CurrentUser;
use crate::features::auth::model::{
    Credentials, EmailAddress, PasswordChange, PasswordReset, Registration,
};
use crate::features::auth::service;
use crate::http::error::AppError;
use crate::http::extract::AppJson;
use crate::shared::locale::Locale;

pub(crate) async fn register(
    State(state): State<AppState>,
    locale: Locale,
    AppJson(request): AppJson<RegisterRequest>,
) -> Result<StatusCode, AppError> {
    let registration = Registration::try_from(request)?;
    service::register(&state, registration, locale).await?;
    Ok(StatusCode::ACCEPTED)
}

pub(crate) async fn verify_email(
    State(state): State<AppState>,
    AppJson(request): AppJson<VerifyEmailRequest>,
) -> Result<StatusCode, AppError> {
    service::verify_email(&state, &request.token).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn resend_verification(
    State(state): State<AppState>,
    locale: Locale,
    AppJson(request): AppJson<EmailRequest>,
) -> Result<StatusCode, AppError> {
    let email = EmailAddress::try_from(request)?;
    service::resend_verification(&state, email, locale);
    Ok(StatusCode::ACCEPTED)
}

pub(crate) async fn login(
    State(state): State<AppState>,
    AppJson(request): AppJson<LoginRequest>,
) -> Result<Json<LoginResponse>, AppError> {
    let credentials = Credentials::try_from(request)?;
    let token = service::login(&state, credentials).await?;
    Ok(Json(LoginResponse { token }))
}

pub(crate) async fn session(_current_user: CurrentUser) -> StatusCode {
    StatusCode::NO_CONTENT
}

pub(crate) async fn logout(
    State(state): State<AppState>,
    current_user: CurrentUser,
) -> Result<StatusCode, AppError> {
    service::logout(&state, current_user).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn forgot_password(
    State(state): State<AppState>,
    locale: Locale,
    AppJson(request): AppJson<EmailRequest>,
) -> Result<StatusCode, AppError> {
    let email = EmailAddress::try_from(request)?;
    service::forgot_password(&state, email, locale);
    Ok(StatusCode::ACCEPTED)
}

pub(crate) async fn reset_password(
    State(state): State<AppState>,
    AppJson(request): AppJson<ResetPasswordRequest>,
) -> Result<StatusCode, AppError> {
    let password_reset = PasswordReset::try_from(request)?;
    service::reset_password(&state, password_reset).await?;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn change_password(
    State(state): State<AppState>,
    current_user: CurrentUser,
    AppJson(request): AppJson<ChangePasswordRequest>,
) -> Result<StatusCode, AppError> {
    let password_change = PasswordChange::try_from(request)?;
    service::change_password(&state, current_user, password_change).await?;
    Ok(StatusCode::NO_CONTENT)
}
