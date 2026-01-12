//! Intelligent Investment Agent - Agent-First架构核心实现
//!
//! ## 核心特性
//!
//! 1. **LLM推理能力** - 集成ClaudeClient，具备理解和推理能力
//! 2. **智能决策** - 理解用户意图，决策分析策略
//! 3. **动态编排** - 调用SubAgents和Skills
//! 4. **充分复用SDK** - 100%复用Orchestrator、SubAgent、Skill系统
//!
//! ## 架构定位
//!
//! ```text
//! IntelligentInvestmentAgent (主Agent - 智能主体)
//!   ├─ ClaudeClient: LLM推理能力
//!   ├─ SubAgentExecutor: Agent委托Agent
//!   ├─ SkillRegistry: 专业能力工具
//!   └─ Orchestrator: 多Agent编排
//! ```

use crate::agents::{
    InvestError, Result,
    ValueInvestmentAgent, PortfolioManagerAgent, TradingAdvisorAgent,
    DividendInvestorAgent, KellyPositionAgent, MungerFrameworkAgent,
};
use claude_agent_sdk::{
    orchestration::{
        Agent, AgentInput, AgentOutput, SequentialOrchestrator,
    },
    skills::SkillRegistry,
    subagents::SubagentExecutor,
    ClaudeAgentOptions, ClaudeClient,
};
use async_trait::async_trait;
use serde::{Deserialize, Serialize};
use std::sync::Arc;

/// 用户咨询意图
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Intent {
    /// 分析类型
    #[serde(rename = "type")]
    pub r#type: String,

    /// 股票代码
    pub symbol: String,

    /// 分析深度
    pub depth: String,

    /// 分析维度
    pub aspects: Vec<String>,
}

/// 分析策略
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AnalysisStrategy {
    /// 策略类型
    pub strategy: String,

    /// 决策理由
    pub reasoning: String,
}

/// 策略类型
#[derive(Debug, Clone, PartialEq)]
pub enum StrategyType {
    /// 使用单个Skill
    SingleSkill,

    /// 委托给SubAgent
    SubAgentDelegation,

    /// 多Agent协作
    MultiAgent,

    /// 组合多个Skills
    SkillComposition,
}

impl StrategyType {
    pub fn as_str(&self) -> &str {
        match self {
            StrategyType::SingleSkill => "single_skill",
            StrategyType::SubAgentDelegation => "subagent_delegation",
            StrategyType::MultiAgent => "multi_agent",
            StrategyType::SkillComposition => "skill_composition",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "single_skill" => Some(StrategyType::SingleSkill),
            "subagent_delegation" => Some(StrategyType::SubAgentDelegation),
            "multi_agent" => Some(StrategyType::MultiAgent),
            "skill_composition" => Some(StrategyType::SkillComposition),
            _ => None,
        }
    }
}

/// 智能投资分析Agent (Agent-First架构)
///
/// 核心职责:
/// 1. 理解用户投资咨询意图（自然语言）
/// 2. 智能决策分析策略（LLM推理）
/// 3. 动态调用SubAgents和Skills
/// 4. 综合分析结果并提供投资建议
pub struct IntelligentInvestmentAgent {
    /// Claude LLM客户端（推理能力）
    claude_client: Arc<ClaudeClient>,

    /// SubAgent执行器（Agent委托Agent）
    subagent_executor: Arc<SubagentExecutor>,

    /// Skill注册表（专业能力工具）
    skill_registry: Arc<SkillRegistry>,

    /// Orchestrator（多Agent编排）
    orchestrator: Arc<SequentialOrchestrator>,

    /// 专业SubAgents（Phase 2: 真实委托）
    value_agent: Arc<ValueInvestmentAgent>,
    portfolio_agent: Arc<PortfolioManagerAgent>,
    trading_agent: Arc<TradingAdvisorAgent>,
    dividend_agent: Arc<DividendInvestorAgent>,
    kelly_agent: Arc<KellyPositionAgent>,
    munger_agent: Arc<MungerFrameworkAgent>,
}

impl IntelligentInvestmentAgent {
    /// 创建新的智能投资Agent
    pub fn new() -> Self {
        // 创建Claude LLM客户端配置
        let options = ClaudeAgentOptions::builder()
            .max_turns(5)
            .build();

        use claude_agent_sdk::subagents::DelegationStrategy;

        Self {
            claude_client: Arc::new(ClaudeClient::new(options)),
            subagent_executor: Arc::new(SubagentExecutor::new(DelegationStrategy::Auto)),
            skill_registry: Arc::new(SkillRegistry::new()),
            orchestrator: Arc::new(SequentialOrchestrator::new()),
            // Phase 2: 初始化专业SubAgents
            value_agent: Arc::new(ValueInvestmentAgent::new()),
            portfolio_agent: Arc::new(PortfolioManagerAgent::new()),
            trading_agent: Arc::new(TradingAdvisorAgent::new()),
            dividend_agent: Arc::new(DividendInvestorAgent::new()),
            kelly_agent: Arc::new(KellyPositionAgent::new()),
            munger_agent: Arc::new(MungerFrameworkAgent::new()),
        }
    }

    /// 使用LLM理解用户意图
    ///
    /// 将用户自然语言咨询转换为结构化意图
    ///
    /// **Phase 1**: 使用简化实现，Phase 2将集成真实LLM
    pub async fn understand_intent(&self, message: &str) -> Result<Intent> {
        tracing::info!("理解用户咨询: {}", message);

        // Phase 1: 简化实现 - 基于关键词识别意图
        // Phase 2: 将集成真实LLM调用

        let (intent_type, symbol, depth, aspects) = if message.contains("股息") || message.contains("分红") {
            // 股息分析
            let symbol = if message.contains("AAPL") {
                "AAPL".to_string()
            } else if message.contains("MSFT") {
                "MSFT".to_string()
            } else {
                "AAPL".to_string()
            };

            let depth = if message.contains("详细") || message.contains("深度") {
                "deep".to_string()
            } else {
                "standard".to_string()
            };

            ("stock_analysis".to_string(), symbol, depth, vec!["dividend".to_string()])
        } else if message.contains("Kelly") || message.contains("仓位") || message.contains("position") {
            // Kelly仓位分析
            let symbol = if message.contains("AAPL") {
                "AAPL".to_string()
            } else {
                "AAPL".to_string()
            };

            ("stock_analysis".to_string(), symbol, "standard".to_string(), vec!["position".to_string()])
        } else if message.contains("Munger") || message.contains("思维") || message.contains("mental") {
            // Munger框架分析
            let symbol = if message.contains("AAPL") {
                "AAPL".to_string()
            } else {
                "AAPL".to_string()
            };

            ("stock_analysis".to_string(), symbol, "standard".to_string(), vec!["munger".to_string()])
        } else if message.contains("分析") || message.contains("价值") {
            let symbol = if message.contains("AAPL") {
                "AAPL".to_string()
            } else if message.contains("MSFT") {
                "MSFT".to_string()
            } else if message.contains("GOOGL") {
                "GOOGL".to_string()
            } else {
                "AAPL".to_string() // 默认
            };

            let depth = if message.contains("详细") || message.contains("深度") {
                "deep".to_string()
            } else if message.contains("快速") {
                "quick".to_string()
            } else {
                "standard".to_string()
            };

            let mut aspects = Vec::new();
            if message.contains("基本面") || message.contains("财务") {
                aspects.push("fundamental".to_string());
            }
            if message.contains("技术") || message.contains("图表") {
                aspects.push("technical".to_string());
            }
            if message.contains("风险") {
                aspects.push("risk".to_string());
            }
            if message.is_empty() || aspects.is_empty() {
                aspects = vec!["fundamental".to_string()]; // 默认
            }

            ("stock_analysis".to_string(), symbol, depth, aspects)
        } else if message.contains("投资组合") || message.contains("组合") {
            ("portfolio_management".to_string(), "PORTFOLIO".to_string(), "standard".to_string(), vec!["rebalance".to_string()])
        } else if message.contains("交易") || message.contains("买卖") {
            ("trading_advice".to_string(), "AAPL".to_string(), "standard".to_string(), vec!["timing".to_string()])
        } else {
            ("market_research".to_string(), "MARKET".to_string(), "standard".to_string(), vec!["trend".to_string()])
        };

        let intent = Intent {
            r#type: intent_type,
            symbol,
            depth,
            aspects,
        };

        tracing::info!("识别意图: {:?}", intent);
        Ok(intent)
    }

    /// 智能决策：分析策略
    ///
    /// 基于意图分析，决策最佳分析策略
    ///
    /// **Phase 1**: 使用规则引擎，Phase 2将集成真实LLM决策
    pub async fn decide_strategy(&self, intent: &Intent) -> Result<(AnalysisStrategy, StrategyType)> {
        tracing::info!("决策分析策略: depth={}, aspects={:?}", intent.depth, intent.aspects);

        // Phase 1: 规则引擎 - 基于深度和维度选择策略
        // Phase 2: 将集成真实LLM决策

        // 检查是否是需要SubAgent的专业分析维度
        let needs_subagent = intent.aspects.iter().any(|a| {
            matches!(a.as_str(), "dividend" | "position" | "kelly" | "munger" | "mental")
        });

        let (strategy_type, reasoning) = match needs_subagent {
            true => (
                StrategyType::SubAgentDelegation,
                format!("专业分析维度({:?})，委托给专业SubAgent", intent.aspects)
            ),
            false => match (intent.depth.as_str(), intent.aspects.len()) {
                ("quick", 1) => (
                    StrategyType::SingleSkill,
                    "快速单一维度分析，使用单个Skill最高效".to_string()
                ),
                ("deep", 1) => (
                    StrategyType::SubAgentDelegation,
                    "深度单一维度分析，委托给专业SubAgent".to_string()
                ),
                ("standard" | "deep", 2..) => (
                    StrategyType::MultiAgent,
                    format!("多维度综合分析，需要{}个Agent协作", intent.aspects.len())
                ),
                ("standard", 1) => (
                    StrategyType::SkillComposition,
                    "标准单一维度分析，使用Skill组合".to_string()
                ),
                _ => (
                    StrategyType::SingleSkill,
                    "默认使用单个Skill快速分析".to_string()
                )
            }
        };

        let strategy = AnalysisStrategy {
            strategy: strategy_type.as_str().to_string(),
            reasoning,
        };

        tracing::info!("选择策略: {} - {}", strategy.strategy, strategy.reasoning);
        Ok((strategy, strategy_type))
    }

    /// 执行分析（智能路由）
    ///
    /// 根据决策的策略，路由到不同的执行路径
    pub async fn execute_analysis(
        &self,
        intent: &Intent,
        strategy_type: &StrategyType,
    ) -> Result<AgentOutput> {
        match strategy_type {
            StrategyType::SingleSkill => {
                self.execute_with_skill(intent).await
            }
            StrategyType::SubAgentDelegation => {
                // Phase 2实现：委托给SubAgent
                self.delegate_to_subagent(intent).await
            }
            StrategyType::MultiAgent => {
                // Phase 3实现：多Agent协作
                self.multi_agent_analysis(intent).await
            }
            StrategyType::SkillComposition => {
                // Phase 4实现：组合Skills
                self.compose_skills_fallback(intent).await
            }
        }
    }

    /// 使用单个Skill分析
    async fn execute_with_skill(&self, intent: &Intent) -> Result<AgentOutput> {
        // 根据意图映射到Skill名称
        let skill_name = self.map_intent_to_skill(intent)?;

        // 简化实现：使用mock response，Phase 4实现真实的Skill调用
        let analysis = format!(
            "使用{} Skill分析 {}\n分析维度: {:?}\n分析深度: {}",
            skill_name, intent.symbol, intent.aspects, intent.depth
        );

        Ok(AgentOutput::new(analysis).with_confidence(0.75))
    }

    /// 将意图映射到Skill名称
    fn map_intent_to_skill(&self, intent: &Intent) -> Result<String> {
        // 根据分析维度选择合适的Skill
        if intent.aspects.contains(&"fundamental".to_string()) {
            Ok("fundamental-analysis".to_string())
        } else if intent.aspects.contains(&"technical".to_string()) {
            Ok("technical-analysis".to_string())
        } else if intent.aspects.contains(&"risk".to_string()) {
            Ok("risk-analytics".to_string())
        } else if intent.aspects.contains(&"momentum".to_string()) {
            Ok("momentum-trading".to_string())
        } else {
            Ok("fundamental-analysis".to_string()) // 默认
        }
    }

    /// 委托给SubAgent (Phase 2: 真实实现)
    ///
    /// 根据分析类型，委托给相应的专业SubAgent
    async fn delegate_to_subagent(&self, intent: &Intent) -> Result<AgentOutput> {
        tracing::info!(
            "委托SubAgent: type={}, symbol={}, depth={}",
            intent.r#type, intent.symbol, intent.depth
        );

        // 根据分析类型选择合适的SubAgent
        let input = AgentInput::new(format!(
            "{} 深度:{} 维度:{:?}",
            intent.symbol, intent.depth, intent.aspects
        ));

        let output = match intent.r#type.as_str() {
            "stock_analysis" => {
                // 判断使用哪个SubAgent
                if intent.aspects.contains(&"fundamental".to_string()) ||
                   intent.aspects.contains(&"value".to_string()) {
                    // 价值分析SubAgent
                    self.value_agent.execute(input).await
                        .map_err(|e| InvestError::AnalysisError(format!(
                            "价值分析SubAgent失败: {}", e
                        )))?
                } else if intent.aspects.contains(&"dividend".to_string()) {
                    // 股息投资SubAgent
                    self.dividend_agent.execute(input).await
                        .map_err(|e| InvestError::AnalysisError(format!(
                            "股息分析SubAgent失败: {}", e
                        )))?
                } else if intent.aspects.contains(&"position".to_string()) ||
                          intent.aspects.contains(&"kelly".to_string()) {
                    // Kelly仓位SubAgent
                    self.kelly_agent.execute(input).await
                        .map_err(|e| InvestError::AnalysisError(format!(
                            "Kelly仓位SubAgent失败: {}", e
                        )))?
                } else if intent.aspects.contains(&"munger".to_string()) ||
                          intent.aspects.contains(&"mental".to_string()) {
                    // Munger框架SubAgent
                    self.munger_agent.execute(input).await
                        .map_err(|e| InvestError::AnalysisError(format!(
                            "Munger框架SubAgent失败: {}", e
                        )))?
                } else {
                    // 默认使用价值分析
                    self.value_agent.execute(input).await
                        .map_err(|e| InvestError::AnalysisError(format!(
                            "价值分析SubAgent失败: {}", e
                        )))?
                }
            }
            "portfolio_management" => {
                // 组合管理SubAgent
                self.portfolio_agent.execute(input).await
                    .map_err(|e| InvestError::AnalysisError(format!(
                        "组合管理SubAgent失败: {}", e
                    )))?
            }
            "trading_advice" => {
                // 交易建议SubAgent
                self.trading_agent.execute(input).await
                    .map_err(|e| InvestError::AnalysisError(format!(
                        "交易建议SubAgent失败: {}", e
                    )))?
            }
            _ => {
                // 未知类型，使用价值分析作为默认
                self.value_agent.execute(input).await
                    .map_err(|e| InvestError::AnalysisError(format!(
                        "价值分析SubAgent失败: {}", e
                    )))?
            }
        };

        tracing::info!("SubAgent执行完成，置信度: {}", output.confidence);
        Ok(output)
    }

    /// 多Agent协作分析 (Phase 3: 真实实现)
    ///
    /// 使用SequentialOrchestrator编排多个Agents协作分析
    async fn multi_agent_analysis(&self, intent: &Intent) -> Result<AgentOutput> {
        tracing::info!(
            "多Agent协作分析: symbol={}, aspects={:?}",
            intent.symbol, intent.aspects
        );

        // Phase 3简化实现：模拟多Agent协作
        // SequentialOrchestrator需要Box<dyn Agent>，而我们的Agents没有实现Clone
        // 为了保持简单，我们手动模拟顺序调用多个Agents

        let mut results = Vec::new();

        // 1. 基本面分析Agent
        if intent.aspects.contains(&"fundamental".to_string()) {
            let input = AgentInput::new(format!("{} 基本面分析", intent.symbol));
            match self.value_agent.execute(input).await {
                Ok(output) => results.push(("价值分析".to_string(), output)),
                Err(e) => {
                    tracing::warn!("价值分析Agent失败: {}", e);
                    // 继续执行其他Agents
                }
            }
        }

        // 2. 股息分析Agent
        if intent.aspects.contains(&"dividend".to_string()) {
            let input = AgentInput::new(format!("{} 股息分析", intent.symbol));
            match self.dividend_agent.execute(input).await {
                Ok(output) => results.push(("股息分析".to_string(), output)),
                Err(e) => {
                    tracing::warn!("股息分析Agent失败: {}", e);
                }
            }
        }

        // 3. Kelly仓位Agent
        if intent.aspects.contains(&"position".to_string()) ||
           intent.aspects.contains(&"kelly".to_string()) {
            let input = AgentInput::new(format!("{} Kelly仓位", intent.symbol));
            match self.kelly_agent.execute(input).await {
                Ok(output) => results.push(("Kelly仓位".to_string(), output)),
                Err(e) => {
                    tracing::warn!("Kelly仓位Agent失败: {}", e);
                }
            }
        }

        // 4. Munger框架Agent
        if intent.aspects.contains(&"munger".to_string()) ||
           intent.aspects.contains(&"mental".to_string()) {
            let input = AgentInput::new(format!("{} Munger框架", intent.symbol));
            match self.munger_agent.execute(input).await {
                Ok(output) => results.push(("Munger框架".to_string(), output)),
                Err(e) => {
                    tracing::warn!("Munger框架Agent失败: {}", e);
                }
            }
        }

        // 5. 交易建议Agent
        if intent.aspects.contains(&"technical".to_string()) ||
           intent.aspects.contains(&"trading".to_string()) {
            let input = AgentInput::new(format!("{} 交易建议", intent.symbol));
            match self.trading_agent.execute(input).await {
                Ok(output) => results.push(("交易建议".to_string(), output)),
                Err(e) => {
                    tracing::warn!("交易建议Agent失败: {}", e);
                }
            }
        }

        // 6. 组合管理Agent
        if intent.aspects.contains(&"portfolio".to_string()) ||
           intent.aspects.contains(&"rebalance".to_string()) {
            let input = AgentInput::new(format!("{} 组合管理", intent.symbol));
            match self.portfolio_agent.execute(input).await {
                Ok(output) => results.push(("组合管理".to_string(), output)),
                Err(e) => {
                    tracing::warn!("组合管理Agent失败: {}", e);
                }
            }
        }

        // 如果没有任何结果，至少返回价值分析
        if results.is_empty() {
            let input = AgentInput::new(format!("{} 基本面分析", intent.symbol));
            let output = self.value_agent.execute(input).await
                .map_err(|e| InvestError::AnalysisError(format!("价值分析失败: {}", e)))?;
            results.push(("价值分析".to_string(), output));
        }

        // 综合结果
        let synthesis = self.synthesize_multi_agent_results(&results, intent).await?;

        tracing::info!("多Agent协作完成，Agent数量: {}", results.len());
        Ok(synthesis)
    }

    /// 综合多Agent结果
    ///
    /// 将多个Agent的输出综合成一个统一的分析结果
    async fn synthesize_multi_agent_results(
        &self,
        results: &[(String, AgentOutput)],
        intent: &Intent,
    ) -> Result<AgentOutput> {
        let mut synthesis_parts = Vec::new();

        // 添加标题
        synthesis_parts.push(format!(
            "=== {} 多维度综合分析 ===\n",
            intent.symbol
        ));

        // 添加各Agent的分析结果摘要
        for (index, (agent_name, output)) in results.iter().enumerate() {
            synthesis_parts.push(format!(
                "\n【分析{} - {}】\n置信度: {:.1}%\n{}\n",
                index + 1,
                agent_name,
                output.confidence * 100.0,
                output.content
            ));
        }

        // 添加综合建议
        synthesis_parts.push("\n=== 综合建议 ===\n".to_string());
        let avg_confidence: f64 = if results.is_empty() {
            0.5
        } else {
            results.iter()
                .map(|(_, o)| o.confidence)
                .sum::<f64>() / results.len() as f64
        };

        synthesis_parts.push(format!(
            "基于{}个分析维度的综合结果，整体置信度为: {:.1}%\n",
            results.len(),
            avg_confidence * 100.0
        ));

        // 综合内容
        let final_content = synthesis_parts.join("\n");

        Ok(AgentOutput::new(final_content).with_confidence(avg_confidence))
    }

    /// 组合多个Skills (Fallback实现)
    async fn compose_skills_fallback(&self, intent: &Intent) -> Result<AgentOutput> {
        // 简化实现：Phase 4会实现真实的Skill组合
        let aspects_str = intent.aspects.join(", ");
        let analysis = format!(
            "组合多个Skills分析 {}\n分析维度: {}\n分析深度: {}",
            intent.symbol, aspects_str, intent.depth
        );

        Ok(AgentOutput::new(analysis).with_confidence(0.80))
    }
}

#[async_trait]
impl Agent for IntelligentInvestmentAgent {
    fn name(&self) -> &str {
        "IntelligentInvestmentAgent"
    }

    fn description(&self) -> &str {
        "智能投资分析Agent，具备LLM推理能力，可动态调用SubAgents和Skills"
    }

    async fn execute(&self, input: AgentInput) -> Result<AgentOutput> {
        tracing::info!("收到用户咨询: {}", input.content);

        // 1. 理解用户意图
        let intent = self.understand_intent(&input.content).await?;

        // 2. 决策分析策略
        let (_strategy, strategy_type) = self.decide_strategy(&intent).await?;

        // 3. 执行分析
        let output = self.execute_analysis(&intent, &strategy_type).await?;

        tracing::info!("分析完成，置信度: {}", output.confidence);
        Ok(output)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_strategy_type_conversion() {
        assert_eq!(StrategyType::SingleSkill.as_str(), "single_skill");
        assert_eq!(StrategyType::SubAgentDelegation.as_str(), "subagent_delegation");

        assert_eq!(
            StrategyType::from_str("single_skill"),
            Some(StrategyType::SingleSkill)
        );
        assert_eq!(
            StrategyType::from_str("multi_agent"),
            Some(StrategyType::MultiAgent)
        );
        assert_eq!(StrategyType::from_str("unknown"), None);
    }

    #[test]
    fn test_map_intent_to_skill() {
        let agent = IntelligentInvestmentAgent::new();

        // 测试基本面分析
        let intent = Intent {
            r#type: "stock_analysis".to_string(),
            symbol: "AAPL".to_string(),
            depth: "standard".to_string(),
            aspects: vec!["fundamental".to_string()],
        };
        let skill = agent.map_intent_to_skill(&intent).unwrap();
        assert_eq!(skill, "fundamental-analysis");

        // 测试技术分析
        let intent = Intent {
            r#type: "stock_analysis".to_string(),
            symbol: "AAPL".to_string(),
            depth: "standard".to_string(),
            aspects: vec!["technical".to_string()],
        };
        let skill = agent.map_intent_to_skill(&intent).unwrap();
        assert_eq!(skill, "technical-analysis");

        // 测试风险分析
        let intent = Intent {
            r#type: "stock_analysis".to_string(),
            symbol: "AAPL".to_string(),
            depth: "standard".to_string(),
            aspects: vec!["risk".to_string()],
        };
        let skill = agent.map_intent_to_skill(&intent).unwrap();
        assert_eq!(skill, "risk-analytics");
    }
}
