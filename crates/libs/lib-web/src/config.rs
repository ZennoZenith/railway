use lib_utils::envs::{DefaultIfMissing, get_env, get_env_parse};
use std::{net::SocketAddr, str::FromStr, sync::OnceLock};

#[derive(Debug, Default)]
pub enum Environment {
    #[default]
    Local,
    Production,
}

impl Environment {
    pub fn as_str(&self) -> &'static str {
        match self {
            Environment::Local => "local",
            Environment::Production => "production",
        }
    }
}

impl FromStr for Environment {
    type Err = String;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        match value.to_lowercase().as_str() {
            "local" => Ok(Self::Local),
            "production" => Ok(Self::Production),
            other => Err(format!(
                "{} is not a supported environment. Use either `local` or `production`.",
                other
            )),
        }
    }
}

pub fn web_config() -> &'static WebConfig {
    static INSTANCE: OnceLock<WebConfig> = OnceLock::new();

    INSTANCE.get_or_init(|| {
        WebConfig::load_from_env().unwrap_or_else(|ex| {
            panic!("FATAL - WHILE LOADING CONF - Cause: {ex:?}")
        })
    })
}

#[allow(non_snake_case)]
pub struct WebConfig {
    pub TEMPLATE_FOLDER: String,
    pub STATIC_FOLDER: String,
    pub HOST_PORT: SocketAddr,
    pub ENVIRONMENT: Environment,
    pub RATE_LIMITING_PER_MILLISECONDS: u64,
    pub RATE_LIMITING_BURST: u32,
}

impl WebConfig {
    fn load_from_env() -> lib_utils::envs::Result<WebConfig> {
        Ok(WebConfig {
            TEMPLATE_FOLDER: get_env("SERVICE_TEMPLATE_FOLDER")?,
            STATIC_FOLDER: get_env("SERVICE_STATIC_FOLDER")?,
            HOST_PORT: get_env_parse("SERVICE_HOST_PORT")?,
            RATE_LIMITING_PER_MILLISECONDS: get_env_parse(
                "SERVICE_RATE_LIMITING_PER_MILLISECONDS",
            )?,
            RATE_LIMITING_BURST: get_env_parse("SERVICE_RATE_LIMITING_BURST")?,
            ENVIRONMENT: get_env_parse("SERVICE_ENVIRONMENT")
                .default_if_missing()?,
        })
    }
}
