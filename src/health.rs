//! Health Check System
//!
//! Provides health check endpoints and status monitoring for the application
//! Monitors data sources, trading systems, and internal services

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::RwLock;

/// Health check status
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum HealthStatus {
    Healthy,
    Degraded,
    Unhealthy,
}

impl HealthStatus {
    pub fn as_str(&self) -> &'static str {
        match self {
            HealthStatus::Healthy => "healthy",
            HealthStatus::Degraded => "degraded",
            HealthStatus::Unhealthy => "unhealthy",
        }
    }
}

/// Health check result for a single component
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ComponentHealth {
    pub name: String,
    pub status: HealthStatus,
    pub message: String,
    pub response_time_ms: u64,
    pub last_check: DateTime<Utc>,
    pub details: HashMap<String, String>,
}

impl ComponentHealth {
    pub fn healthy(name: impl Into<String>, message: impl Into<String>, response_time_ms: u64) -> Self {
        Self {
            name: name.into(),
            status: HealthStatus::Healthy,
            message: message.into(),
            response_time_ms,
            last_check: Utc::now(),
            details: HashMap::new(),
        }
    }

    pub fn degraded(name: impl Into<String>, message: impl Into<String>, response_time_ms: u64) -> Self {
        Self {
            name: name.into(),
            status: HealthStatus::Degraded,
            message: message.into(),
            response_time_ms,
            last_check: Utc::now(),
            details: HashMap::new(),
        }
    }

    pub fn unhealthy(name: impl Into<String>, message: impl Into<String>, response_time_ms: u64) -> Self {
        Self {
            name: name.into(),
            status: HealthStatus::Unhealthy,
            message: message.into(),
            response_time_ms,
            last_check: Utc::now(),
            details: HashMap::new(),
        }
    }
}

/// Overall system health
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SystemHealth {
    pub status: HealthStatus,
    pub timestamp: DateTime<Utc>,
    pub uptime_secs: u64,
    pub components: Vec<ComponentHealth>,
    pub version: String,
}

impl SystemHealth {
    pub fn calculate_status(&mut self) {
        let has_unhealthy = self.components.iter().any(|c| c.status == HealthStatus::Unhealthy);
        let has_degraded = self.components.iter().any(|c| c.status == HealthStatus::Degraded);

        self.status = if has_unhealthy {
            HealthStatus::Unhealthy
        } else if has_degraded {
            HealthStatus::Degraded
        } else {
            HealthStatus::Healthy
        };
    }
}

/// Health checker trait
#[async_trait::async_trait]
pub trait HealthCheck: Send + Sync {
    async fn check_health(&self) -> ComponentHealth;
    fn name(&self) -> &str;
}

/// Health check registry
pub struct HealthChecker {
    start_time: DateTime<Utc>,
    checks: Vec<Box<dyn HealthCheck>>,
    version: String,
}

impl HealthChecker {
    pub fn new(version: impl Into<String>) -> Self {
        Self {
            start_time: Utc::now(),
            checks: Vec::new(),
            version: version.into(),
        }
    }

    pub fn register(&mut self, check: Box<dyn HealthCheck>) {
        self.checks.push(check);
    }

    pub async fn check_all(&self) -> SystemHealth {
        let mut components = Vec::new();

        for check in &self.checks {
            let health = check.check_health().await;
            components.push(health);
        }

        let uptime = (Utc::now() - self.start_time).num_seconds() as u64;

        let mut system_health = SystemHealth {
            status: HealthStatus::Healthy,
            timestamp: Utc::now(),
            uptime_secs: uptime,
            components,
            version: self.version.clone(),
        };

        system_health.calculate_status();
        system_health
    }

    pub async fn check_component(&self, name: &str) -> Option<ComponentHealth> {
        for check in &self.checks {
            if check.name() == name {
                return Some(check.check_health().await);
            }
        }
        None
    }
}

/// Data source health check
pub struct DataSourceHealthCheck {
    name: String,
    check_fn: Arc<dyn Fn() -> Result<(), String> + Send + Sync>,
}

impl DataSourceHealthCheck {
    pub fn new(name: impl Into<String>, check_fn: Arc<dyn Fn() -> Result<(), String> + Send + Sync>) -> Self {
        Self {
            name: name.into(),
            check_fn,
        }
    }
}

#[async_trait::async_trait]
impl HealthCheck for DataSourceHealthCheck {
    async fn check_health(&self) -> ComponentHealth {
        let start = std::time::Instant::now();
        let name = self.name.clone();

        // Run check in blocking task
        let check_fn = self.check_fn.clone();
        let result = tokio::task::spawn_blocking(move || check_fn()).await;
        let response_time = start.elapsed().as_millis() as u64;

        match result {
            Ok(Ok(_)) => ComponentHealth::healthy(name, "OK", response_time),
            Ok(Err(e)) => ComponentHealth::unhealthy(name, e, response_time),
            Err(_) => ComponentHealth::degraded(name, "Check timed out", response_time),
        }
    }

    fn name(&self) -> &str {
        &self.name
    }
}

/// Trading system health check
pub struct TradingHealthCheck {
    name: String,
    enabled: Arc<RwLock<bool>>,
    last_order_time: Arc<RwLock<Option<DateTime<Utc>>>>,
}

impl TradingHealthCheck {
    pub fn new(name: impl Into<String>, enabled: bool) -> Self {
        Self {
            name: name.into(),
            enabled: Arc::new(RwLock::new(enabled)),
            last_order_time: Arc::new(RwLock::new(None)),
        }
    }

    pub async fn update_last_order_time(&self) {
        let mut time = self.last_order_time.write().await;
        *time = Some(Utc::now());
    }
}

#[async_trait::async_trait]
impl HealthCheck for TradingHealthCheck {
    async fn check_health(&self) -> ComponentHealth {
        let start = std::time::Instant::now();
        let name = self.name.clone();
        let enabled = *self.enabled.read().await;
        let last_order = *self.last_order_time.read().await;

        let response_time = start.elapsed().as_millis() as u64;

        if !enabled {
            return ComponentHealth::healthy(name, "Trading disabled", response_time);
        }

        // Check if last order was too long ago (> 5 minutes)
        if let Some(last) = last_order {
            let elapsed = (Utc::now() - last).num_seconds();
            if elapsed > 300 {
                return ComponentHealth::degraded(
                    name,
                    format!("No orders for {} seconds", elapsed),
                    response_time,
                );
            }
        }

        ComponentHealth::healthy(name, "Trading active", response_time)
    }

    fn name(&self) -> &str {
        &self.name
    }
}

/// Memory health check
pub struct MemoryHealthCheck {
    name: String,
    threshold_mb: usize,
}

impl MemoryHealthCheck {
    pub fn new(name: impl Into<String>, threshold_mb: usize) -> Self {
        Self {
            name: name.into(),
            threshold_mb,
        }
    }
}

#[async_trait::async_trait]
impl HealthCheck for MemoryHealthCheck {
    async fn check_health(&self) -> ComponentHealth {
        let start = std::time::Instant::now();
        let name = self.name.clone();

        // Get memory usage
        let memory_usage = get_memory_usage_mb();
        let response_time = start.elapsed().as_millis() as u64;

        let mut health = ComponentHealth {
            name: name.clone(),
            status: HealthStatus::Healthy,
            message: format!("{} MB used", memory_usage),
            response_time_ms: response_time,
            last_check: Utc::now(),
            details: HashMap::new(),
        };

        health.details.insert("usage_mb".to_string(), memory_usage.to_string());
        health.details.insert("threshold_mb".to_string(), self.threshold_mb.to_string());

        if memory_usage > self.threshold_mb {
            health.status = HealthStatus::Degraded;
            health.message = format!("High memory usage: {} MB / {} MB", memory_usage, self.threshold_mb);
        }

        health
    }

    fn name(&self) -> &str {
        &self.name
    }
}

/// Get current memory usage in MB
fn get_memory_usage_mb() -> usize {
    // This is a simplified version - in production you'd want more accurate metrics
    // For now, return a reasonable estimate
    #[cfg(unix)]
    {
        // Try to get RSS from /proc/self/status (Linux)
        if let Ok(output) = std::fs::read_to_string("/proc/self/status") {
            for line in output.lines() {
                if line.starts_with("VmRSS:") {
                    let parts: Vec<&str> = line.split_whitespace().collect();
                    if parts.len() >= 2 {
                        if let Ok(kb) = parts[1].parse::<usize>() {
                            return kb / 1024;
                        }
                    }
                }
            }
        }
    }

    // Fallback: estimate based on allocation
    // This is not accurate but provides some indication
    100 // Default placeholder
}

/// Liveness probe - simple check if service is running
pub async fn liveness() -> Result<()> {
    Ok(())
}

/// Readiness probe - check if service is ready to handle requests
pub async fn readiness() -> Result<()> {
    // Add any readiness checks here
    // For example: database connection, required services, etc.
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_health_status_display() {
        assert_eq!(HealthStatus::Healthy.as_str(), "healthy");
        assert_eq!(HealthStatus::Degraded.as_str(), "degraded");
        assert_eq!(HealthStatus::Unhealthy.as_str(), "unhealthy");
    }

    #[test]
    fn test_component_health_creation() {
        let healthy = ComponentHealth::healthy("test", "OK", 10);
        assert_eq!(healthy.status, HealthStatus::Healthy);
        assert_eq!(healthy.response_time_ms, 10);

        let degraded = ComponentHealth::degraded("test", "Slow", 100);
        assert_eq!(degraded.status, HealthStatus::Degraded);

        let unhealthy = ComponentHealth::unhealthy("test", "Failed", 50);
        assert_eq!(unhealthy.status, HealthStatus::Unhealthy);
    }

    #[tokio::test]
    async fn test_health_checker() {
        let mut checker = HealthChecker::new("1.0.0");

        // Add a mock health check
        let mock_check = MockHealthCheck::new("mock", true);
        checker.register(Box::new(mock_check));

        let health = checker.check_all().await;
        assert_eq!(health.components.len(), 1);
        assert_eq!(health.version, "1.0.0");
    }

    #[tokio::test]
    async fn test_data_source_health_check() {
        let check = Arc::new(|| -> Result<(), String> {
            Ok(())
        });

        let health_check = DataSourceHealthCheck::new("test_source", check);
        let health = health_check.check_health().await;

        assert_eq!(health.status, HealthStatus::Healthy);
        assert_eq!(health.name, "test_source");
    }

    // Mock health check for testing
    struct MockHealthCheck {
        name: String,
        should_pass: bool,
    }

    impl MockHealthCheck {
        fn new(name: impl Into<String>, should_pass: bool) -> Self {
            Self {
                name: name.into(),
                should_pass,
            }
        }
    }

    #[async_trait::async_trait]
    impl HealthCheck for MockHealthCheck {
        async fn check_health(&self) -> ComponentHealth {
            if self.should_pass {
                ComponentHealth::healthy(self.name.clone(), "OK", 10)
            } else {
                ComponentHealth::unhealthy(self.name.clone(), "Failed", 10)
            }
        }

        fn name(&self) -> &str {
            &self.name
        }
    }
}
