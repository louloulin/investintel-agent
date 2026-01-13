//! Real analysis modules for investment intelligence
//!
//! This module contains production-ready implementations of:
//! - Fundamental analysis (Graham, Buffett, Munger frameworks)
//! - Technical analysis (RSI, MACD, Bollinger Bands, etc.)
//! - Risk analysis (VaR, volatility, drawdown, Sharpe ratio)

pub mod fundamental;
pub mod technical;
pub mod risk;

pub use fundamental::{FundamentalAnalyzer, FundamentalReport};
pub use technical::{TechnicalAnalyzer, TechnicalReport};
pub use risk::{RiskAnalyzer, RiskReport};
