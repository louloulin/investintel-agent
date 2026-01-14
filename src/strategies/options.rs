//! Options Trading Strategies
//!
//! Implements options pricing, Greeks calculation, and basic options strategies

use anyhow::{Context, Result};
use chrono::{DateTime, Utc, Datelike};
use serde::{Deserialize, Serialize};

/// Option type
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum OptionType {
    Call,
    Put,
}

/// Option position side
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum PositionSide {
    Long,
    Short,
}

/// Option contract basic info
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionContract {
    pub symbol: String,
    pub option_type: OptionType,
    pub strike_price: f64,
    pub expiration_date: DateTime<Utc>,
    pub underlying_price: f64,
    pub implied_volatility: f64,
    pub risk_free_rate: f64,
}

/// Option Greeks
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub struct Greeks {
    pub delta: f64,
    pub gamma: f64,
    pub theta: f64,
    pub vega: f64,
    pub rho: f64,
}

/// Options pricing and analysis engine
pub struct OptionsEngine {
    risk_free_rate: f64,
}

impl OptionsEngine {
    /// Create a new options engine
    ///
    /// # Arguments
    /// * `risk_free_rate` - Annual risk-free rate (e.g., 0.05 for 5%)
    pub fn new(risk_free_rate: f64) -> Self {
        Self { risk_free_rate }
    }

    /// Create with default risk-free rate (4%)
    pub fn default() -> Self {
        Self::new(0.04)
    }

    /// Calculate Black-Scholes option price
    ///
    /// # Arguments
    /// * `contract` - Option contract details
    ///
    /// # Returns
    /// * Option premium price
    pub fn black_scholes_price(&self, contract: &OptionContract) -> f64 {
        let S = contract.underlying_price;
        let K = contract.strike_price;
        let r = contract.risk_free_rate;
        let sigma = contract.implied_volatility;
        let T = self.time_to_expiry(contract.expiration_date);

        if T <= 0.0 {
            // Option has expired
            return match contract.option_type {
                OptionType::Call => (S - K).max(0.0),
                OptionType::Put => (K - S).max(0.0),
            };
        }

        let d1 = (f64::ln(S / K) + (r + 0.5 * sigma * sigma) * T) / (sigma * f64::sqrt(T));
        let d2 = d1 - sigma * f64::sqrt(T);

        match contract.option_type {
            OptionType::Call => {
                S * self.normal_cdf(d1) - K * f64::exp(-r * T) * self.normal_cdf(d2)
            }
            OptionType::Put => {
                K * f64::exp(-r * T) * self.normal_cdf(-d2) - S * self.normal_cdf(-d1)
            }
        }
    }

    /// Calculate option Greeks
    ///
    /// # Arguments
    /// * `contract` - Option contract details
    ///
    /// # Returns
    /// * Greeks (delta, gamma, theta, vega, rho)
    pub fn calculate_greeks(&self, contract: &OptionContract) -> Greeks {
        let S = contract.underlying_price;
        let K = contract.strike_price;
        let r = contract.risk_free_rate;
        let sigma = contract.implied_volatility;
        let T = self.time_to_expiry(contract.expiration_date);

        if T <= 0.0 {
            return Greeks {
                delta: 0.0,
                gamma: 0.0,
                theta: 0.0,
                vega: 0.0,
                rho: 0.0,
            };
        }

        let d1 = (f64::ln(S / K) + (r + 0.5 * sigma * sigma) * T) / (sigma * f64::sqrt(T));
        let d2 = d1 - sigma * f64::sqrt(T);

        let n_d1 = self.normal_pdf(d1);
        let N_d1 = self.normal_cdf(d1);
        let N_d2 = self.normal_cdf(d2);
        let N_neg_d1 = self.normal_cdf(-d1);
        let N_neg_d2 = self.normal_cdf(-d2);

        let sqrt_t = f64::sqrt(T);
        let exp_neg_rt = f64::exp(-r * T);

        let (delta, gamma, theta, vega, rho) = match contract.option_type {
            OptionType::Call => (
                N_d1,
                n_d1 / (S * sigma * sqrt_t),
                -(S * n_d1 * sigma) / (2.0 * sqrt_t) - r * K * exp_neg_rt * N_d2,
                S * n_d1 * sqrt_t / 100.0, // Per 1% volatility change
                K * T * exp_neg_rt * N_d2 / 100.0, // Per 1% rate change
            ),
            OptionType::Put => (
                -N_neg_d1,
                n_d1 / (S * sigma * sqrt_t),
                -(S * n_d1 * sigma) / (2.0 * sqrt_t) + r * K * exp_neg_rt * N_neg_d2,
                S * n_d1 * sqrt_t / 100.0,
                -K * T * exp_neg_rt * N_neg_d2 / 100.0,
            ),
        };

        Greeks { delta, gamma, theta, vega, rho }
    }

    /// Calculate implied volatility from market price using Newton-Raphson
    ///
    /// # Arguments
    /// * `market_price` - Observed market price
    /// * `contract` - Option contract (will use implied_volatility as initial guess)
    ///
    /// # Returns
    /// * Implied volatility
    pub fn implied_volatility(&self, market_price: f64, mut contract: OptionContract) -> f64 {
        let tolerance = 1e-6;
        let max_iterations = 100;
        let mut iv = contract.implied_volatility;

        for _ in 0..max_iterations {
            contract.implied_volatility = iv;
            let price = self.black_scholes_price(&contract);
            let diff = price - market_price;

            if f64::abs(diff) < tolerance {
                return iv;
            }

            // Calculate vega (sensitivity to volatility)
            let greeks = self.calculate_greeks(&contract);

            if greeks.vega == 0.0 {
                break;
            }

            // Newton-Raphson update
            iv = iv - diff / (greeks.vega * 100.0); // Convert back from per-1% basis

            if iv < 0.01 {
                iv = 0.01; // Floor at 1%
            }
            if iv > 5.0 {
                iv = 5.0; // Cap at 500%
            }
        }

        iv
    }

    /// Calculate time to expiry in years
    fn time_to_expiry(&self, expiration: DateTime<Utc>) -> f64 {
        let now = Utc::now();
        let duration = expiration.signed_duration_since(now);

        if duration.num_seconds() <= 0 {
            return 0.0;
        }

        let days = duration.num_days() as f64;
        days / 365.0
    }

    /// Standard normal cumulative distribution function
    fn normal_cdf(&self, x: f64) -> f64 {
        // Abramowitz and Stegun approximation
        const A1: f64 = 0.254829592;
        const A2: f64 = -0.284496736;
        const A3: f64 = 1.421413741;
        const A4: f64 = -1.453152027;
        const A5: f64 = 1.061405429;
        const P: f64 = 0.3275911;

        let sign = if x < 0.0 { -1.0 } else { 1.0 };
        let x = x.abs();

        let t = 1.0 / (1.0 + P * x);
        let y = 1.0 - (((((A5 * t + A4) * t) + A3) * t + A2) * t + A1) * t * f64::exp(-x * x / 2.0);

        0.5 * (1.0 + sign * y)
    }

    /// Standard normal probability density function
    fn normal_pdf(&self, x: f64) -> f64 {
        f64::exp(-x * x / 2.0) / f64::sqrt(2.0 * std::f64::consts::PI)
    }

    /// Calculate profit/loss for an option position at expiration
    ///
    /// # Arguments
    /// * `contract` - Option contract
    /// * `position` - Long or Short
    /// * `premium_paid` - Premium paid/received per contract
    /// * `underlying_at_expiry` - Underlying price at expiration
    ///
    /// # Returns
    /// * Profit/loss per share (multiply by 100 for per contract)
    pub fn profit_at_expiration(
        &self,
        contract: &OptionContract,
        position: PositionSide,
        premium_paid: f64,
        underlying_at_expiry: f64,
    ) -> f64 {
        let intrinsic_value = match contract.option_type {
            OptionType::Call => (underlying_at_expiry - contract.strike_price).max(0.0),
            OptionType::Put => (contract.strike_price - underlying_at_expiry).max(0.0),
        };

        match position {
            PositionSide::Long => intrinsic_value - premium_paid,
            PositionSide::Short => premium_paid - intrinsic_value,
        }
    }

    /// Calculate break-even price for an option position
    ///
    /// # Arguments
    /// * `contract` - Option contract
    /// * `position` - Long or Short
    /// * `premium_paid` - Premium paid/received
    ///
    /// # Returns
    /// * Break-even underlying price
    pub fn break_even(&self, contract: &OptionContract, position: PositionSide, premium_paid: f64) -> f64 {
        match (contract.option_type, position) {
            (OptionType::Call, PositionSide::Long) => contract.strike_price + premium_paid,
            (OptionType::Call, PositionSide::Short) => contract.strike_price + premium_paid,
            (OptionType::Put, PositionSide::Long) => contract.strike_price - premium_paid,
            (OptionType::Put, PositionSide::Short) => contract.strike_price - premium_paid,
        }
    }
}

/// Options strategy recommendation
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OptionsRecommendation {
    pub strategy: String,
    pub contracts: Vec<OptionContract>,
    pub expected_return: f64,
    pub risk_level: String,
    pub max_profit: f64,
    pub max_loss: f64,
    pub timestamp: DateTime<Utc>,
}

impl Default for OptionsEngine {
    fn default() -> Self {
        Self::default()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn create_test_contract() -> OptionContract {
        OptionContract {
            symbol: "AAPL".to_string(),
            option_type: OptionType::Call,
            strike_price: 150.0,
            expiration_date: Utc::now() + chrono::Duration::days(30),
            underlying_price: 155.0,
            implied_volatility: 0.25,
            risk_free_rate: 0.04,
        }
    }

    #[test]
    fn test_black_scholes_call() {
        let engine = OptionsEngine::default();
        let contract = create_test_contract();

        let price = engine.black_scholes_price(&contract);
        assert!(price > 0.0, "Call option with ITM strike should have positive value");
        assert!(price > contract.underlying_price - contract.strike_price,
                "Call price should be at least intrinsic value");
    }

    #[test]
    fn test_black_scholes_put() {
        let engine = OptionsEngine::default();
        let mut contract = create_test_contract();
        contract.option_type = OptionType::Put;
        contract.underlying_price = 145.0; // ITM

        let price = engine.black_scholes_price(&contract);
        assert!(price > 0.0, "Put option with ITM strike should have positive value");
    }

    #[test]
    fn test_greeks_call() {
        let engine = OptionsEngine::default();
        let contract = create_test_contract();

        let greeks = engine.calculate_greeks(&contract);
        assert!(greeks.delta > 0.0 && greeks.delta < 1.0, "Call delta should be between 0 and 1");
        assert!(greeks.gamma > 0.0, "Gamma should be positive");
        assert!(greeks.vega > 0.0, "Vega should be positive");
    }

    #[test]
    fn test_greeks_put() {
        let engine = OptionsEngine::default();
        let mut contract = create_test_contract();
        contract.option_type = OptionType::Put;

        let greeks = engine.calculate_greeks(&contract);
        assert!(greeks.delta < 0.0 && greeks.delta > -1.0, "Put delta should be between -1 and 0");
        assert!(greeks.gamma > 0.0, "Gamma should be positive");
    }

    #[test]
    fn test_profit_at_expiration() {
        let engine = OptionsEngine::default();
        let contract = create_test_contract();
        let premium = 5.0;

        // Long call
        let profit = engine.profit_at_expiration(&contract, PositionSide::Long, premium, 160.0);
        assert_eq!(profit, 160.0 - 150.0 - 5.0, "Long call profit should be intrinsic minus premium");

        // Short call
        let profit = engine.profit_at_expiration(&contract, PositionSide::Short, premium, 140.0);
        assert_eq!(profit, premium, "Short call should keep premium when OTM");
    }

    #[test]
    fn test_break_even() {
        let engine = OptionsEngine::default();
        let contract = create_test_contract();
        let premium = 5.0;

        let be_call = engine.break_even(&contract, PositionSide::Long, premium);
        assert_eq!(be_call, 155.0, "Call break-even should be strike + premium");

        let mut put_contract = contract.clone();
        put_contract.option_type = OptionType::Put;
        let be_put = engine.break_even(&put_contract, PositionSide::Long, premium);
        assert_eq!(be_put, 145.0, "Put break-even should be strike - premium");
    }
}
