//! Real fundamental analysis implementation
//!
//! Replaces hardcoded strings with actual financial calculations based on:
//! - Graham's intrinsic value formula
//! - Buffett's quality scoring system
//! - Munger's moat assessment

use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// Financial statement data
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Financials {
    /// Basic financial data
    pub symbol: String,
    pub current_price: f64,
    pub eps: f64,                    // Earnings per share
    pub book_value_per_share: f64,
    pub expected_growth_rate: f64,   // Annual growth rate (0.10 = 10%)

    /// Income statement
    pub revenue: f64,
    pub gross_profit: f64,
    pub operating_income: f64,
    pub net_income: f64,

    /// Balance sheet
    pub total_assets: f64,
    pub total_debt: f64,
    pub shareholder_equity: f64,
    pub current_assets: f64,
    pub current_liabilities: f64,

    /// Cash flow
    pub operating_cash_flow: f64,
    pub capital_expenditure: f64,

    /// Quality metrics
    pub roic: f64,                   // Return on Invested Capital
    pub roe: f64,                    // Return on Equity
    pub roa: f64,                    // Return on Assets
    pub earnings_predictability: f64, // 0-1 scale
}

/// Fundamental analysis report
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FundamentalReport {
    pub symbol: String,
    pub intrinsic_value: f64,
    pub margin_of_safety: f64,        // percentage
    pub quality_score: f64,           // 0-100
    pub moat_score: f64,              // 0-100
    pub financial_health: f64,        // 0-100
    pub valuation: ValuationAssessment,
    pub ratios: FinancialRatios,
    pub recommendations: Vec<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ValuationAssessment {
    pub status: String,  // "Undervalued", "Fair Value", "Overvalued"
    pub price_to_intrinsic_value: f64,
    pub graham_number: f64,
    pub dcf_estimate: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct FinancialRatios {
    pub pe_ratio: f64,
    pub pb_ratio: f64,
    pub ps_ratio: f64,
    pub debt_to_equity: f64,
    pub current_ratio: f64,
    pub gross_margin: f64,
    pub operating_margin: f64,
    pub net_margin: f64,
    pub free_cash_flow_yield: f64,
}

/// Real fundamental analyzer
pub struct FundamentalAnalyzer {
    data_provider: Arc<dyn DataProvider>,
}

/// Data provider trait for fetching financial data
#[async_trait::async_trait]
pub trait DataProvider: Send + Sync {
    async fn get_financials(&self, symbol: &str) -> Result<Financials>;
}

impl FundamentalAnalyzer {
    pub fn new(data_provider: Arc<dyn DataProvider>) -> Self {
        Self { data_provider }
    }

    /// Perform comprehensive fundamental analysis
    pub async fn analyze(&self, symbol: &str) -> Result<FundamentalReport> {
        let financials = self.data_provider.get_financials(symbol).await?;

        let intrinsic_value = self.calculate_graham_intrinsic_value(&financials);
        let quality_score = self.calculate_buffett_quality_score(&financials);
        let moat_score = self.assess_munger_moat(&financials);
        let financial_health = self.assess_financial_health(&financials);
        let ratios = self.calculate_all_ratios(&financials);
        let valuation = self.assess_valuation(&financials, &intrinsic_value, &ratios);

        let margin_of_safety = if intrinsic_value > 0.0 {
            ((intrinsic_value - financials.current_price) / intrinsic_value) * 100.0
        } else {
            0.0
        };

        let recommendations = self.generate_recommendations(
            &financials,
            margin_of_safety,
            quality_score,
            &valuation,
        );

        Ok(FundamentalReport {
            symbol: symbol.to_string(),
            intrinsic_value,
            margin_of_safety,
            quality_score,
            moat_score,
            financial_health,
            valuation,
            ratios,
            recommendations,
        })
    }

    /// Graham's intrinsic value formula: V = EPS × (8.5 + 2g)
    ///
    /// Where:
    /// - V = Intrinsic value per share
    /// - EPS = Earnings per share (trailing twelve months)
    /// - 8.5 = Base P/E ratio for no-growth company
    /// - g = Expected annual growth rate
    /// - 2 = Multiplier for growth (Graham's original formula)
    fn calculate_graham_intrinsic_value(&self, f: &Financials) -> f64 {
        let growth_adjusted_pe = 8.5 + (2.0 * f.expected_growth_rate * 100.0);
        f.eps * growth_adjusted_pe
    }

    /// Graham Number: Maximum price for defensive stock
    /// sqrt(22.5 × EPS × Book Value)
    fn calculate_graham_number(&self, f: &Financials) -> f64 {
        (22.5 * f.eps * f.book_value_per_share).sqrt()
    }

    /// Buffett quality scoring system
    ///
    /// Scoring components:
    /// 1. ROIC > 15%: 25 points
    /// 2. Gross margin > 40%: 20 points
    /// 3. Debt-to-equity < 0.5: 15 points
    /// 4. Current ratio > 1.5: 10 points
    /// 5. Earnings predictability > 80%: 20 points
    /// 6. Free cash flow positive: 10 points
    fn calculate_buffett_quality_score(&self, f: &Financials) -> f64 {
        let mut score = 0.0;

        // ROIC quality
        if f.roic > 0.15 {
            score += 25.0;
        } else if f.roic > 0.10 {
            score += 15.0;
        } else if f.roic > 0.05 {
            score += 5.0;
        }

        // Gross margin (indicates pricing power)
        if f.gross_profit / f.revenue > 0.40 {
            score += 20.0;
        } else if f.gross_profit / f.revenue > 0.30 {
            score += 10.0;
        }

        // Debt level (lower is better)
        let debt_to_equity = if f.shareholder_equity > 0.0 {
            f.total_debt / f.shareholder_equity
        } else {
            999.0
        };

        if debt_to_equity < 0.5 {
            score += 15.0;
        } else if debt_to_equity < 1.0 {
            score += 8.0;
        }

        // Liquidity
        if f.current_assets / f.current_liabilities > 1.5 {
            score += 10.0;
        } else if f.current_assets / f.current_liabilities > 1.0 {
            score += 5.0;
        }

        // Earnings predictability (Buffett loves predictable earnings)
        if f.earnings_predictability > 0.8 {
            score += 20.0;
        } else if f.earnings_predictability > 0.6 {
            score += 10.0;
        }

        // Free cash flow
        let fcf = f.operating_cash_flow - f.capital_expenditure;
        if fcf > 0.0 {
            score += 10.0;
        }

        score
    }

    /// Munger's moat assessment
    ///
    /// Evaluates competitive advantages (Lollapalooza effects)
    fn assess_munger_moat(&self, f: &Financials) -> f64 {
        let mut score = 0.0;

        // Brand power (high gross margin indicates premium pricing)
        let gross_margin = f.gross_profit / f.revenue;
        if gross_margin > 0.60 {
            score += 25.0;  // Strong brand moat
        } else if gross_margin > 0.40 {
            score += 15.0;
        }

        // Network effects (high ROIC can indicate network effects)
        if f.roic > 0.20 {
            score += 20.0;
        } else if f.roic > 0.15 {
            score += 12.0;
        }

        // Switching costs (high operating margin indicates customer lock-in)
        let operating_margin = f.operating_income / f.revenue;
        if operating_margin > 0.25 {
            score += 20.0;
        } else if operating_margin > 0.15 {
            score += 12.0;
        }

        // Cost advantages (scale economies - high ROA)
        if f.roa > 0.15 {
            score += 15.0;
        } else if f.roa > 0.10 {
            score += 8.0;
        }

        // Regulatory advantages (licensing, patents - indicated by high net margin)
        let net_margin = f.net_income / f.revenue;
        if net_margin > 0.20 {
            score += 20.0;
        } else if net_margin > 0.15 {
            score += 12.0;
        }

        score
    }

    /// Financial health assessment
    fn assess_financial_health(&self, f: &Financials) -> f64 {
        let mut score = 0.0;

        // Liquidity
        let current_ratio = f.current_assets / f.current_liabilities;
        if current_ratio > 2.0 {
            score += 25.0;
        } else if current_ratio > 1.5 {
            score += 20.0;
        } else if current_ratio > 1.0 {
            score += 10.0;
        }

        // Solvency
        let debt_to_equity = if f.shareholder_equity > 0.0 {
            f.total_debt / f.shareholder_equity
        } else {
            999.0
        };

        if debt_to_equity < 0.3 {
            score += 25.0;
        } else if debt_to_equity < 0.5 {
            score += 20.0;
        } else if debt_to_equity < 1.0 {
            score += 10.0;
        }

        // Profitability
        if f.roe > 0.20 {
            score += 25.0;
        } else if f.roe > 0.15 {
            score += 20.0;
        } else if f.roe > 0.10 {
            score += 10.0;
        }

        // Cash flow health
        let fcf = f.operating_cash_flow - f.capital_expenditure;
        let fcf_margin = if f.revenue > 0.0 { fcf / f.revenue } else { 0.0 };
        if fcf_margin > 0.15 {
            score += 25.0;
        } else if fcf_margin > 0.10 {
            score += 20.0;
        } else if fcf_margin > 0.05 {
            score += 10.0;
        }

        score
    }

    /// Calculate all financial ratios
    fn calculate_all_ratios(&self, f: &Financials) -> FinancialRatios {
        let pe_ratio = if f.eps > 0.0 { f.current_price / f.eps } else { 0.0 };
        let pb_ratio = if f.book_value_per_share > 0.0 {
            f.current_price / f.book_value_per_share
        } else {
            0.0
        };

        let market_cap = f.current_price * 100_000_000.0; // Assume 100M shares
        let ps_ratio = if f.revenue > 0.0 { market_cap / f.revenue } else { 0.0 };

        let debt_to_equity = if f.shareholder_equity > 0.0 {
            f.total_debt / f.shareholder_equity
        } else {
            999.0
        };

        let current_ratio = f.current_assets / f.current_liabilities;

        let gross_margin = if f.revenue > 0.0 { f.gross_profit / f.revenue } else { 0.0 };
        let operating_margin = if f.revenue > 0.0 { f.operating_income / f.revenue } else { 0.0 };
        let net_margin = if f.revenue > 0.0 { f.net_income / f.revenue } else { 0.0 };

        let fcf = f.operating_cash_flow - f.capital_expenditure;
        let fcf_yield = if market_cap > 0.0 { fcf / market_cap } else { 0.0 };

        FinancialRatios {
            pe_ratio,
            pb_ratio,
            ps_ratio,
            debt_to_equity,
            current_ratio,
            gross_margin,
            operating_margin,
            net_margin,
            free_cash_flow_yield: fcf_yield,
        }
    }

    /// Valuation assessment
    fn assess_valuation(
        &self,
        f: &Financials,
        intrinsic_value: &f64,
        ratios: &FinancialRatios,
    ) -> ValuationAssessment {
        let price_to_intrinsic = if *intrinsic_value > 0.0 {
            f.current_price / *intrinsic_value
        } else {
            999.0
        };

        let graham_number = self.calculate_graham_number(f);

        // Simple DCF estimate
        let discount_rate: f64 = 0.10; // 10% discount rate
        let terminal_growth: f64 = 0.03; // 3% terminal growth
        let years = 10;
        let mut dcf_value = 0.0;

        for year in 1..=years {
            let future_cash_flow = f.eps * (1.0 + f.expected_growth_rate).powi(year as i32);
            let pv = future_cash_flow / (1.0 + discount_rate).powi(year as i32);
            dcf_value += pv;
        }

        let terminal_value = (f.eps * (1.0 + f.expected_growth_rate).powi(years))
            * (1.0 + terminal_growth)
            / (discount_rate - terminal_growth);
        let pv_terminal = terminal_value / (1.0 + discount_rate).powi(years);
        dcf_value += pv_terminal;

        let status = if price_to_intrinsic < 0.8 {
            "Undervalued".to_string()
        } else if price_to_intrinsic < 1.2 {
            "Fair Value".to_string()
        } else {
            "Overvalued".to_string()
        };

        ValuationAssessment {
            status,
            price_to_intrinsic_value: price_to_intrinsic,
            graham_number,
            dcf_estimate: dcf_value,
        }
    }

    /// Generate investment recommendations
    fn generate_recommendations(
        &self,
        f: &Financials,
        margin_of_safety: f64,
        quality_score: f64,
        valuation: &ValuationAssessment,
    ) -> Vec<String> {
        let mut recommendations = Vec::new();

        // Margin of safety assessment
        if margin_of_safety > 30.0 {
            recommendations.push(format!(
                "✅ Strong margin of safety: {:.1}% - significant undervaluation",
                margin_of_safety
            ));
        } else if margin_of_safety > 15.0 {
            recommendations.push(format!(
                "⚠️ Moderate margin of safety: {:.1}%",
                margin_of_safety
            ));
        } else if margin_of_safety > 0.0 {
            recommendations.push(format!(
                "⚠️ Low margin of safety: {:.1}% - limited downside protection",
                margin_of_safety
            ));
        } else {
            recommendations.push(format!(
                "❌ No margin of safety: {:.1}% - overvalued",
                margin_of_safety
            ));
        }

        // Quality assessment
        if quality_score > 80.0 {
            recommendations.push(format!(
                "⭐ Exceptional quality: {:.0}/100 - meets Buffett's criteria",
                quality_score
            ));
        } else if quality_score > 60.0 {
            recommendations.push(format!(
                "✓ Good quality: {:.0}/100",
                quality_score
            ));
        } else if quality_score > 40.0 {
            recommendations.push(format!(
                "⚠️ Average quality: {:.0}/100",
                quality_score
            ));
        } else {
            recommendations.push(format!(
                "❌ Poor quality: {:.0}/100 - does not meet quality standards",
                quality_score
            ));
        }

        // Valuation status
        match valuation.status.as_str() {
            "Undervalued" => {
                recommendations.push(format!(
                    "💰 Undervalued: Price is {:.1}% of intrinsic value",
                    valuation.price_to_intrinsic_value * 100.0
                ));
            }
            "Fair Value" => {
                recommendations.push("📊 Fair Value: Price near intrinsic value".to_string());
            }
            "Overvalued" => {
                recommendations.push(format!(
                    "⚠️ Overvalued: Price is {:.1}% of intrinsic value",
                    valuation.price_to_intrinsic_value * 100.0
                ));
            }
            _ => {}
        }

        // Graham number comparison
        if f.current_price < valuation.graham_number {
            recommendations.push(format!(
                "✓ Below Graham Number: ${:.2} < ${:.2} - defensive value",
                f.current_price, valuation.graham_number
            ));
        }

        recommendations
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    struct MockDataProvider;

    #[async_trait::async_trait]
    impl DataProvider for MockDataProvider {
        async fn get_financials(&self, symbol: &str) -> Result<Financials> {
            Ok(Financials {
                symbol: symbol.to_string(),
                current_price: 150.0,
                eps: 10.0,
                book_value_per_share: 80.0,
                expected_growth_rate: 0.10,
                revenue: 100_000_000_000.0,
                gross_profit: 60_000_000_000.0,
                operating_income: 40_000_000_000.0,
                net_income: 30_000_000_000.0,
                total_assets: 350_000_000_000.0,
                total_debt: 100_000_000_000.0,
                shareholder_equity: 200_000_000_000.0,
                current_assets: 150_000_000_000.0,
                current_liabilities: 80_000_000_000.0,
                operating_cash_flow: 110_000_000_000.0,
                capital_expenditure: 10_000_000_000.0,
                roic: 0.25,
                roe: 0.15,
                roa: 0.086,
                earnings_predictability: 0.85,
            })
        }
    }

    #[tokio::test]
    async fn test_graham_formula() {
        let analyzer = FundamentalAnalyzer::new(Arc::new(MockDataProvider));
        let report = analyzer.analyze("AAPL").await.unwrap();

        // V = EPS × (8.5 + 2g) = 10 × (8.5 + 2×10) = 10 × 28.5 = 285
        assert!((report.intrinsic_value - 285.0).abs() < 1.0);
    }

    #[tokio::test]
    async fn test_graham_number() {
        let analyzer = FundamentalAnalyzer::new(Arc::new(MockDataProvider));
        let report = analyzer.analyze("AAPL").await.unwrap();

        // sqrt(22.5 × 10 × 80) = sqrt(18000) ≈ 134.16
        assert!((report.valuation.graham_number - 134.16).abs() < 1.0);
    }

    #[tokio::test]
    async fn test_buffett_quality_score() {
        let analyzer = FundamentalAnalyzer::new(Arc::new(MockDataProvider));
        let report = analyzer.analyze("AAPL").await.unwrap();

        // With ROIC=25%, gross_margin=60%, debt_to_equity=0.5, etc.
        // Should score high (80+)
        assert!(report.quality_score > 80.0);
        assert!(report.quality_score <= 100.0);
    }

    #[tokio::test]
    async fn test_financial_ratios() {
        let analyzer = FundamentalAnalyzer::new(Arc::new(MockDataProvider));
        let report = analyzer.analyze("AAPL").await.unwrap();

        assert_eq!(report.ratios.pe_ratio, 150.0 / 10.0); // 15.0
        assert_eq!(report.ratios.pb_ratio, 150.0 / 80.0); // 1.875
        assert_eq!(report.ratios.current_ratio, 150.0 / 80.0); // 1.875
        assert_eq!(report.ratios.gross_margin, 0.6); // 60%
    }
}
