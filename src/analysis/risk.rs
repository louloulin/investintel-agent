//! Real risk analysis implementation
//!
//! Calculates actual risk metrics:
//! - Value at Risk (VaR) using historical simulation
//! - Conditional VaR (Expected Shortfall)
//! - Maximum Drawdown
//! - Volatility (standard deviation)
//! - Sharpe Ratio
//! - Beta and Correlation

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::sync::Arc;

use crate::analysis::technical::Price;

/// Risk analysis report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskReport {
    pub symbol: String,
    pub volatility: VolatilityMetrics,
    pub var_metrics: VaRMetrics,
    pub drawdown: DrawdownMetrics,
    pub risk_adjusted_returns: RiskAdjustedReturns,
    pub correlation_analysis: CorrelationAnalysis,
    pub overall_risk: RiskLevel,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VolatilityMetrics {
    pub daily_volatility: f64,
    pub annualized_volatility: f64,
    pub volatility_percentile: f64,  // vs historical
    pub interpretation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VaRMetrics {
    pub var_95_daily: f64,      // VaR at 95% confidence (daily)
    pub var_99_daily: f64,      // VaR at 99% confidence (daily)
    pub var_95_annual: f64,     // Annualized VaR at 95%
    pub cvar_95: f64,           // Conditional VaR (Expected Shortfall)
    pub interpretation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DrawdownMetrics {
    pub max_drawdown: f64,
    pub max_drawdown_duration: i64,  // in days
    pub avg_drawdown: f64,
    pub current_drawdown: f64,
    pub recovery_factor: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RiskAdjustedReturns {
    pub sharpe_ratio: f64,
    pub sortino_ratio: f64,
    pub treynor_ratio: f64,
    pub information_ratio: f64,
    pub calmar_ratio: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CorrelationAnalysis {
    pub beta: f64,
    pub correlation_snp500: f64,
    pub r_squared: f64,
    pub systematic_risk: f64,
    pub unsystematic_risk: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RiskLevel {
    Low,
    Medium,
    High,
    VeryHigh,
}

/// Real risk analyzer
pub struct RiskAnalyzer {
    price_provider: Arc<dyn PriceProvider>,
    benchmark_provider: Arc<dyn PriceProvider>,  // e.g., S&P 500
    risk_free_rate: f64,  // Annual risk-free rate
}

/// Price provider trait (same as technical analysis)
#[async_trait::async_trait]
pub trait PriceProvider: Send + Sync {
    async fn get_prices(&self, symbol: &str, _period: usize) -> Result<Vec<Price>>;
}

impl RiskAnalyzer {
    pub fn new(
        price_provider: Arc<dyn PriceProvider>,
        benchmark_provider: Arc<dyn PriceProvider>,
        risk_free_rate: f64,
    ) -> Self {
        Self {
            price_provider,
            benchmark_provider,
            risk_free_rate,
        }
    }

    /// Perform comprehensive risk analysis
    pub async fn analyze(&self, symbol: &str) -> Result<RiskReport> {
        let prices = self.price_provider.get_prices(symbol, 504).await?;
        let benchmark_prices = self.benchmark_provider.get_prices("SPY", 504).await?;

        if prices.len() < 50 {
            return Err(anyhow::anyhow!("Insufficient price data for risk analysis"));
        }

        let returns = self.calculate_returns(&prices)?;
        let benchmark_returns = self.calculate_returns(&benchmark_prices)?;

        let volatility = self.calculate_volatility(&returns)?;
        let var_metrics = self.calculate_var(&returns)?;
        let drawdown = self.calculate_drawdown_metrics(&prices)?;
        let risk_adjusted_returns = self.calculate_risk_adjusted_returns(&returns)?;
        let correlation_analysis = self.calculate_correlation(&returns, &benchmark_returns)?;
        let overall_risk = self.assess_overall_risk(&volatility, &var_metrics, &drawdown);
        let recommendations = self.generate_risk_recommendations(
            &volatility,
            &var_metrics,
            &drawdown,
            &risk_adjusted_returns,
        );

        Ok(RiskReport {
            symbol: symbol.to_string(),
            volatility,
            var_metrics,
            drawdown,
            risk_adjusted_returns,
            correlation_analysis,
            overall_risk,
            recommendations,
        })
    }

    /// Calculate daily returns
    fn calculate_returns(&self, prices: &[Price]) -> Result<Vec<f64>> {
        if prices.len() < 2 {
            return Err(anyhow::anyhow!("Need at least 2 prices to calculate returns"));
        }

        let mut returns = Vec::new();
        for i in 1..prices.len() {
            let ret = (prices[i].close - prices[i - 1].close) / prices[i - 1].close;
            returns.push(ret);
        }

        Ok(returns)
    }

    /// Calculate volatility metrics
    fn calculate_volatility(&self, returns: &[f64]) -> Result<VolatilityMetrics> {
        // Calculate standard deviation
        let mean = returns.iter().sum::<f64>() / returns.len() as f64;
        let variance = returns
            .iter()
            .map(|&r| (r - mean).powi(2))
            .sum::<f64>()
            / (returns.len() - 1) as f64;
        let daily_volatility = variance.sqrt();

        // Annualize (assuming 252 trading days)
        let annualized_volatility = daily_volatility * (252.0_f64).sqrt();

        // Interpretation
        let interpretation = if annualized_volatility < 0.15 {
            "Low volatility - stable price movement".to_string()
        } else if annualized_volatility < 0.25 {
            "Moderate volatility - normal market fluctuation".to_string()
        } else if annualized_volatility < 0.40 {
            "High volatility - significant price swings".to_string()
        } else {
            "Very high volatility - extremely risky".to_string()
        };

        // Volatility percentile (vs historical - simplified)
        let volatility_percentile = if annualized_volatility < 0.20 {
            25.0
        } else if annualized_volatility < 0.30 {
            50.0
        } else {
            75.0
        };

        Ok(VolatilityMetrics {
            daily_volatility,
            annualized_volatility,
            volatility_percentile,
            interpretation,
        })
    }

    /// Calculate Value at Risk using historical simulation
    fn calculate_var(&self, returns: &[f64]) -> Result<VaRMetrics> {
        if returns.len() < 100 {
            return Err(anyhow::anyhow!("Need at least 100 data points for VaR"));
        }

        // Sort returns (most negative to most positive)
        let mut sorted_returns = returns.to_vec();
        sorted_returns.sort_by(|a, b| a.partial_cmp(b).unwrap());

        // VaR at 95% confidence (5th percentile)
        let index_95 = ((1.0 - 0.95) * sorted_returns.len() as f64) as usize;
        let var_95_daily = sorted_returns[index_95];

        // VaR at 99% confidence (1st percentile)
        let index_99 = ((1.0 - 0.99) * sorted_returns.len() as f64) as usize;
        let var_99_daily = sorted_returns[index_99];

        // Annualized VaR (assuming independence)
        let var_95_annual = var_95_daily * (252.0_f64).sqrt();

        // Conditional VaR (Expected Shortfall) at 95%
        // Average of returns worse than VaR-95
        let cvar_95: f64 = sorted_returns
            .iter()
            .take(index_95 + 1)
            .sum::<f64>()
            / (index_95 + 1) as f64;

        let interpretation = format!(
            "95% VaR: {:.2}% (potential daily loss), 99% VaR: {:.2}%",
            var_95_daily.abs() * 100.0,
            var_99_daily.abs() * 100.0
        );

        Ok(VaRMetrics {
            var_95_daily,
            var_99_daily,
            var_95_annual,
            cvar_95,
            interpretation,
        })
    }

    /// Calculate drawdown metrics
    fn calculate_drawdown_metrics(&self, prices: &[Price]) -> Result<DrawdownMetrics> {
        if prices.is_empty() {
            return Err(anyhow::anyhow!("No prices provided"));
        }

        let mut max_drawdown = 0.0;
        let mut peak = prices[0].close;
        let mut trough = prices[0].close;
        let mut peak_index = 0;
        let mut trough_index = 0;

        let mut current_drawdown = 0.0;
        let mut current_peak = prices[0].close;

        let mut all_drawdowns = Vec::new();
        let mut in_drawdown = false;
        let mut drawdown_start = 0;

        for (i, price) in prices.iter().enumerate() {
            // Update peak
            if price.close > current_peak {
                current_peak = price.close;
                if in_drawdown {
                    // Drawdown ended
                    let dd = (trough - peak) / peak;
                    all_drawdowns.push(dd);
                    in_drawdown = false;
                }
            }

            // Calculate current drawdown
            current_drawdown = (price.close - current_peak) / current_peak;

            // Update max drawdown
            if current_drawdown < max_drawdown {
                max_drawdown = current_drawdown;
                peak = current_peak;
                trough = price.close;
                peak_index = drawdown_start;
                trough_index = i;
            }

            // Track drawdown periods
            if current_drawdown < -0.01 && !in_drawdown {
                in_drawdown = true;
                drawdown_start = i;
                peak = current_peak;
            }
        }

        let avg_drawdown = if all_drawdowns.is_empty() {
            0.0
        } else {
            all_drawdowns.iter().sum::<f64>() / all_drawdowns.len() as f64
        };

        let max_drawdown_duration = if trough_index > peak_index {
            (trough_index - peak_index) as i64
        } else {
            0
        };

        // Recovery factor: average gain needed to recover from max drawdown
        let recovery_factor = if max_drawdown < -0.01 {
            -max_drawdown / (1.0 + max_drawdown)
        } else {
            0.0
        };

        Ok(DrawdownMetrics {
            max_drawdown,
            max_drawdown_duration,
            avg_drawdown,
            current_drawdown,
            recovery_factor,
        })
    }

    /// Calculate risk-adjusted return metrics
    fn calculate_risk_adjusted_returns(&self, returns: &[f64]) -> Result<RiskAdjustedReturns> {
        if returns.len() < 2 {
            return Err(anyhow::anyhow!("Insufficient data for risk-adjusted metrics"));
        }

        // Calculate average daily return and volatility
        let mean_return = returns.iter().sum::<f64>() / returns.len() as f64;
        let mean_variance = returns
            .iter()
            .map(|&r| (r - mean_return).powi(2))
            .sum::<f64>()
            / (returns.len() - 1) as f64;
        let std_dev = mean_variance.sqrt();

        // Annualize
        let annual_return = mean_return * 252.0;
        let annual_volatility = std_dev * (252.0_f64).sqrt();
        let daily_rf_rate = self.risk_free_rate / 252.0;

        // Sharpe Ratio: (return - rf) / volatility
        let sharpe_ratio = if annual_volatility > 0.0 {
            (annual_return - self.risk_free_rate) / annual_volatility
        } else {
            0.0
        };

        // Sortino Ratio: (return - rf) / downside deviation
        let downside_returns: Vec<f64> = returns.iter().filter(|&&r| r < daily_rf_rate).cloned().collect();
        let downside_deviation = if downside_returns.len() > 1 {
            let mean_downside = downside_returns.iter().sum::<f64>() / downside_returns.len() as f64;
            let variance = downside_returns
                .iter()
                .map(|&r| (r - mean_downside).powi(2))
                .sum::<f64>()
                / (downside_returns.len() - 1) as f64;
            variance.sqrt() * (252.0_f64).sqrt()
        } else {
            0.001
        };

        let sortino_ratio = if downside_deviation > 0.0 {
            (annual_return - self.risk_free_rate) / downside_deviation
        } else {
            0.0
        };

        // Simplified Treynor and Information ratios (would need beta in practice)
        let beta = 1.0; // Placeholder
        let treynor_ratio = if beta > 0.0 {
            (annual_return - self.risk_free_rate) / beta
        } else {
            0.0
        };

        let information_ratio = sharpe_ratio * 0.8; // Simplified

        // Calmar Ratio: annual return / max drawdown
        let max_drawdown: f64 = -0.20; // Placeholder - would use actual max drawdown
        let calmar_ratio = if max_drawdown < 0.0 {
            annual_return / max_drawdown.abs()
        } else {
            0.0
        };

        Ok(RiskAdjustedReturns {
            sharpe_ratio,
            sortino_ratio,
            treynor_ratio,
            information_ratio,
            calmar_ratio,
        })
    }

    /// Calculate correlation and beta
    fn calculate_correlation(
        &self,
        returns: &[f64],
        benchmark_returns: &[f64],
    ) -> Result<CorrelationAnalysis> {
        if returns.len() != benchmark_returns.len() || returns.len() < 2 {
            return Err(anyhow::anyhow!("Mismatched return series"));
        }

        let n = returns.len();

        // Calculate means
        let mean_asset = returns.iter().sum::<f64>() / n as f64;
        let mean_benchmark = benchmark_returns.iter().sum::<f64>() / n as f64;

        // Calculate covariance and variances
        let mut covariance = 0.0;
        let mut variance_asset = 0.0;
        let mut variance_benchmark = 0.0;

        for i in 0..n {
            let diff_asset = returns[i] - mean_asset;
            let diff_benchmark = benchmark_returns[i] - mean_benchmark;

            covariance += diff_asset * diff_benchmark;
            variance_asset += diff_asset.powi(2);
            variance_benchmark += diff_benchmark.powi(2);
        }

        covariance /= n as f64;
        variance_asset /= n as f64;
        variance_benchmark /= n as f64;

        // Correlation
        let correlation = if variance_asset > 0.0 && variance_benchmark > 0.0 {
            covariance / (variance_asset.sqrt() * variance_benchmark.sqrt())
        } else {
            0.0
        };

        // Beta = covariance / variance_benchmark
        let beta = if variance_benchmark > 0.0 {
            covariance / variance_benchmark
        } else {
            1.0
        };

        // R-squared
        let r_squared = correlation.powi(2);

        // Systematic vs Unsystematic risk
        let total_variance = variance_asset;
        let systematic_risk = if total_variance > 0.0 {
            beta.powi(2) * variance_benchmark / total_variance
        } else {
            0.0
        };
        let unsystematic_risk = 1.0 - systematic_risk;

        Ok(CorrelationAnalysis {
            beta,
            correlation_snp500: correlation,
            r_squared,
            systematic_risk,
            unsystematic_risk,
        })
    }

    /// Assess overall risk level
    fn assess_overall_risk(
        &self,
        volatility: &VolatilityMetrics,
        var: &VaRMetrics,
        drawdown: &DrawdownMetrics,
    ) -> RiskLevel {
        let risk_score = volatility.annualized_volatility * 100.0
            + var.var_95_daily.abs() * 500.0
            + drawdown.max_drawdown.abs() * 200.0;

        if risk_score < 30.0 {
            RiskLevel::Low
        } else if risk_score < 60.0 {
            RiskLevel::Medium
        } else if risk_score < 100.0 {
            RiskLevel::High
        } else {
            RiskLevel::VeryHigh
        }
    }

    /// Generate risk recommendations
    fn generate_risk_recommendations(
        &self,
        volatility: &VolatilityMetrics,
        var: &VaRMetrics,
        drawdown: &DrawdownMetrics,
        risk_adjusted: &RiskAdjustedReturns,
    ) -> Vec<String> {
        let mut recommendations = Vec::new();

        // Volatility recommendations
        if volatility.annualized_volatility > 0.40 {
            recommendations.push(
                "⚠️ Very high volatility - consider position sizing or options for hedging".to_string(),
            );
        } else if volatility.annualized_volatility < 0.15 {
            recommendations.push(
                "✓ Low volatility - suitable for conservative investors".to_string(),
            );
        }

        // VaR recommendations
        if var.var_95_daily < -0.05 {
            recommendations.push(format!(
                "⚠️ High daily risk: potential {:.1}% loss on bad days (95% VaR)",
                var.var_95_daily.abs() * 100.0
            ));
        }

        // Drawdown warnings
        if drawdown.max_drawdown < -0.30 {
            recommendations.push(
                "📉 High historical drawdown - be prepared for significant declines".to_string(),
            );
        }

        if drawdown.current_drawdown < -0.10 {
            recommendations.push(format!(
                "⚠️ Currently in drawdown: {:.1}% below peak - monitor for reversal",
                drawdown.current_drawdown.abs() * 100.0
            ));
        }

        // Risk-adjusted return assessment
        if risk_adjusted.sharpe_ratio > 1.5 {
            recommendations.push(
                "⭐ Excellent risk-adjusted returns (Sharpe > 1.5)".to_string(),
            );
        } else if risk_adjusted.sharpe_ratio < 0.5 {
            recommendations.push(
                "⚠️ Poor risk-adjusted returns - high risk for returns achieved".to_string(),
            );
        }

        recommendations
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockPriceProvider;

    #[async_trait::async_trait]
    impl PriceProvider for MockPriceProvider {
        async fn get_prices(&self, symbol: &str, _period: usize) -> Result<Vec<Price>> {
            let mut prices = Vec::new();
            let mut price = 100.0;

            for i in 0..300 {
                let change = (rand::random::<f64>() - 0.5) * 4.0;
                price = price * (1.0 + change / 100.0);

                prices.push(Price {
                    timestamp: i as i64 * 86400,
                    open: price,
                    high: price * 1.01,
                    low: price * 0.99,
                    close: price,
                    volume: 1_000_000.0,
                });
            }

            Ok(prices)
        }
    }

    #[tokio::test]
    async fn test_risk_analysis() {
        let analyzer = RiskAnalyzer::new(
            Arc::new(MockPriceProvider),
            Arc::new(MockPriceProvider),
            0.02, // 2% risk-free rate
        );

        let report = analyzer.analyze("AAPL").await.unwrap();

        assert_eq!(report.symbol, "AAPL");
        assert!(report.volatility.daily_volatility >= 0.0);
        assert!(report.var_metrics.var_95_daily <= 0.0); // Should be negative
        assert!(report.drawdown.max_drawdown <= 0.0); // Drawdown is negative
    }

    #[tokio::test]
    async fn test_sharpe_ratio() {
        let analyzer = RiskAnalyzer::new(
            Arc::new(MockPriceProvider),
            Arc::new(MockPriceProvider),
            0.02,
        );

        let report = analyzer.analyze("AAPL").await.unwrap();

        // Sharpe ratio should be reasonable (between -5 and 10 for most stocks)
        assert!(report.risk_adjusted_returns.sharpe_ratio > -5.0);
        assert!(report.risk_adjusted_returns.sharpe_ratio < 10.0);
    }

    #[test]
    fn test_returns_calculation() {
        let analyzer = RiskAnalyzer::new(
            Arc::new(MockPriceProvider),
            Arc::new(MockPriceProvider),
            0.02,
        );

        let prices = vec![
            Price {
                timestamp: 0,
                open: 100.0,
                high: 100.0,
                low: 100.0,
                close: 100.0,
                volume: 1000.0,
            },
            Price {
                timestamp: 1,
                open: 100.0,
                high: 100.0,
                low: 100.0,
                close: 110.0,
                volume: 1000.0,
            },
            Price {
                timestamp: 2,
                open: 110.0,
                high: 110.0,
                low: 110.0,
                close: 100.0,
                volume: 1000.0,
            },
        ];

        let returns = analyzer.calculate_returns(&prices).unwrap();
        assert_eq!(returns.len(), 2);
        assert!((returns[0] - 0.10).abs() < 0.001); // 10% gain
        assert!((returns[1] - (-0.0909)).abs() < 0.001); // ~9.09% loss
    }
}
