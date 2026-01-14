//! Configuration Management
//!
//! Centralized configuration loading from environment variables and config files
//! Supports multiple environments (dev, staging, production)

use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::env;
use std::path::Path;

/// Application configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    pub server: ServerConfig,
    pub database: DatabaseConfig,
    pub llm: LLMConfig,
    pub data_sources: DataSourcesConfig,
    pub trading: TradingConfig,
    pub logging: LoggingConfig,
    pub environment: Environment,
}

/// Server configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerConfig {
    pub host: String,
    pub port: u16,
    pub workers: Option<usize>,
}

/// Database configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DatabaseConfig {
    pub url: String,
    pub max_connections: u32,
    pub min_connections: u32,
    pub connection_timeout_secs: u64,
}

/// LLM configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LLMConfig {
    pub api_key: String,
    pub model: String,
    pub max_tokens: u32,
    pub temperature: f32,
    pub timeout_secs: u64,
}

/// Data sources configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DataSourcesConfig {
    pub yahoo_finance: YahooConfig,
    pub alpha_vantage: AlphaVantageConfig,
    pub polygon: PolygonConfig,
}

/// Yahoo Finance configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct YahooConfig {
    pub base_url: String,
    pub timeout_secs: u64,
    pub rate_limit_per_minute: u32,
}

/// Alpha Vantage configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlphaVantageConfig {
    pub api_key: String,
    pub base_url: String,
    pub timeout_secs: u64,
    pub calls_per_day: u32,
    pub calls_per_minute: u32,
}

/// Polygon.io configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PolygonConfig {
    pub api_key: String,
    pub ws_url: String,
    pub timeout_secs: u64,
}

/// Trading configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TradingConfig {
    pub binance: Option<ExchangeConfig>,
    pub okx: Option<ExchangeConfig>,
    pub default_exchange: String,
    pub max_position_size: f64,
    pub daily_loss_limit: f64,
    pub enable_trading: bool,
}

/// Exchange configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExchangeConfig {
    pub api_key: String,
    pub secret_key: String,
    pub testnet: bool,
    pub base_url: String,
}

/// Logging configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoggingConfig {
    pub level: String,
    pub format: LogFormat,
    pub output: LogOutput,
}

/// Log format
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LogFormat {
    Json,
    Pretty,
    Compact,
}

/// Log output destination
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum LogOutput {
    Stdout,
    Stderr,
    File(String),
}

/// Environment type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Environment {
    Development,
    Staging,
    Production,
    Test,
}

impl AppConfig {
    /// Load configuration from environment variables
    ///
    /// Priority: Environment variables > defaults
    ///
    /// # Example
    /// ```no_run
    /// use investintel_agent::config::AppConfig;
    ///
    /// # fn main() -> anyhow::Result<()> {
    /// let config = AppConfig::load()?;
    /// # Ok(())
    /// # }
    /// ```
    pub fn load() -> Result<Self> {
        // Determine environment
        let environment = env::var("APP_ENV")
            .or_else(|_| env::var("ENVIRONMENT"))
            .unwrap_or_else(|_| "development".to_string());

        let environment = match environment.to_lowercase().as_str() {
            "prod" | "production" => Environment::Production,
            "staging" | "stage" => Environment::Staging,
            "test" | "testing" => Environment::Test,
            _ => Environment::Development,
        };

        // Server configuration
        let server = ServerConfig {
            host: env::var("SERVER_HOST").unwrap_or_else(|_| "127.0.0.1".to_string()),
            port: env::var("SERVER_PORT")
                .unwrap_or_else(|_| "8080".to_string())
                .parse()
                .context("Invalid SERVER_PORT")?,
            workers: env::var("SERVER_WORKERS").ok().map(|v| {
                v.parse().unwrap_or_else(|_| num_cpus::get())
            }),
        };

        // Database configuration
        let database = DatabaseConfig {
            url: env::var("DATABASE_URL").unwrap_or_else(|_| {
                match environment {
                    Environment::Production => "postgresql://user:pass@localhost/investintel",
                    Environment::Staging => "postgresql://user:pass@localhost/investintel_staging",
                    _ => "sqlite://./data/investintel.db",
                }.to_string()
            }),
            max_connections: env::var("DB_MAX_CONNECTIONS")
                .unwrap_or_else(|_| "10".to_string())
                .parse()
                .unwrap_or(10),
            min_connections: env::var("DB_MIN_CONNECTIONS")
                .unwrap_or_else(|_| "1".to_string())
                .parse()
                .unwrap_or(1),
            connection_timeout_secs: env::var("DB_CONNECTION_TIMEOUT")
                .unwrap_or_else(|_| "30".to_string())
                .parse()
                .unwrap_or(30),
        };

        // LLM configuration
        let llm = LLMConfig {
            api_key: env::var("LLM_API_KEY")
                .or_else(|_| env::var("ANTHROPIC_API_KEY"))
                .unwrap_or_else(|_| "".to_string()),
            model: env::var("LLM_MODEL")
                .unwrap_or_else(|_| "claude-sonnet-4-20250514".to_string()),
            max_tokens: env::var("LLM_MAX_TOKENS")
                .unwrap_or_else(|_| "4096".to_string())
                .parse()
                .unwrap_or(4096),
            temperature: env::var("LLM_TEMPERATURE")
                .unwrap_or_else(|_| "0.7".to_string())
                .parse()
                .unwrap_or(0.7),
            timeout_secs: env::var("LLM_TIMEOUT")
                .unwrap_or_else(|_| "60".to_string())
                .parse()
                .unwrap_or(60),
        };

        // Data sources configuration
        let data_sources = DataSourcesConfig {
            yahoo_finance: YahooConfig {
                base_url: env::var("YAHOO_BASE_URL")
                    .unwrap_or_else(|_| "https://query1.finance.yahoo.com".to_string()),
                timeout_secs: env::var("YAHOO_TIMEOUT")
                    .unwrap_or_else(|_| "30".to_string())
                    .parse()
                    .unwrap_or(30),
                rate_limit_per_minute: env::var("YAHOO_RATE_LIMIT")
                    .unwrap_or_else(|_| "120".to_string())
                    .parse()
                    .unwrap_or(120),
            },
            alpha_vantage: AlphaVantageConfig {
                api_key: env::var("ALPHA_VANTAGE_API_KEY").unwrap_or_else(|_| "demo".to_string()),
                base_url: env::var("ALPHA_VANTAGE_BASE_URL")
                    .unwrap_or_else(|_| "https://www.alphavantage.co".to_string()),
                timeout_secs: env::var("ALPHA_VANTAGE_TIMEOUT")
                    .unwrap_or_else(|_| "30".to_string())
                    .parse()
                    .unwrap_or(30),
                calls_per_day: env::var("ALPHA_VANTAGE_CALLS_PER_DAY")
                    .unwrap_or_else(|_| "500".to_string())
                    .parse()
                    .unwrap_or(500),
                calls_per_minute: env::var("ALPHA_VANTAGE_CALLS_PER_MINUTE")
                    .unwrap_or_else(|_| "5".to_string())
                    .parse()
                    .unwrap_or(5),
            },
            polygon: PolygonConfig {
                api_key: env::var("POLYGON_API_KEY").unwrap_or_else(|_| "".to_string()),
                ws_url: env::var("POLYGON_WS_URL")
                    .unwrap_or_else(|_| "wss://stream.polygon.io/stocks".to_string()),
                timeout_secs: env::var("POLYGON_TIMEOUT")
                    .unwrap_or_else(|_| "30".to_string())
                    .parse()
                    .unwrap_or(30),
            },
        };

        // Trading configuration
        let default_exchange = env::var("DEFAULT_EXCHANGE")
            .unwrap_or_else(|_| "binance".to_string());

        let trading = TradingConfig {
            binance: if default_exchange == "binance" || env::var("BINANCE_API_KEY").is_ok() {
                Some(ExchangeConfig {
                    api_key: env::var("BINANCE_API_KEY").unwrap_or_else(|_| "".to_string()),
                    secret_key: env::var("BINANCE_SECRET_KEY").unwrap_or_else(|_| "".to_string()),
                    testnet: env::var("BINANCE_TESTNET")
                        .unwrap_or_else(|_| "true".to_string())
                        .parse()
                        .unwrap_or(true),
                    base_url: if env::var("BINANCE_TESTNET").unwrap_or_else(|_| "true".to_string()) == "true" {
                        "https://testnet.binancefuture.com".to_string()
                    } else {
                        "https://fapi.binance.com".to_string()
                    },
                })
            } else {
                None
            },
            okx: if default_exchange == "okx" || env::var("OKX_API_KEY").is_ok() {
                Some(ExchangeConfig {
                    api_key: env::var("OKX_API_KEY").unwrap_or_else(|_| "".to_string()),
                    secret_key: env::var("OKX_SECRET_KEY").unwrap_or_else(|_| "".to_string()),
                    testnet: env::var("OKX_TESTNET")
                        .unwrap_or_else(|_| "true".to_string())
                        .parse()
                        .unwrap_or(true),
                    base_url: if env::var("OKX_TESTNET").unwrap_or_else(|_| "true".to_string()) == "true" {
                        "https://www.okx.com".to_string()
                    } else {
                        "https://aws.okx.com".to_string()
                    },
                })
            } else {
                None
            },
            default_exchange,
            max_position_size: env::var("MAX_POSITION_SIZE")
                .unwrap_or_else(|_| "1000.0".to_string())
                .parse()
                .unwrap_or(1000.0),
            daily_loss_limit: env::var("DAILY_LOSS_LIMIT")
                .unwrap_or_else(|_| "100.0".to_string())
                .parse()
                .unwrap_or(100.0),
            enable_trading: env::var("ENABLE_TRADING")
                .unwrap_or_else(|_| "false".to_string())
                .parse()
                .unwrap_or(false),
        };

        // Logging configuration
        let logging = LoggingConfig {
            level: env::var("LOG_LEVEL").unwrap_or_else(|_| {
                match environment {
                    Environment::Production => "info".to_string(),
                    Environment::Staging => "debug".to_string(),
                    _ => "trace".to_string(),
                }
            }),
            format: match env::var("LOG_FORMAT").unwrap_or_else(|_| "pretty".to_string()).as_str() {
                "json" => LogFormat::Json,
                "compact" => LogFormat::Compact,
                _ => LogFormat::Pretty,
            },
            output: match env::var("LOG_OUTPUT").as_deref() {
                Ok("stderr") => LogOutput::Stderr,
                Ok(file) => LogOutput::File(file.to_string()),
                _ => LogOutput::Stdout,
            },
        };

        Ok(Self {
            server,
            database,
            llm,
            data_sources,
            trading,
            logging,
            environment,
        })
    }

    /// Load configuration from a file (TOML or YAML)
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let path = path.as_ref();

        if !path.exists() {
            anyhow::bail!("Config file not found: {}", path.display());
        }

        let content = std::fs::read_to_string(path)
            .with_context(|| format!("Failed to read config file: {}", path.display()))?;

        // Try TOML first, then YAML
        if path.extension().map_or(false, |e| e == "toml") {
            let config: Self = toml::from_str(&content)
                .context("Failed to parse TOML config")?;
            Ok(config)
        } else if path.extension().map_or(false, |e| e == "yaml" || e == "yml") {
            let config: Self = serde_yaml::from_str(&content)
                .context("Failed to parse YAML config")?;
            Ok(config)
        } else {
            anyhow::bail!("Unsupported config file format. Use .toml or .yaml");
        }
    }

    /// Validate configuration
    pub fn validate(&self) -> Result<()> {
        // Validate LLM config
        if self.llm.api_key.is_empty() && self.environment == Environment::Production {
            anyhow::bail!("LLM_API_KEY is required in production");
        }

        // Validate trading config
        if self.trading.enable_trading {
            if self.trading.default_exchange == "binance" {
                if let Some(ref binance) = self.trading.binance {
                    if binance.api_key.is_empty() || binance.secret_key.is_empty() {
                        anyhow::bail!("BINANCE_API_KEY and BINANCE_SECRET_KEY are required when trading is enabled");
                    }
                }
            } else if self.trading.default_exchange == "okx" {
                if let Some(ref okx) = self.trading.okx {
                    if okx.api_key.is_empty() || okx.secret_key.is_empty() {
                        anyhow::bail!("OKX_API_KEY and OKX_SECRET_KEY are required when trading is enabled");
                    }
                }
            }
        }

        // Validate database config
        if self.database.url.is_empty() {
            anyhow::bail!("DATABASE_URL is required");
        }

        Ok(())
    }

    /// Check if running in production
    pub fn is_production(&self) -> bool {
        self.environment == Environment::Production
    }

    /// Check if running in development
    pub fn is_development(&self) -> bool {
        self.environment == Environment::Development
    }

    /// Check if running in test
    pub fn is_test(&self) -> bool {
        self.environment == Environment::Test
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_config_load_defaults() {
        // Set minimal environment
        env::set_var("APP_ENV", "test");

        let config = AppConfig::load();
        assert!(config.is_ok());
        let config = config.unwrap();

        assert_eq!(config.environment, Environment::Test);
        assert!(!config.trading.enable_trading);
    }

    #[test]
    fn test_config_validation_production() {
        let mut config = AppConfig::load().unwrap();
        config.environment = Environment::Production;
        config.llm.api_key = "".to_string();

        let result = config.validate();
        assert!(result.is_err());
    }

    #[test]
    fn test_environment_checks() {
        let mut config = AppConfig::load().unwrap();

        config.environment = Environment::Production;
        assert!(config.is_production());
        assert!(!config.is_development());

        config.environment = Environment::Development;
        assert!(config.is_development());
        assert!(!config.is_production());

        config.environment = Environment::Test;
        assert!(config.is_test());
    }
}
