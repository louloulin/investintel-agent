//! Monitoring and Metrics System
//!
//! Provides application metrics, performance monitoring, and alerting
//! Based on Prometheus metrics format

use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::RwLock;

/// Metric type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum MetricType {
    Counter,
    Gauge,
    Histogram,
    Summary,
}

/// Metric value
#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum MetricValue {
    Counter(u64),
    Gauge(i64),
    Histogram(Vec<f64>),
    Summary { count: u64, sum: f64, quantiles: Vec<(f64, f64)> },
}

/// Metric data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Metric {
    pub name: String,
    pub description: String,
    pub metric_type: MetricType,
    pub value: MetricValue,
    pub labels: HashMap<String, String>,
    pub timestamp: DateTime<Utc>,
}

/// Metrics registry
pub struct MetricsRegistry {
    metrics: Arc<RwLock<Vec<Metric>>>,
    counters: Arc<RwLock<HashMap<String, Arc<AtomicU64>>>>,
}

impl MetricsRegistry {
    pub fn new() -> Self {
        Self {
            metrics: Arc::new(RwLock::new(Vec::new())),
            counters: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    /// Record a counter metric
    pub async fn increment_counter(&self, name: &str, value: u64) {
        let mut counters = self.counters.write().await;
        let counter = counters.entry(name.to_string()).or_insert_with(|| {
            Arc::new(AtomicU64::new(0))
        });
        counter.fetch_add(value, Ordering::Relaxed);
    }

    /// Set a gauge metric
    pub async fn set_gauge(&self, name: &str, value: i64, labels: HashMap<String, String>) {
        let metric = Metric {
            name: name.to_string(),
            description: String::new(),
            metric_type: MetricType::Gauge,
            value: MetricValue::Gauge(value),
            labels,
            timestamp: Utc::now(),
        };
        self.add_metric(metric).await;
    }

    /// Record a histogram value
    pub async fn record_histogram(&self, name: &str, value: f64, labels: HashMap<String, String>) {
        let mut metrics = self.metrics.write().await;

        // Find existing histogram or create new one
        let metric = metrics.iter_mut().find(|m| m.name == name);

        if let Some(m) = metric {
            if let MetricValue::Histogram(ref mut values) = m.value {
                values.push(value);
            }
        } else {
            let new_metric = Metric {
                name: name.to_string(),
                description: String::new(),
                metric_type: MetricType::Histogram,
                value: MetricValue::Histogram(vec![value]),
                labels,
                timestamp: Utc::now(),
            };
            metrics.push(new_metric);
        }
    }

    /// Add a custom metric
    pub async fn add_metric(&self, metric: Metric) {
        let mut metrics = self.metrics.write().await;
        metrics.push(metric);
    }

    /// Get all metrics in Prometheus format
    pub async fn get_metrics_prometheus(&self) -> String {
        let counters = self.counters.read().await;
        let metrics = self.metrics.read().await;

        let mut output = String::new();

        // Add counters
        for (name, counter) in counters.iter() {
            let value = counter.load(Ordering::Relaxed);
            output.push_str(&format!("# TYPE {} counter\n", name));
            output.push_str(&format!("{} {}\n\n", name, value));
        }

        // Add other metrics
        for metric in metrics.iter() {
            output.push_str(&format!("# TYPE {} {:?}\n", metric.name, metric.metric_type));

            let labels_str = if metric.labels.is_empty() {
                String::new()
            } else {
                let labels: Vec<String> = metric.labels.iter()
                    .map(|(k, v)| format!("{}=\"{}\"", k, v))
                    .collect();
                format!("{{{}}}", labels.join(","))
            };

            match &metric.value {
                MetricValue::Counter(v) => {
                    output.push_str(&format!("{}{} {}\n", metric.name, labels_str, v));
                }
                MetricValue::Gauge(v) => {
                    output.push_str(&format!("{}{} {}\n", metric.name, labels_str, v));
                }
                MetricValue::Histogram(values) => {
                    if !values.is_empty() {
                        let sum: f64 = values.iter().sum();
                        let count = values.len();
                        output.push_str(&format!("{}_count{} {}\n", metric.name, labels_str, count));
                        output.push_str(&format!("{}_sum{} {}\n", metric.name, labels_str, sum));
                    }
                }
                MetricValue::Summary { count, sum, quantiles } => {
                    output.push_str(&format!("{}_count{} {}\n", metric.name, labels_str, count));
                    output.push_str(&format!("{}_sum{} {}\n", metric.name, labels_str, sum));
                    for (q, v) in quantiles {
                        output.push_str(&format!("{}{{{},quantile=\"{}}} {}\n",
                            metric.name, labels_str, q, v));
                    }
                }
            }
            output.push('\n');
        }

        output
    }

    /// Get all metrics as JSON
    pub async fn get_metrics_json(&self) -> Vec<Metric> {
        let counters = self.counters.read().await;
        let metrics = self.metrics.read().await;
        let mut result = Vec::new();

        // Convert counters to metrics
        for (name, counter) in counters.iter() {
            result.push(Metric {
                name: name.clone(),
                description: String::new(),
                metric_type: MetricType::Counter,
                value: MetricValue::Counter(counter.load(Ordering::Relaxed)),
                labels: HashMap::new(),
                timestamp: Utc::now(),
            });
        }

        result.append(&mut metrics.clone());
        result
    }

    /// Clear all metrics
    pub async fn clear(&self) {
        let mut metrics = self.metrics.write().await;
        metrics.clear();
    }
}

impl Default for MetricsRegistry {
    fn default() -> Self {
        Self::new()
    }
}

/// Performance tracker
pub struct PerformanceTracker {
    registry: Arc<MetricsRegistry>,
    operation_name: String,
    start_time: std::time::Instant,
}

impl PerformanceTracker {
    pub fn new(registry: Arc<MetricsRegistry>, operation_name: impl Into<String>) -> Self {
        Self {
            registry,
            operation_name: operation_name.into(),
            start_time: std::time::Instant::now(),
        }
    }

    pub async fn finish(self) {
        let elapsed = self.start_time.elapsed().as_millis() as f64;

        let mut labels = HashMap::new();
        labels.insert("operation".to_string(), self.operation_name.clone());

        self.registry.record_histogram(
            &format!("{}_duration_ms", self.operation_name),
            elapsed,
            labels,
        ).await;
    }
}

/// Alert severity
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertSeverity {
    Info,
    Warning,
    Critical,
}

/// Alert type
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub enum AlertType {
    HighErrorRate,
    HighLatency,
    ServiceDown,
    HighMemoryUsage,
    Custom(String),
}

/// Alert
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Alert {
    pub id: String,
    pub alert_type: AlertType,
    pub severity: AlertSeverity,
    pub message: String,
    pub source: String,
    pub timestamp: DateTime<Utc>,
    pub resolved: bool,
}

/// Alert manager
pub struct AlertManager {
    alerts: Arc<RwLock<Vec<Alert>>>,
    thresholds: AlertThresholds,
}

/// Alert thresholds
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AlertThresholds {
    pub error_rate_threshold: f64,
    pub latency_threshold_ms: f64,
    pub memory_threshold_mb: usize,
    pub alert_window_secs: u64,
}

impl Default for AlertThresholds {
    fn default() -> Self {
        Self {
            error_rate_threshold: 0.05, // 5%
            latency_threshold_ms: 1000.0,
            memory_threshold_mb: 1024,
            alert_window_secs: 300,
        }
    }
}

impl AlertManager {
    pub fn new(thresholds: AlertThresholds) -> Self {
        Self {
            alerts: Arc::new(RwLock::new(Vec::new())),
            thresholds,
        }
    }

    pub async fn trigger_alert(&self, alert_type: AlertType, severity: AlertSeverity, message: String) {
        let alert = Alert {
            id: uuid::Uuid::new_v4().to_string(),
            alert_type,
            severity,
            message,
            source: "investintel-agent".to_string(),
            timestamp: Utc::now(),
            resolved: false,
        };

        let mut alerts = self.alerts.write().await;
        alerts.push(alert);
    }

    pub async fn get_active_alerts(&self) -> Vec<Alert> {
        let alerts = self.alerts.read().await;
        alerts.iter().filter(|a| !a.resolved).cloned().collect()
    }

    pub async fn resolve_alert(&self, id: &str) -> Result<()> {
        let mut alerts = self.alerts.write().await;
        if let Some(alert) = alerts.iter_mut().find(|a| a.id == id) {
            alert.resolved = true;
            Ok(())
        } else {
            anyhow::bail!("Alert not found: {}", id)
        }
    }

    pub async fn check_metrics(&self, metrics: &[Metric]) {
        for metric in metrics {
            self.check_metric(metric).await;
        }
    }

    async fn check_metric(&self, metric: &Metric) {
        match metric.name.as_str() {
            name if name.contains("error_rate") => {
                if let MetricValue::Gauge(value) = metric.value {
                    let rate = value as f64 / 100.0;
                    if rate > self.thresholds.error_rate_threshold {
                        self.trigger_alert(
                            AlertType::HighErrorRate,
                            AlertSeverity::Critical,
                            format!("High error rate: {:.2}%", rate * 100.0),
                        ).await;
                    }
                }
            }
            name if name.contains("duration_ms") => {
                if let MetricValue::Histogram(values) = &metric.value {
                    if let Some(&avg) = values.iter().max_by(|a, b| a.partial_cmp(b).unwrap()) {
                        if avg > self.thresholds.latency_threshold_ms {
                            self.trigger_alert(
                                AlertType::HighLatency,
                                AlertSeverity::Warning,
                                format!("High latency: {:.2} ms", avg),
                            ).await;
                        }
                    }
                }
            }
            _ => {}
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_metrics_registry() {
        let registry = MetricsRegistry::new();

        // Test counter
        registry.increment_counter("test_counter", 1).await;
        registry.increment_counter("test_counter", 5).await;

        let metrics = registry.get_metrics_json().await;
        let counter = metrics.iter().find(|m| m.name == "test_counter");
        assert!(counter.is_some());

        // Test gauge
        let mut labels = HashMap::new();
        labels.insert("label".to_string(), "value".to_string());
        registry.set_gauge("test_gauge", 42, labels).await;

        // Test histogram
        registry.record_histogram("test_histogram", 100.0, HashMap::new()).await;
        registry.record_histogram("test_histogram", 200.0, HashMap::new()).await;
    }

    #[tokio::test]
    async fn test_performance_tracker() {
        let registry = Arc::new(MetricsRegistry::new());
        {
            let tracker = PerformanceTracker::new(registry.clone(), "test_operation");
            // Simulate work
            tokio::time::sleep(tokio::time::Duration::from_millis(10)).await;
            tracker.finish().await;
        } // tracker drops here

        let metrics = registry.get_metrics_json().await;
        assert!(metrics.iter().any(|m| m.name == "test_operation_duration_ms"));
    }

    #[tokio::test]
    async fn test_alert_manager() {
        let thresholds = AlertThresholds::default();
        let manager = AlertManager::new(thresholds);

        manager.trigger_alert(
            AlertType::HighErrorRate,
            AlertSeverity::Critical,
            "Test alert".to_string(),
        ).await;

        let alerts = manager.get_active_alerts().await;
        assert_eq!(alerts.len(), 1);
        assert_eq!(alerts[0].severity, AlertSeverity::Critical);
    }
}
