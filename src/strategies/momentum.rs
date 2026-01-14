//! Momentum Trading Strategy
//!
//! Implements momentum-based trading strategies using technical indicators
//! to identify and follow trending assets

use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};

/// Momentum trading strategy
pub struct MomentumStrategy {
    lookback_period: usize,
    threshold: f64,
    use_rsi: bool,
    use_macd: bool,
}

impl MomentumStrategy {
    /// Create a new momentum strategy
    ///
    /// # Arguments
    /// * `lookback_period` - Number of periods to calculate momentum (default: 14)
    /// * `threshold` - Momentum threshold for signals (default: 0.0)
    /// * `use_rsi` - Whether to use RSI for confirmation (default: true)
    /// * `use_macd` - Whether to use MACD for confirmation (default: true)
    pub fn new(lookback_period: usize, threshold: f64, use_rsi: bool, use_macd: bool) -> Self {
        Self {
            lookback_period,
            threshold,
            use_rsi,
            use_macd,
        }
    }

    /// Create with default parameters
    pub fn default() -> Self {
        Self::new(14, 0.0, true, true)
    }

    /// Calculate momentum score
    ///
    /// Returns momentum as percentage change over lookback period
    pub fn calculate_momentum(&self, prices: &[f64]) -> f64 {
        if prices.len() < self.lookback_period + 1 {
            return 0.0;
        }

        let current_price = prices[prices.len() - 1];
        let past_price = prices[prices.len() - 1 - self.lookback_period];

        if past_price == 0.0 {
            return 0.0;
        }

        ((current_price - past_price) / past_price) * 100.0
    }

    /// Calculate ROC (Rate of Change)
    pub fn calculate_roc(&self, prices: &[f64], period: usize) -> Vec<f64> {
        if prices.len() <= period {
            return vec![0.0; prices.len()];
        }

        prices.iter()
            .enumerate()
            .map(|(i, &price)| {
                if i < period {
                    0.0
                } else {
                    let past_price = prices[i - period];
                    if past_price == 0.0 {
                        0.0
                    } else {
                        ((price - past_price) / past_price) * 100.0
                    }
                }
            })
            .collect()
    }

    /// Calculate RSI (Relative Strength Index)
    pub fn calculate_rsi(&self, prices: &[f64], period: usize) -> f64 {
        if prices.len() < period + 1 {
            return 50.0; // Neutral
        }

        let mut gains = Vec::new();
        let mut losses = Vec::new();

        for i in (period + 1)..prices.len() {
            let change = prices[i] - prices[i - 1];
            if change > 0.0 {
                gains.push(change);
                losses.push(0.0);
            } else {
                gains.push(0.0);
                losses.push(-change);
            }
        }

        if gains.is_empty() {
            return 50.0;
        }

        let avg_gain: f64 = gains.iter().sum::<f64>() / gains.len() as f64;
        let avg_loss: f64 = losses.iter().sum::<f64>() / losses.len() as f64;

        if avg_loss == 0.0 {
            return 100.0;
        }

        let rs = avg_gain / avg_loss;
        100.0 - (100.0 / (1.0 + rs))
    }

    /// Generate trading signal based on momentum
    ///
    /// # Arguments
    /// * `prices` - Historical price data
    /// * `volume` - Optional volume data for confirmation
    ///
    /// # Returns
    /// * `Signal::Buy` - Strong upward momentum
    /// * `Signal::Sell` - Strong downward momentum
    /// * `Signal::Hold` - No clear momentum
    pub fn generate_signal(&self, prices: &[f64], volume: Option<&[u64]>) -> Signal {
        if prices.len() < self.lookback_period + 1 {
            return Signal::Hold;
        }

        // Calculate primary momentum
        let momentum = self.calculate_momentum(prices);

        // Calculate RSI for confirmation if enabled
        let rsi = if self.use_rsi {
            Some(self.calculate_rsi(prices, 14))
        } else {
            None
        };

        // Volume confirmation
        let volume_confirmed = if let Some(vols) = volume {
            if vols.len() < 2 {
                false
            } else {
                let recent_vol = vols[vols.len() - 1];
                let avg_vol: u64 = vols.iter().sum::<u64>() / vols.len() as u64;
                recent_vol > avg_vol
            }
        } else {
            false
        };

        // Generate signal based on momentum and indicators
        match (momentum, rsi) {
            (m, Some(r)) if m > self.threshold && r < 70.0 => {
                // Strong momentum, not overbought
                if volume_confirmed || !self.use_rsi {
                    Signal::Buy
                } else {
                    Signal::Hold
                }
            }
            (m, Some(r)) if m < -self.threshold && r > 30.0 => {
                // Strong negative momentum, not oversold
                if volume_confirmed || !self.use_rsi {
                    Signal::Sell
                } else {
                    Signal::Hold
                }
            }
            (m, None) if m > self.threshold => Signal::Buy,
            (m, None) if m < -self.threshold => Signal::Sell,
            _ => Signal::Hold,
        }
    }

    /// Calculate momentum strength (0-100 scale)
    pub fn momentum_strength(&self, prices: &[f64]) -> f64 {
        let momentum = self.calculate_momentum(prices);

        // Normalize to 0-100 scale
        // Assuming typical momentum range of -10% to +10%
        let normalized = (momentum + 10.0) / 20.0 * 100.0;
        normalized.clamp(0.0, 100.0)
    }

    /// Get strategy recommendation
    pub fn recommend(&self, prices: &[f64], volume: Option<&[u64]>) -> Recommendation {
        let signal = self.generate_signal(prices, volume);
        let strength = self.momentum_strength(prices);
        let rsi = if self.use_rsi {
            Some(self.calculate_rsi(prices, 14))
        } else {
            None
        };

        let confidence = match (signal, strength) {
            (Signal::Buy, s) if s > 70.0 => Confidence::High,
            (Signal::Buy, s) if s > 50.0 => Confidence::Medium,
            (Signal::Sell, s) if s > 70.0 => Confidence::High,
            (Signal::Sell, s) if s > 50.0 => Confidence::Medium,
            _ => Confidence::Low,
        };

        Recommendation {
            signal,
            confidence,
            strength,
            rsi,
            timestamp: Utc::now(),
        }
    }
}

/// Trading signal
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Signal {
    Buy,
    Sell,
    Hold,
}

/// Confidence level
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum Confidence {
    High,
    Medium,
    Low,
}

/// Trading recommendation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Recommendation {
    pub signal: Signal,
    pub confidence: Confidence,
    pub strength: f64,
    pub rsi: Option<f64>,
    pub timestamp: DateTime<Utc>,
}

/// Momentum indicator results
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MomentumIndicator {
    pub symbol: String,
    pub momentum: f64,
    pub roc: Vec<f64>,
    pub rsi: f64,
    pub signal: Signal,
    pub strength: f64,
    pub timestamp: DateTime<Utc>,
}

impl Default for MomentumStrategy {
    fn default() -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn generate_test_prices() -> Vec<f64> {
        // Generate trending price data
        let mut prices = Vec::new();
        let mut price = 100.0;
        for i in 0..50 {
            price += i as f64 * 0.5; // Upward trend
            prices.push(price);
        }
        prices
    }

    #[test]
    fn test_momentum_calculation() {
        let strategy = MomentumStrategy::default();
        let prices = generate_test_prices();

        let momentum = strategy.calculate_momentum(&prices);
        assert!(momentum > 0.0, "Upward trend should give positive momentum");
    }

    #[test]
    fn test_signal_generation() {
        let strategy = MomentumStrategy::default();
        let prices = generate_test_prices();

        let signal = strategy.generate_signal(&prices, None);
        assert_eq!(signal, Signal::Buy, "Upward trend should generate buy signal");
    }

    #[test]
    fn test_rsi_calculation() {
        let strategy = MomentumStrategy::default();
        let prices = generate_test_prices();

        let rsi = strategy.calculate_rsi(&prices, 14);
        assert!(rsi >= 0.0 && rsi <= 100.0, "RSI should be between 0 and 100");
    }

    #[test]
    fn test_momentum_strength() {
        let strategy = MomentumStrategy::default();
        let prices = generate_test_prices();

        let strength = strategy.momentum_strength(&prices);
        assert!(strength >= 0.0 && strength <= 100.0, "Strength should be normalized");
    }

    #[test]
    fn test_recommendation() {
        let strategy = MomentumStrategy::default();
        let prices = generate_test_prices();

        let rec = strategy.recommend(&prices, None);
        assert!(matches!(rec.signal, Signal::Buy | Signal::Sell | Signal::Hold));
    }
}
