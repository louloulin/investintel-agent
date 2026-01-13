//! Real technical analysis implementation
//!
//! Calculates actual technical indicators:
//! - RSI (Relative Strength Index)
//! - MACD (Moving Average Convergence Divergence)
//! - Bollinger Bands
//! - Moving Averages (SMA, EMA)
//! - Support and Resistance levels

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Price data point
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Price {
    pub timestamp: i64,
    pub open: f64,
    pub high: f64,
    pub low: f64,
    pub close: f64,
    pub volume: f64,
}

/// Technical analysis report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TechnicalReport {
    pub symbol: String,
    pub rsi: RSIIndicator,
    pub macd: MACDIndicator,
    pub bollinger_bands: BollingerBands,
    pub moving_averages: MovingAverages,
    pub trend: TrendAnalysis,
    pub support_resistance: SupportResistance,
    pub overall_signal: TradingSignal,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RSIIndicator {
    pub period: usize,
    pub value: f64,
    pub interpretation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MACDIndicator {
    pub macd_line: f64,
    pub signal_line: f64,
    pub histogram: f64,
    pub interpretation: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BollingerBands {
    pub period: usize,
    pub std_dev: f64,
    pub upper: f64,
    pub middle: f64,
    pub lower: f64,
    pub bandwidth: f64,
    pub position: String,  // "Above Upper", "Within Bands", "Below Lower"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MovingAverages {
    pub sma_20: f64,
    pub sma_50: f64,
    pub sma_200: f64,
    pub ema_12: f64,
    pub ema_26: f64,
    pub trend: String,  // "Bullish" if price > SMA_200, etc.
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrendAnalysis {
    pub short_term: String,   // 1-2 weeks
    pub medium_term: String,  // 1-3 months
    pub long_term: String,    // 3+ months
    pub strength: f64,        // 0-100
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SupportResistance {
    pub support_levels: Vec<PriceLevel>,
    pub resistance_levels: Vec<PriceLevel>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PriceLevel {
    pub price: f64,
    pub strength: f64,  // 0-100
    pub type_label: String,  // "Strong", "Moderate", "Weak"
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum TradingSignal {
    StrongBuy,
    Buy,
    Hold,
    Sell,
    StrongSell,
}

/// Real technical analyzer
pub struct TechnicalAnalyzer {
    price_provider: Arc<dyn PriceProvider>,
}

/// Price provider trait
#[async_trait::async_trait]
pub trait PriceProvider: Send + Sync {
    async fn get_prices(&self, symbol: &str, period: usize) -> Result<Vec<Price>>;
}

impl TechnicalAnalyzer {
    pub fn new(price_provider: Arc<dyn PriceProvider>) -> Self {
        Self { price_provider }
    }

    /// Perform comprehensive technical analysis
    pub async fn analyze(&self, symbol: &str) -> Result<TechnicalReport> {
        // Get enough data for all indicators (need at least 200 periods for SMA-200)
        let prices = self.price_provider.get_prices(symbol, 252).await?;

        if prices.len() < 50 {
            return Err(anyhow::anyhow!("Insufficient price data: need at least 50 periods"));
        }

        let current_price = prices.last().unwrap().close;

        let rsi = self.calculate_rsi(&prices, 14)?;
        let macd = self.calculate_macd(&prices, 12, 26, 9)?;
        let bollinger = self.calculate_bollinger_bands(&prices, 20, 2.0)?;
        let moving_averages = self.calculate_moving_averages(&prices)?;
        let trend = self.analyze_trend(&prices, &moving_averages)?;
        let support_resistance = self.find_support_resistance(&prices)?;
        let overall_signal = self.generate_overall_signal(
            &rsi,
            &macd,
            &bollinger,
            &moving_averages,
            &trend,
        );
        let confidence = self.calculate_confidence(&prices, &rsi, &macd, &bollinger);

        Ok(TechnicalReport {
            symbol: symbol.to_string(),
            rsi,
            macd,
            bollinger_bands: bollinger,
            moving_averages,
            trend,
            support_resistance,
            overall_signal,
            confidence,
        })
    }

    /// Calculate RSI (Relative Strength Index)
    ///
    /// RSI = 100 - (100 / (1 + RS))
    /// where RS = Average Gain / Average Loss
    fn calculate_rsi(&self, prices: &[Price], period: usize) -> Result<RSIIndicator> {
        if prices.len() < period + 1 {
            return Err(anyhow::anyhow!("Insufficient data for RSI calculation"));
        }

        let mut gains = vec![0.0; prices.len()];
        let mut losses = vec![0.0; prices.len()];

        for i in 1..prices.len() {
            let change = prices[i].close - prices[i - 1].close;
            if change > 0.0 {
                gains[i] = change;
                losses[i] = 0.0;
            } else {
                gains[i] = 0.0;
                losses[i] = -change;
            }
        }

        // Use Wilder's smoothing (EMA) for average gain/loss
        let avg_gain = self.ema_single(&gains, period)?;
        let avg_loss = self.ema_single(&losses, period)?;

        let rs = if avg_loss > 0.0 {
            avg_gain / avg_loss
        } else {
            100.0 // No losses, infinite RS
        };

        let rsi_value = 100.0 - (100.0 / (1.0 + rs));

        let interpretation = if rsi_value > 70.0 {
            "Overbought - potential reversal".to_string()
        } else if rsi_value > 60.0 {
            "Approaching overbought".to_string()
        } else if rsi_value < 30.0 {
            "Oversold - potential reversal".to_string()
        } else if rsi_value < 40.0 {
            "Approaching oversold".to_string()
        } else {
            "Neutral".to_string()
        };

        Ok(RSIIndicator {
            period,
            value: rsi_value,
            interpretation,
        })
    }

    /// Calculate MACD (Moving Average Convergence Divergence)
    ///
    /// MACD Line = EMA(12) - EMA(26)
    /// Signal Line = EMA(9) of MACD Line
    /// Histogram = MACD Line - Signal Line
    fn calculate_macd(
        &self,
        prices: &[Price],
        fast_period: usize,
        slow_period: usize,
        signal_period: usize,
    ) -> Result<MACDIndicator> {
        if prices.len() < slow_period + signal_period {
            return Err(anyhow::anyhow!("Insufficient data for MACD calculation"));
        }

        let closes: Vec<f64> = prices.iter().map(|p| p.close).collect();

        let ema_fast = self.ema(&closes, fast_period)?;
        let ema_slow = self.ema(&closes, slow_period)?;

        let macd_line = ema_fast.last().unwrap() - ema_slow.last().unwrap();

        // Calculate signal line (EMA of MACD values)
        // For simplicity, using the most recent MACD values
        let macd_values: Vec<f64> = ema_fast
            .iter()
            .zip(ema_slow.iter())
            .map(|(f, s)| f - s)
            .collect();

        let ema_signal = self.ema(&macd_values, signal_period)?;
        let signal_line = *ema_signal.last().unwrap();

        let histogram = macd_line - signal_line;

        let interpretation = if histogram > 0.0 && macd_line > signal_line {
            "Bullish momentum".to_string()
        } else if histogram < 0.0 && macd_line < signal_line {
            "Bearish momentum".to_string()
        } else if histogram > 0.0 {
            "Momentum turning bullish".to_string()
        } else {
            "Momentum turning bearish".to_string()
        };

        Ok(MACDIndicator {
            macd_line,
            signal_line,
            histogram,
            interpretation,
        })
    }

    /// Calculate Bollinger Bands
    ///
    /// Middle Band = SMA(period)
    /// Upper Band = SMA + (std_dev × std)
    /// Lower Band = SMA - (std_dev × std)
    fn calculate_bollinger_bands(
        &self,
        prices: &[Price],
        period: usize,
        std_dev_multiplier: f64,
    ) -> Result<BollingerBands> {
        if prices.len() < period {
            return Err(anyhow::anyhow!("Insufficient data for Bollinger Bands"));
        }

        let closes: Vec<f64> = prices.iter().map(|p| p.close).collect();
        let middle = self.sma(&closes, period)?;

        // Calculate standard deviation
        let recent_closes: Vec<f64> = closes.iter().rev().take(period).cloned().collect();
        let mean = middle;
        let variance = recent_closes
            .iter()
            .map(|&x| (x - mean).powi(2))
            .sum::<f64>()
            / period as f64;
        let std = variance.sqrt();

        let upper = middle + (std_dev_multiplier * std);
        let lower = middle - (std_dev_multiplier * std);

        let bandwidth = if lower > 0.0 { (upper - lower) / lower } else { 0.0 };

        let current_price = *closes.last().unwrap();
        let position = if current_price > upper {
            "Above Upper Band"
        } else if current_price < lower {
            "Below Lower Band"
        } else {
            "Within Bands"
        };

        Ok(BollingerBands {
            period,
            std_dev: std_dev_multiplier,
            upper,
            middle,
            lower,
            bandwidth,
            position: position.to_string(),
        })
    }

    /// Calculate moving averages
    fn calculate_moving_averages(&self, prices: &[Price]) -> Result<MovingAverages> {
        let closes: Vec<f64> = prices.iter().map(|p| p.close).collect();

        let sma_20 = self.sma(&closes, 20)?;
        let sma_50 = self.sma(&closes, 50)?;
        let sma_200 = self.sma(&closes, 200)?;
        let ema_12 = self.ema(&closes, 12)?.last().copied().unwrap_or(0.0);
        let ema_26 = self.ema(&closes, 26)?.last().copied().unwrap_or(0.0);

        let current_price = *closes.last().unwrap();
        let trend = if current_price > sma_200 && sma_20 > sma_50 && sma_50 > sma_200 {
            "Strong Bullish".to_string()
        } else if current_price > sma_200 && sma_20 > sma_50 {
            "Bullish".to_string()
        } else if current_price < sma_200 && sma_20 < sma_50 {
            "Bearish".to_string()
        } else {
            "Neutral/Consolidating".to_string()
        };

        Ok(MovingAverages {
            sma_20,
            sma_50,
            sma_200,
            ema_12,
            ema_26,
            trend,
        })
    }

    /// Analyze trend
    fn analyze_trend(&self, prices: &[Price], ma: &MovingAverages) -> Result<TrendAnalysis> {
        let current_price = prices.last().unwrap().close;
        let recent_20 = prices.iter().rev().take(20).map(|p| p.close).collect::<Vec<_>>();

        // Short term trend (based on recent 20 prices)
        let (start_short, end_short) = (recent_20.last().unwrap(), recent_20.first().unwrap());
        let short_change = (end_short - start_short) / start_short;

        let short_term = if short_change > 0.02 {
            "Uptrend"
        } else if short_change < -0.02 {
            "Downtrend"
        } else {
            "Sideways"
        };

        // Medium term (based on SMA-20 vs SMA-50)
        let medium_term = if ma.sma_20 > ma.sma_50 {
            "Bullish"
        } else {
            "Bearish"
        };

        // Long term (based on SMA-200 and price position)
        let long_term = if current_price > ma.sma_200 {
            "Bullish"
        } else {
            "Bearish"
        };

        // Trend strength (0-100)
        let mut strength: f64 = 50.0;
        if current_price > ma.sma_200 {
            strength += 20.0;
        }
        if ma.sma_20 > ma.sma_50 {
            strength += 15.0;
        }
        if ma.sma_50 > ma.sma_200 {
            strength += 15.0;
        }

        let strength = strength.min(100.0).max(0.0);

        Ok(TrendAnalysis {
            short_term: short_term.to_string(),
            medium_term: medium_term.to_string(),
            long_term: long_term.to_string(),
            strength,
        })
    }

    /// Find support and resistance levels
    fn find_support_resistance(&self, prices: &[Price]) -> Result<SupportResistance> {
        // Find local minima (support) and maxima (resistance)
        let mut support_levels = Vec::new();
        let mut resistance_levels = Vec::new();

        let window = 5;

        for i in window..prices.len() - window {
            let current = &prices[i];

            // Check for local minimum (support)
            let is_local_min = prices[i - window..i]
                .iter()
                .all(|p| p.low >= current.low)
                && prices[i + 1..=i + window]
                    .iter()
                    .all(|p| p.low >= current.low);

            if is_local_min {
                support_levels.push(current.low);
            }

            // Check for local maximum (resistance)
            let is_local_max = prices[i - window..i]
                .iter()
                .all(|p| p.high <= current.high)
                && prices[i + 1..=i + window]
                    .iter()
                    .all(|p| p.high <= current.high);

            if is_local_max {
                resistance_levels.push(current.high);
            }
        }

        // Cluster nearby levels and score by strength
        let support_clusters = self.cluster_levels(support_levels, 0.02);
        let resistance_clusters = self.cluster_levels(resistance_levels, 0.02);

        let current_price = prices.last().unwrap().close;

        let support: Vec<PriceLevel> = support_clusters
            .into_iter()
            .filter(|level| level < &current_price)
            .map(|price| {
                let strength = ((current_price - price) / current_price * 100.0).min(100.0).max(20.0);
                PriceLevel {
                    price,
                    strength,
                    type_label: if strength > 70.0 {
                        "Strong".to_string()
                    } else if strength > 40.0 {
                        "Moderate".to_string()
                    } else {
                        "Weak".to_string()
                    },
                }
            })
            .rev()
            .take(3)
            .collect();

        let resistance: Vec<PriceLevel> = resistance_clusters
            .into_iter()
            .filter(|level| level > &current_price)
            .map(|price| {
                let strength = ((price - current_price) / current_price * 100.0).min(100.0).max(20.0);
                PriceLevel {
                    price,
                    strength,
                    type_label: if strength > 70.0 {
                        "Strong".to_string()
                    } else if strength > 40.0 {
                        "Moderate".to_string()
                    } else {
                        "Weak".to_string()
                    },
                }
            })
            .take(3)
            .collect();

        Ok(SupportResistance {
            support_levels: support,
            resistance_levels: resistance,
        })
    }

    /// Cluster nearby price levels
    fn cluster_levels(&self, levels: Vec<f64>, threshold: f64) -> Vec<f64> {
        if levels.is_empty() {
            return levels;
        }

        let mut sorted = levels.clone();
        sorted.sort_by(|a, b| a.partial_cmp(b).unwrap());

        let mut clusters = Vec::new();
        let mut current_cluster = vec![sorted[0]];

        for i in 1..sorted.len() {
            if (sorted[i] - sorted[i - 1]).abs() / sorted[i - 1] < threshold {
                current_cluster.push(sorted[i]);
            } else {
                clusters.push(current_cluster.iter().sum::<f64>() / current_cluster.len() as f64);
                current_cluster = vec![sorted[i]];
            }
        }

        if !current_cluster.is_empty() {
            clusters.push(current_cluster.iter().sum::<f64>() / current_cluster.len() as f64);
        }

        clusters
    }

    /// Generate overall trading signal
    fn generate_overall_signal(
        &self,
        rsi: &RSIIndicator,
        macd: &MACDIndicator,
        bollinger: &BollingerBands,
        ma: &MovingAverages,
        trend: &TrendAnalysis,
    ) -> TradingSignal {
        let mut score = 0;

        // RSI signal
        if rsi.value < 30.0 {
            score += 2; // Oversold - buy signal
        } else if rsi.value > 70.0 {
            score -= 2; // Overbought - sell signal
        }

        // MACD signal
        if macd.histogram > 0.0 && macd.macd_line > macd.signal_line {
            score += 2; // Bullish momentum
        } else if macd.histogram < 0.0 && macd.macd_line < macd.signal_line {
            score -= 2; // Bearish momentum
        }

        // Bollinger Bands signal
        match bollinger.position.as_str() {
            "Below Lower Band" => score += 2,
            "Above Upper Band" => score -= 2,
            _ => {}
        }

        // Moving average signal
        if ma.trend.contains("Bullish") {
            score += 1;
        } else if ma.trend.contains("Bearish") {
            score -= 1;
        }

        // Trend strength
        if trend.strength > 70.0 {
            score += 1;
        } else if trend.strength < 30.0 {
            score -= 1;
        }

        // Convert score to signal
        match score {
            s if s >= 6 => TradingSignal::StrongBuy,
            s if s >= 3 => TradingSignal::Buy,
            s if s <= -6 => TradingSignal::StrongSell,
            s if s <= -3 => TradingSignal::Sell,
            _ => TradingSignal::Hold,
        }
    }

    /// Calculate confidence in the signal
    fn calculate_confidence(
        &self,
        prices: &[Price],
        rsi: &RSIIndicator,
        macd: &MACDIndicator,
        bollinger: &BollingerBands,
    ) -> f64 {
        let mut confidence = 50.0;

        // More price data = higher confidence
        if prices.len() > 200 {
            confidence += 20.0;
        } else if prices.len() > 100 {
            confidence += 10.0;
        }

        // Confluence of indicators = higher confidence
        let mut agreement_count = 0;

        // RSI at extreme
        if rsi.value < 30.0 || rsi.value > 70.0 {
            agreement_count += 1;
        }

        // MACD clear signal
        if macd.histogram.abs() > 0.5 {
            agreement_count += 1;
        }

        // Price at Bollinger extreme
        if bollinger.position.contains("Above") || bollinger.position.contains("Below") {
            agreement_count += 1;
        }

        confidence += agreement_count as f64 * 10.0;

        confidence.min(100.0).max(0.0)
    }

    /// Simple Moving Average
    fn sma(&self, data: &[f64], period: usize) -> Result<f64> {
        if data.len() < period {
            return Err(anyhow::anyhow!("Insufficient data for SMA"));
        }

        let sum: f64 = data.iter().rev().take(period).sum();
        Ok(sum / period as f64)
    }

    /// Exponential Moving Average
    fn ema(&self, data: &[f64], period: usize) -> Result<Vec<f64>> {
        if data.len() < period {
            return Err(anyhow::anyhow!("Insufficient data for EMA"));
        }

        let multiplier = 2.0 / (period as f64 + 1.0);
        let mut emas = Vec::with_capacity(data.len());

        // Start with SMA for first value
        let first_ema: f64 = data.iter().take(period).sum::<f64>() / period as f64;
        emas.push(first_ema);

        // Calculate EMA for remaining values
        for i in period..data.len() {
            let ema = (data[i] - emas.last().unwrap()) * multiplier + emas.last().unwrap();
            emas.push(ema);
        }

        Ok(emas)
    }

    /// Exponential Moving Average (returns single value)
    fn ema_single(&self, data: &[f64], period: usize) -> Result<f64> {
        let emas = self.ema(data, period)?;
        Ok(*emas.last().unwrap_or(&0.0))
    }
}
    /// Exponential Moving Average (returns single value)
#[cfg(test)]
mod tests {
    use super::*;

    struct MockPriceProvider;

    #[async_trait::async_trait]
    impl PriceProvider for MockPriceProvider {
        async fn get_prices(&self, symbol: &str, _period: usize) -> Result<Vec<Price>> {
            // Generate realistic price data
            let mut prices = Vec::new();
            let mut price = 100.0;

            for i in 0..252 {
                let change = (rand::random::<f64>() - 0.5) * 4.0; // +/- 2%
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
    async fn test_rsi_calculation() {
        let analyzer = TechnicalAnalyzer::new(Arc::new(MockPriceProvider));
        let prices = MockPriceProvider.get_prices("TEST", 252).await.unwrap();
        let rsi = analyzer.calculate_rsi(&prices, 14).unwrap();

        assert!(rsi.value >= 0.0 && rsi.value <= 100.0);
    }

    #[tokio::test]
    async fn test_full_technical_analysis() {
        let analyzer = TechnicalAnalyzer::new(Arc::new(MockPriceProvider));
        let report = analyzer.analyze("AAPL").await.unwrap();

        assert_eq!(report.symbol, "AAPL");
        assert!(report.rsi.value >= 0.0 && report.rsi.value <= 100.0);
        assert!(report.confidence >= 0.0 && report.confidence <= 100.0);
    }

    #[test]
    fn test_sma_calculation() {
        let analyzer = TechnicalAnalyzer::new(Arc::new(MockPriceProvider));
        let data = vec![10.0, 20.0, 30.0, 40.0, 50.0];

        let sma = analyzer.sma(&data, 3).unwrap();
        assert_eq!(sma, 40.0); // (30 + 40 + 50) / 3
    }

    #[test]
    fn test_ema_calculation() {
        let analyzer = TechnicalAnalyzer::new(Arc::new(MockPriceProvider));
        let data: Vec<f64> = (1..=100).map(|i| i as f64).collect();

        let emas = analyzer.ema(&data, 10).unwrap();
        assert!(!emas.is_empty());
        assert!(emas.last().unwrap() > &50.0); // EMA should be higher than mid-point due to trend
    }
}
