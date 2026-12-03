use chrono::{DateTime, Utc};
use sqlx::PgConnection;
use uuid::Uuid;

use crate::features::auth::constants::EMAIL_TOKEN_LIFETIME;
use crate::features::auth::db::email_tokens::{self, NewEmailToken};
use crate::features::auth::model::TokenPurpose;
use crate::features::auth::security::token::generate_token;

pub(super) async fn issue_verification_token(
    conn: &mut PgConnection,
    user_id: Uuid,
    now: DateTime<Utc>,
) -> Result<String, sqlx::Error> {
    email_tokens::revoke_email_tokens(conn, user_id, TokenPurpose::VerifyEmail, now).await?;
    let (token, token_hash) = generate_token();
    let email_token = NewEmailToken {
        user_id,
        purpose: TokenPurpose::VerifyEmail,
        token_hash,
        created_at: now,
        expires_at: now + EMAIL_TOKEN_LIFETIME,
    };
    email_tokens::insert_email_token(conn, &email_token).await?;
    Ok(token)
}
