//! Circuit Breaker Pattern Implementation
//!
//! Provides circuit breaker functionality for preventing cascading failures
//! and implementing automatic fallback mechanisms

use anyhow::{anyhow, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::sync::Arc;
use std::time::Duration;
use tokio::sync::RwLock;
use tokio::time::{sleep, Instant};

/// Circuit breaker state
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CircuitState {
    Closed,      // Normal operation
    Open,        // Failing, requests blocked
    HalfOpen,    // Attempting recovery
}

impl CircuitState {
    pub fn as_str(&self) -> &'static str {
        match self {
            CircuitState::Closed => "closed",
            CircuitState::Open => "open",
            CircuitState::HalfOpen => "half_open",
        }
    }
}

/// Circuit breaker configuration
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CircuitBreakerConfig {
    /// Number of failures before opening the circuit
    pub failure_threshold: usize,
    /// Number of successes in half-open state to close the circuit
    pub success_threshold: usize,
    /// How long to wait before attempting recovery (half-open)
    pub open_timeout: Duration,
    /// How long to stay in half-open state
    pub half_open_timeout: Duration,
    /// Maximum number of consecutive timeouts allowed
    pub max_timeouts: usize,
}

impl Default for CircuitBreakerConfig {
    fn default() -> Self {
        Self {
            failure_threshold: 5,
            success_threshold: 2,
            open_timeout: Duration::from_secs(60),
            half_open_timeout: Duration::from_secs(30),
            max_timeouts: 3,
        }
    }
}

/// Circuit breaker metrics
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CircuitBreakerMetrics {
    pub state: CircuitState,
    pub failure_count: usize,
    pub success_count: usize,
    pub timeout_count: usize,
    pub last_failure_time: Option<DateTime<Utc>>,
    pub last_success_time: Option<DateTime<Utc>>,
    pub opened_at: Option<DateTime<Utc>>,
    pub total_requests: u64,
    pub total_failures: u64,
}

/// Circuit breaker
pub struct CircuitBreaker {
    name: String,
    config: CircuitBreakerConfig,
    state: Arc<RwLock<CircuitBreakerState>>,
    metrics: Arc<RwLock<CircuitBreakerMetrics>>,
}

#[derive(Debug, Clone)]
struct CircuitBreakerState {
    state: CircuitState,
    failure_count: usize,
    success_count: usize,
    timeout_count: usize,
    last_failure_time: Option<DateTime<Utc>>,
    last_success_time: Option<DateTime<Utc>>,
    opened_at: Option<DateTime<Utc>>,
    total_requests: u64,
    total_failures: u64,
}

impl CircuitBreaker {
    pub fn new(name: impl Into<String>, config: CircuitBreakerConfig) -> Self {
        Self {
            name: name.into(),
            config,
            state: Arc::new(RwLock::new(CircuitBreakerState {
                state: CircuitState::Closed,
                failure_count: 0,
                success_count: 0,
                timeout_count: 0,
                last_failure_time: None,
                last_success_time: None,
                opened_at: None,
                total_requests: 0,
                total_failures: 0,
            })),
            metrics: Arc::new(RwLock::new(CircuitBreakerMetrics {
                state: CircuitState::Closed,
                failure_count: 0,
                success_count: 0,
                timeout_count: 0,
                last_failure_time: None,
                last_success_time: None,
                opened_at: None,
                total_requests: 0,
                total_failures: 0,
            })),
        }
    }

    pub fn with_defaults(name: impl Into<String>) -> Self {
        Self::new(name, CircuitBreakerConfig::default())
    }

    /// Execute a function with circuit breaker protection
    pub async fn call<F, T, E>(&self, f: F) -> Result<T>
    where
        F: FnOnce() -> Result<T, E> + Send + 'static,
        E: std::error::Error + Send + Sync + 'static,
        T: Send + 'static,
    {
        // Check if we should allow the request
        self.acquire_permission().await?;

        // Execute the function
        let result = tokio::task::spawn_blocking(f).await;

        match result {
            Ok(Ok(value)) => {
                self.record_success().await;
                Ok(value)
            }
            Ok(Err(e)) => {
                self.record_failure().await;
                Err(anyhow::anyhow!("{}", e))
            }
            Err(e) => {
                self.record_failure().await;
                Err(anyhow::anyhow!("Task join error: {}", e))
            }
        }
    }

    /// Execute an async function with circuit breaker protection
    pub async fn call_async<F, T, E>(&self, f: F) -> Result<T>
    where
        F: std::future::Future<Output = Result<T, E>> + Send + 'static,
        E: std::error::Error + Send + Sync + 'static,
    {
        // Check if we should allow the request
        self.acquire_permission().await?;

        // Execute the async function
        match f.await {
            Ok(value) => {
                self.record_success().await;
                Ok(value)
            }
            Err(e) => {
                self.record_failure().await;
                Err(anyhow::anyhow!("{}", e))
            }
        }
    }

    /// Check if we should allow the request
    async fn acquire_permission(&self) -> Result<()> {
        let mut state = self.state.write().await;
        state.total_requests += 1;

        // Update metrics
        let mut metrics = self.metrics.write().await;
        metrics.total_requests = state.total_requests;
        metrics.state = state.state;

        match state.state {
            CircuitState::Closed => {
                // Check if we should open the circuit
                if state.failure_count >= self.config.failure_threshold
                    || state.timeout_count >= self.config.max_timeouts
                {
                    self.open_circuit(&mut state).await;
                    return Err(anyhow::anyhow!("Circuit breaker '{}' is OPEN", self.name));
                }
                Ok(())
            }
            CircuitState::Open => {
                // Check if we should attempt recovery
                if let Some(opened_at) = state.opened_at {
                    let elapsed = Utc::now() - opened_at;
                    if elapsed.num_seconds() as u64 >= self.config.open_timeout.as_secs() {
                        // Transition to half-open
                        self.transition_to_half_open(&mut state).await;
                        return Ok(()); // Allow one request through
                    }
                }
                Err(anyhow::anyhow!("Circuit breaker '{}' is OPEN", self.name))
            }
            CircuitState::HalfOpen => {
                // Allow one request to test recovery
                Ok(())
            }
        }
    }

    /// Record a successful call
    async fn record_success(&self) {
        let mut state = self.state.write().await;
        let now = Utc::now();
        state.last_success_time = Some(now);

        match state.state {
            CircuitState::Closed => {
                state.success_count += 1;
                // Reset failure count on success in closed state
                state.failure_count = 0;
                state.timeout_count = 0;
            }
            CircuitState::HalfOpen => {
                state.success_count += 1;
                if state.success_count >= self.config.success_threshold {
                    self.close_circuit(&mut state).await;
                }
            }
            _ => {}
        }

        // Update metrics
        let mut metrics = self.metrics.write().await;
        metrics.success_count = state.success_count;
        metrics.last_success_time = state.last_success_time;
        metrics.state = state.state;
    }

    /// Record a failed call
    async fn record_failure(&self) {
        let mut state = self.state.write().await;
        let now = Utc::now();
        state.last_failure_time = Some(now);
        state.failure_count += 1;
        state.total_failures += 1;

        match state.state {
            CircuitState::Closed => {
                // Check if we should open the circuit
                if state.failure_count >= self.config.failure_threshold {
                    self.open_circuit(&mut state).await;
                }
            }
            CircuitState::HalfOpen => {
                // Immediately open on failure in half-open state
                self.open_circuit(&mut state).await;
            }
            CircuitState::Open => {
                // Already open, just update metrics
            }
        }

        // Update metrics
        let mut metrics = self.metrics.write().await;
        metrics.failure_count = state.failure_count;
        metrics.last_failure_time = state.last_failure_time;
        metrics.total_failures = state.total_failures;
        metrics.state = state.state;
    }

    /// Record a timeout
    pub async fn record_timeout(&self) {
        let mut state = self.state.write().await;
        state.timeout_count += 1;

        if state.timeout_count >= self.config.max_timeouts {
            self.open_circuit(&mut state).await;
        }

        // Update metrics
        let mut metrics = self.metrics.write().await;
        metrics.timeout_count = state.timeout_count;
        metrics.state = state.state;
    }

    /// Transition to open state
    async fn open_circuit(&self, state: &mut CircuitBreakerState) {
        state.state = CircuitState::Open;
        state.opened_at = Some(Utc::now());
        state.success_count = 0;

        // Log the state change
        tracing::warn!(
            name = %self.name,
            state = "open",
            failures = state.failure_count,
            "Circuit breaker opened"
        );
    }

    /// Transition to half-open state
    async fn transition_to_half_open(&self, state: &mut CircuitBreakerState) {
        state.state = CircuitState::HalfOpen;
        state.success_count = 0;
        state.failure_count = 0;

        // Log the state change
        tracing::info!(
            name = %self.name,
            state = "half_open",
            "Circuit breaker attempting recovery"
        );
    }

    /// Close the circuit (return to normal operation)
    async fn close_circuit(&self, state: &mut CircuitBreakerState) {
        state.state = CircuitState::Closed;
        state.failure_count = 0;
        state.success_count = 0;
        state.timeout_count = 0;
        state.opened_at = None;

        // Log the state change
        tracing::info!(
            name = %self.name,
            state = "closed",
            "Circuit breaker closed - normal operation resumed"
        );
    }

    /// Get current metrics
    pub async fn get_metrics(&self) -> CircuitBreakerMetrics {
        self.metrics.read().await.clone()
    }

    /// Get current state
    pub async fn get_state(&self) -> CircuitState {
        self.state.read().await.state
    }

    /// Manually reset the circuit breaker
    pub async fn reset(&self) {
        let mut state = self.state.write().await;
        state.state = CircuitState::Closed;
        state.failure_count = 0;
        state.success_count = 0;
        state.timeout_count = 0;
        state.opened_at = None;

        let mut metrics = self.metrics.write().await;
        metrics.state = CircuitState::Closed;
        metrics.failure_count = 0;
        metrics.success_count = 0;
        metrics.timeout_count = 0;

        tracing::info!(name = %self.name, "Circuit breaker manually reset");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::Duration;

    // Define a test error type for all tests
    #[derive(Debug)]
    struct TestError;

    impl std::fmt::Display for TestError {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            write!(f, "TestError")
        }
    }

    impl std::error::Error for TestError {}

    #[tokio::test]
    async fn test_circuit_breaker_success() {
        let cb = CircuitBreaker::with_defaults("test");

        // Successful calls should not open the circuit
        for i in 0..10 {
            let result = cb.call(move || Ok::<usize, TestError>(i)).await;
            assert!(result.is_ok());
        }

        assert_eq!(cb.get_state().await, CircuitState::Closed);
    }

    #[tokio::test]
    async fn test_circuit_breaker_failure() {
        let config = CircuitBreakerConfig {
            failure_threshold: 3,
            ..Default::default()
        };
        let cb = CircuitBreaker::new("test", config);

        // Fail 3 times to open the circuit
        for _ in 0..3 {
            let result = cb.call(|| Err::<(), TestError>(TestError)).await;
            assert!(result.is_err());
        }

        // Circuit should be open now
        assert_eq!(cb.get_state().await, CircuitState::Open);

        // Next call should be rejected
        let result = cb.call(|| Ok::<(), TestError>(())).await;
        assert!(result.is_err());
    }

    #[tokio::test]
    async fn test_circuit_breaker_recovery() {
        let config = CircuitBreakerConfig {
            failure_threshold: 2,
            success_threshold: 2,
            open_timeout: Duration::from_millis(100),
            ..Default::default()
        };
        let cb = CircuitBreaker::new("test", config);

        // Fail twice to open
        for _ in 0..2 {
            let _ = cb.call(|| Err::<(), TestError>(TestError)).await;
        }

        assert_eq!(cb.get_state().await, CircuitState::Open);

        // Wait for open timeout
        sleep(Duration::from_millis(150)).await;

        // Succeed twice to close
        for _ in 0..2 {
            let result = cb.call(|| Ok::<(), TestError>(())).await;
            assert!(result.is_ok());
        }

        // Circuit should be closed now
        assert_eq!(cb.get_state().await, CircuitState::Closed);
    }

    #[tokio::test]
    async fn test_circuit_breaker_metrics() {
        let cb = CircuitBreaker::with_defaults("test");

        // Mix of success and failure
        for _ in 0..3 {
            let _ = cb.call(|| Ok::<(), TestError>(())).await;
        }
        for _ in 0..2 {
            let _ = cb.call(|| Err::<(), TestError>(TestError)).await;
        }

        let metrics = cb.get_metrics().await;
        assert_eq!(metrics.failure_count, 2);
        assert_eq!(metrics.success_count, 3);
        assert_eq!(metrics.total_requests, 5);
    }
}
