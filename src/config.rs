mod constants;
mod error;

use secrecy::SecretString;

use crate::config::constants::{
    APP_PORT, APP_URL, DATA_ENCRYPTION_KEY, DATA_HMAC_KEY, DATABASE_URL, DEFAULT_PORT,
    MEDIA_PUBLIC_URL, S3_ACCESS_KEY_ID, S3_ENDPOINT, S3_PRIVATE_BUCKET, S3_PUBLIC_BUCKET,
    S3_PUBLIC_ENDPOINT, S3_REGION, S3_SECRET_ACCESS_KEY, SMTP_FROM, SMTP_URL,
};
use crate::shared::crypto::SecretKey;

pub use error::ConfigError;

#[derive(Debug, Clone)]
pub struct Config {
    pub port: u16,
    pub database_url: SecretString,
    pub app_url: String,
    pub media_public_url: String,
    pub smtp_url: SecretString,
    pub smtp_from: String,
    pub data_encryption_key: SecretKey,
    pub data_hmac_key: SecretKey,
    pub s3: S3Config,
}

#[derive(Debug, Clone)]
pub struct S3Config {
    pub endpoint: String,
    pub public_endpoint: String,
    pub region: String,
    pub access_key_id: String,
    pub secret_access_key: SecretString,
    pub public_bucket: String,
    pub private_bucket: String,
}

impl Config {
    pub fn from_env() -> Result<Config, ConfigError> {
        Config::from_lookup(|name| std::env::var(name).ok())
    }

    fn from_lookup(lookup: impl Fn(&str) -> Option<String>) -> Result<Config, ConfigError> {
        let port = match lookup(APP_PORT) {
            None => DEFAULT_PORT,
            Some(value) => match value.trim().parse::<u16>() {
                Ok(port) => port,
                Err(_) => {
                    return Err(ConfigError::Invalid {
                        name: APP_PORT,
                        expected: "a port number",
                    });
                }
            },
        };

        let database_url = SecretString::from(read_required(&lookup, DATABASE_URL)?);
        let app_url = read_required(&lookup, APP_URL)?
            .trim_end_matches('/')
            .to_string();
        let media_public_url = read_required(&lookup, MEDIA_PUBLIC_URL)?
            .trim_end_matches('/')
            .to_string();
        let smtp_url = SecretString::from(read_required(&lookup, SMTP_URL)?);
        let smtp_from = read_required(&lookup, SMTP_FROM)?;

        let data_encryption_key = read_key(&lookup, DATA_ENCRYPTION_KEY)?;
        let data_hmac_key = read_key(&lookup, DATA_HMAC_KEY)?;

        let s3 = S3Config {
            endpoint: read_required(&lookup, S3_ENDPOINT)?,
            public_endpoint: read_required(&lookup, S3_PUBLIC_ENDPOINT)?,
            region: read_required(&lookup, S3_REGION)?,
            access_key_id: read_required(&lookup, S3_ACCESS_KEY_ID)?,
            secret_access_key: SecretString::from(read_required(&lookup, S3_SECRET_ACCESS_KEY)?),
            public_bucket: read_required(&lookup, S3_PUBLIC_BUCKET)?,
            private_bucket: read_required(&lookup, S3_PRIVATE_BUCKET)?,
        };

        Ok(Config {
            port,
            database_url,
            app_url,
            media_public_url,
            smtp_url,
            smtp_from,
            data_encryption_key,
            data_hmac_key,
            s3,
        })
    }
}

fn read_required(
    lookup: &impl Fn(&str) -> Option<String>,
    name: &'static str,
) -> Result<String, ConfigError> {
    match lookup(name) {
        Some(value) if !value.trim().is_empty() => Ok(value),
        _ => Err(ConfigError::Missing { name }),
    }
}

fn read_key(
    lookup: &impl Fn(&str) -> Option<String>,
    name: &'static str,
) -> Result<SecretKey, ConfigError> {
    match lookup(name) {
        Some(value) if !value.trim().is_empty() => {
            SecretKey::from_base64(&value).ok_or(ConfigError::Invalid {
                name,
                expected: "32 bytes encoded as base64",
            })
        }
        _ => Err(ConfigError::Missing { name }),
    }
}

#[cfg(test)]
mod tests {
    use secrecy::ExposeSecret;

    use super::*;

    const DATABASE_URL_VALUE: &str = "postgres://user:secret@localhost:5432/dreamday";
    const ENCRYPTION_KEY: &str = "AQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQEBAQE=";
    const HMAC_KEY: &str = "AgICAgICAgICAgICAgICAgICAgICAgICAgICAgICAgI=";

    const VALID: [(&str, &str); 14] = [
        ("DATABASE_URL", DATABASE_URL_VALUE),
        ("APP_URL", "https://dreamday.example/"),
        ("MEDIA_PUBLIC_URL", "https://media.dreamday.example/public/"),
        ("S3_ENDPOINT", "https://s3.dreamday.example"),
        ("S3_PUBLIC_ENDPOINT", "https://media.dreamday.example"),
        ("S3_REGION", "us-east-1"),
        ("S3_ACCESS_KEY_ID", "access-key"),
        ("S3_SECRET_ACCESS_KEY", "s3-access-password"),
        ("S3_PUBLIC_BUCKET", "public"),
        ("S3_PRIVATE_BUCKET", "private"),
        ("SMTP_URL", "smtp://localhost:1025"),
        ("SMTP_FROM", "Dreamday <no-reply@dreamday.example>"),
        ("DATA_ENCRYPTION_KEY", ENCRYPTION_KEY),
        ("DATA_HMAC_KEY", HMAC_KEY),
    ];

    fn config_with(changes: &[(&str, Option<&str>)]) -> Result<Config, ConfigError> {
        Config::from_lookup(|name| {
            if let Some((_, value)) = changes.iter().find(|(key, _)| *key == name) {
                return value.map(|value| value.to_string());
            }
            VALID
                .iter()
                .find(|(key, _)| *key == name)
                .map(|(_, value)| value.to_string())
        })
    }

    #[test]
    fn uses_default_port_when_app_port_is_unset() {
        let config = config_with(&[]).unwrap();

        assert_eq!(config.port, 8000);
    }

    #[test]
    fn reads_port_from_app_port() {
        let config = config_with(&[("APP_PORT", Some("9000"))]).unwrap();

        assert_eq!(config.port, 9000);
    }

    #[test]
    fn rejects_app_port_that_is_not_a_number() {
        let error = config_with(&[("APP_PORT", Some("abc"))]).unwrap_err();

        assert_eq!(
            error,
            ConfigError::Invalid {
                name: "APP_PORT",
                expected: "a port number",
            }
        );
        assert_eq!(error.to_string(), "APP_PORT must be a port number");
    }

    #[test]
    fn reads_database_url() {
        let config = config_with(&[]).unwrap();

        assert_eq!(config.database_url.expose_secret(), DATABASE_URL_VALUE);
    }

    #[test]
    fn debug_output_hides_the_urls_with_passwords() {
        let config = config_with(&[]).unwrap();

        let debug = format!("{config:?}");

        assert!(!debug.contains("user:secret@"), "{debug}");
        assert!(!debug.contains("smtp://localhost"), "{debug}");
    }

    #[test]
    fn rejects_missing_database_url() {
        let error = config_with(&[("DATABASE_URL", None)]).unwrap_err();

        assert_eq!(
            error,
            ConfigError::Missing {
                name: "DATABASE_URL"
            }
        );
        assert_eq!(error.to_string(), "DATABASE_URL is not set");
    }

    #[test]
    fn rejects_empty_database_url() {
        let error = config_with(&[("DATABASE_URL", Some("  "))]).unwrap_err();

        assert_eq!(
            error,
            ConfigError::Missing {
                name: "DATABASE_URL"
            }
        );
    }

    #[test]
    fn reads_app_url_without_a_trailing_slash() {
        let config = config_with(&[]).unwrap();

        assert_eq!(config.app_url, "https://dreamday.example");
    }

    #[test]
    fn rejects_missing_app_url() {
        let error = config_with(&[("APP_URL", None)]).unwrap_err();

        assert_eq!(error, ConfigError::Missing { name: "APP_URL" });
    }

    #[test]
    fn reads_media_public_url_without_a_trailing_slash() {
        let config = config_with(&[]).unwrap();

        assert_eq!(
            config.media_public_url,
            "https://media.dreamday.example/public"
        );
    }

    #[test]
    fn rejects_missing_media_public_url() {
        let error = config_with(&[("MEDIA_PUBLIC_URL", None)]).unwrap_err();

        assert_eq!(
            error,
            ConfigError::Missing {
                name: "MEDIA_PUBLIC_URL"
            }
        );
    }

    #[test]
    fn reads_the_storage_settings() {
        let config = config_with(&[]).unwrap();

        assert_eq!(config.s3.endpoint, "https://s3.dreamday.example");
        assert_eq!(config.s3.public_endpoint, "https://media.dreamday.example");
        assert_eq!(config.s3.public_bucket, "public");
        assert_eq!(config.s3.private_bucket, "private");
        assert!(!format!("{config:?}").contains("s3-access-password"));
    }

    #[test]
    fn rejects_missing_storage_settings() {
        for name in [
            "S3_ENDPOINT",
            "S3_PUBLIC_ENDPOINT",
            "S3_REGION",
            "S3_ACCESS_KEY_ID",
            "S3_SECRET_ACCESS_KEY",
            "S3_PUBLIC_BUCKET",
            "S3_PRIVATE_BUCKET",
        ] {
            let error = config_with(&[(name, None)]).unwrap_err();

            assert_eq!(error, ConfigError::Missing { name }, "{name}");
        }
    }

    #[test]
    fn rejects_missing_smtp_settings() {
        for name in ["SMTP_URL", "SMTP_FROM"] {
            let error = config_with(&[(name, None)]).unwrap_err();

            assert_eq!(error, ConfigError::Missing { name });
        }
    }

    #[test]
    fn reads_encryption_and_hmac_keys() {
        let config = config_with(&[]).unwrap();

        assert_eq!(
            config.data_encryption_key,
            SecretKey::from_base64(ENCRYPTION_KEY).unwrap()
        );
        assert_eq!(
            config.data_hmac_key,
            SecretKey::from_base64(HMAC_KEY).unwrap()
        );
    }

    #[test]
    fn rejects_missing_keys() {
        for name in ["DATA_ENCRYPTION_KEY", "DATA_HMAC_KEY"] {
            let error = config_with(&[(name, None)]).unwrap_err();

            assert_eq!(error, ConfigError::Missing { name });
        }
    }

    #[test]
    fn rejects_keys_with_the_wrong_length() {
        for name in ["DATA_ENCRYPTION_KEY", "DATA_HMAC_KEY"] {
            let error = config_with(&[(name, Some("AwMDAwMDAwMDAwMDAwMDAw=="))]).unwrap_err();

            assert_eq!(
                error,
                ConfigError::Invalid {
                    name,
                    expected: "32 bytes encoded as base64",
                }
            );
            assert_eq!(
                error.to_string(),
                format!("{name} must be 32 bytes encoded as base64")
            );
        }
    }
}
