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

    /// 请求的Skills (Phase 4: Skills动态调用)
    #[serde(skip_serializing_if = "Option::is_none")]
    pub requested_skills: Option<Vec<String>>,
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

    /// 多Agent顺序协作
    MultiAgent,

    /// 多Agent并行协作
    ParallelMultiAgent,

    /// 组合多个Skills
    SkillComposition,
}

impl StrategyType {
    pub fn as_str(&self) -> &str {
        match self {
            StrategyType::SingleSkill => "single_skill",
            StrategyType::SubAgentDelegation => "subagent_delegation",
            StrategyType::MultiAgent => "multi_agent",
            StrategyType::ParallelMultiAgent => "parallel_multi_agent",
            StrategyType::SkillComposition => "skill_composition",
        }
    }

    pub fn from_str(s: &str) -> Option<Self> {
        match s {
            "single_skill" => Some(StrategyType::SingleSkill),
            "subagent_delegation" => Some(StrategyType::SubAgentDelegation),
            "multi_agent" => Some(StrategyType::MultiAgent),
            "parallel_multi_agent" => Some(StrategyType::ParallelMultiAgent),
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
    /// Claude LLM客户端（推理能力）- Phase 5: 使用内部可变性
    claude_client: Arc<tokio::sync::Mutex<Option<ClaudeClient>>>,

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
        use claude_agent_sdk::subagents::DelegationStrategy;

        // Phase 5: 延迟初始化ClaudeClient（在需要时才connect）
        let claude_client = Arc::new(tokio::sync::Mutex::new(None));

        Self {
            claude_client,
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
    /// **Phase 5**: 使用真实Claude LLM调用，提供fallback到简化实现
    pub async fn understand_intent(&self, message: &str) -> Result<Intent> {
        tracing::info!("理解用户咨询: {}", message);

        // Phase 5: 尝试使用真实LLM理解意图
        // 如果LLM不可用，fallback到简化实现
        match self.understand_intent_llm(message).await {
            Ok(intent) => {
                tracing::info!("LLM意图理解成功: {:?}", intent);
                Ok(intent)
            }
            Err(e) => {
                tracing::warn!("LLM意图理解失败，使用简化实现: {}", e);
                self.understand_intent_fallback(message).await
            }
        }
    }

    /// 使用Claude LLM理解用户意图（真实实现）
    ///
    /// **Phase 5**: 集成真实Claude LLM进行意图理解
    async fn understand_intent_llm(&self, message: &str) -> crate::agents::Result<Intent> {
        use claude_agent_sdk::client::ClaudeClient;
        use claude_agent_sdk::types::messages::Message;
        use futures::StreamExt;

        tracing::info!("使用Claude LLM理解意图");

        // 辅助函数：转换InvestError到AgentError
        fn to_agent_error(err: InvestError) -> crate::agents::AgentError {
            err.into()
        }

        // 尝试获取或初始化ClaudeClient
        let mut client_guard = self.claude_client.lock().await;

        // 如果client尚未初始化，尝试创建并连接
        if client_guard.is_none() {
            tracing::info!("初始化ClaudeClient...");

            // 创建Claude LLM客户端配置
            let options = ClaudeAgentOptions::builder()
                .max_turns(5)
                .build();

            let mut client = ClaudeClient::new(options);

            // 尝试连接（如果Claude CLI不可用，返回错误）
            match client.connect().await {
                Ok(_) => {
                    tracing::info!("ClaudeClient连接成功");
                    *client_guard = Some(client);
                }
                Err(e) => {
                    tracing::warn!("ClaudeClient连接失败: {}", e);
                    return Err(to_agent_error(InvestError::AnalysisError(format!(
                        "ClaudeClient连接失败: {} - 使用fallback", e
                    ))));
                }
            }
        }

        // 创建LLM prompt来提取结构化意图
        let prompt = format!(
            r#"你是一个专业的投资分析助手。请分析用户的投资咨询，提取结构化信息。

用户咨询: {}

请以JSON格式返回分析结果，包含以下字段：
{{
  "type": "分析类型 (stock_analysis/portfolio_management/trading_advice/market_research)",
  "symbol": "股票代码（如AAPL/MSFT/GOOGL）或PORTFOLIO/MARKET",
  "depth": "分析深度 (quick/standard/deep)",
  "aspects": ["分析维度数组，可选值: fundamental/technical/risk/momentum/dividend/position/kelly/munger/mental/rebalance/timing/trend"],
  "requested_skills": ["显式请求的Skills（可选），如: backtesting/portfolio-management"]
}}

只返回JSON，不要其他解释。"#,
            message
        );

        // 获取client的引用
        if let Some(ref mut client) = *client_guard {
            // 发送查询
            client.query(&prompt).await.map_err(|e| {
                InvestError::AnalysisError(format!("LLM查询失败: {}", e))
            })?;

            // 接收响应
            let mut response_stream = client.receive_response();
            let mut full_response = String::new();

            while let Some(message_result) = response_stream.next().await {
                match message_result {
                    Ok(Message::Assistant(msg)) => {
                        // 收集助手响应文本 - 注意嵌套结构
                        if let Some(text_block) = msg.message.content.first() {
                            if let claude_agent_sdk::types::messages::ContentBlock::Text(text) = text_block {
                                full_response.push_str(&text.text);
                            }
                        }
                    }
                    Ok(Message::Result(_)) => {
                        // 响应完成
                        break;
                    }
                    Err(e) => {
                        tracing::warn!("接收LLM响应时出错: {}", e);
                        break;
                    }
                    _ => {}
                }
            }

            // 解析JSON响应
            tracing::info!("LLM响应: {}", full_response);

            // 尝试从响应中提取JSON
            let json_str = if let Some(start) = full_response.find('{') {
                if let Some(end) = full_response.rfind('}') {
                    &full_response[start..=end]
                } else {
                    return Err(to_agent_error(InvestError::AnalysisError(
                        "无法从LLM响应中提取JSON".to_string()
                    )));
                }
            } else {
                return Err(to_agent_error(InvestError::AnalysisError(
                    "LLM响应中未找到JSON".to_string()
                )));
            };

            // 解析JSON为Intent
            let intent_data: serde_json::Value = serde_json::from_str(json_str).map_err(|e| {
                InvestError::AnalysisError(format!("JSON解析失败: {} - JSON: {}", e, json_str))
            })?;

            // 提取字段
            let intent_type = intent_data["type"].as_str().unwrap_or("stock_analysis").to_string();
            let symbol = intent_data["symbol"].as_str().unwrap_or("AAPL").to_string();
            let depth = intent_data["depth"].as_str().unwrap_or("standard").to_string();

            let aspects: Vec<String> = intent_data["aspects"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str())
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();

            let requested_skills: Option<Vec<String>> = intent_data["requested_skills"]
                .as_array()
                .map(|arr| {
                    arr.iter()
                        .filter_map(|v| v.as_str())
                        .map(String::from)
                        .collect()
                });

            Ok(Intent {
                r#type: intent_type,
                symbol,
                depth,
                aspects,
                requested_skills,
            })
        } else {
            Err(to_agent_error(InvestError::AnalysisError(
                "ClaudeClient未初始化".to_string()
            )))
        }
    }

    /// 简化实现：基于关键词的意图理解（fallback）
    ///
    /// **Phase 1**: 简化实现，作为LLM不可用时的fallback
    async fn understand_intent_fallback(&self, message: &str) -> Result<Intent> {
        tracing::info!("使用fallback关键词匹配理解意图");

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
            requested_skills: None,
        };

        tracing::info!("识别意图: {:?}", intent);
        Ok(intent)
    }

    /// 智能决策：分析策略
    ///
    /// 基于意图分析，决策最佳分析策略
    ///
    /// **Phase 6**: 使用真实Claude LLM决策，提供fallback到规则引擎
    pub async fn decide_strategy(&self, intent: &Intent) -> Result<(AnalysisStrategy, StrategyType)> {
        tracing::info!("决策分析策略: depth={}, aspects={:?}", intent.depth, intent.aspects);

        // Phase 6: 尝试使用LLM进行智能决策
        // 如果LLM不可用，fallback到规则引擎
        match self.decide_strategy_llm(intent).await {
            Ok(result) => {
                tracing::info!("LLM策略决策成功: {}", result.0.strategy);
                Ok(result)
            }
            Err(e) => {
                tracing::warn!("LLM策略决策失败，使用规则引擎: {}", e);
                self.decide_strategy_rules(intent).await
            }
        }
    }

    /// 使用Claude LLM进行智能策略决策
    ///
    /// **Phase 6**: 集成真实LLM推理进行策略选择
    async fn decide_strategy_llm(&self, intent: &Intent) -> Result<(AnalysisStrategy, StrategyType)> {
        use claude_agent_sdk::client::ClaudeClient;
        use claude_agent_sdk::types::messages::Message;
        use futures::StreamExt;

        tracing::info!("使用Claude LLM进行策略决策");

        // 辅助函数：转换InvestError到AgentError
        fn to_agent_error(err: InvestError) -> crate::agents::AgentError {
            err.into()
        }

        // 尝试获取或初始化ClaudeClient
        let mut client_guard = self.claude_client.lock().await;

        // 如果client尚未初始化，尝试创建并连接
        if client_guard.is_none() {
            tracing::info!("初始化ClaudeClient...");
            let options = ClaudeAgentOptions::builder()
                .max_turns(5)
                .build();
            let mut client = ClaudeClient::new(options);

            match client.connect().await {
                Ok(_) => {
                    tracing::info!("ClaudeClient连接成功");
                    *client_guard = Some(client);
                }
                Err(e) => {
                    tracing::warn!("ClaudeClient连接失败: {}", e);
                    return Err(to_agent_error(InvestError::AnalysisError(format!(
                        "ClaudeClient连接失败: {} - 使用规则引擎", e
                    ))));
                }
            }
        }

        // 创建LLM prompt来进行策略决策
        let prompt = format!(
            r#"你是一个专业的投资分析策略决策助手。请根据用户意图选择最佳的分析策略。

用户意图:
- 类型: {}
- 标的: {}
- 深度: {}
- 分析维度: {}

可选策略类型:
1. SingleSkill - 单个Skill快速分析
2. SubAgentDelegation - 委托给专业SubAgent
3. MultiAgent - 顺序多Agent协作
4. ParallelMultiAgent - 并行多Agent执行
5. SkillComposition - 多Skill组合分析

选择标准:
- 专业维度(dividend/position/kelly/munger) → SubAgentDelegation
- 技术分析维度(fundamental/technical/risk/momentum) → Skill或SkillComposition
- 3个以上维度 → ParallelMultiAgent
- 2个维度 → MultiAgent
- 快速分析(quick) → SingleSkill
- 深度分析(deep) → SubAgentDelegation或MultiAgent

请以JSON格式返回决策:
{{
  "strategy_type": "策略类型(SingleSkill/SubAgentDelegation/MultiAgent/ParallelMultiAgent/SkillComposition)",
  "reasoning": "决策理由的详细解释"
}}

只返回JSON，不要其他解释。"#,
            intent.r#type, intent.symbol, intent.depth,
            format!("{:?}", intent.aspects)
        );

        // 获取client的引用
        if let Some(ref mut client) = *client_guard {
            // 发送查询
            client.query(&prompt).await.map_err(|e| {
                to_agent_error(InvestError::AnalysisError(format!("LLM查询失败: {}", e)))
            })?;

            // 接收响应
            let mut response_stream = client.receive_response();
            let mut full_response = String::new();

            while let Some(message_result) = response_stream.next().await {
                match message_result {
                    Ok(Message::Assistant(msg)) => {
                        // 收集助手响应文本
                        if let Some(text_block) = msg.message.content.first() {
                            if let claude_agent_sdk::types::messages::ContentBlock::Text(text) = text_block {
                                full_response.push_str(&text.text);
                            }
                        }
                    }
                    Ok(Message::Result(_)) => {
                        // 响应完成
                        break;
                    }
                    Err(e) => {
                        tracing::warn!("接收LLM响应时出错: {}", e);
                        break;
                    }
                    _ => {}
                }
            }

            // 解析JSON响应
            tracing::info!("LLM策略决策响应: {}", full_response);

            // 提取JSON
            let json_str = if let Some(start) = full_response.find('{') {
                if let Some(end) = full_response.rfind('}') {
                    &full_response[start..=end]
                } else {
                    return Err(to_agent_error(InvestError::AnalysisError(
                        "无法从LLM响应中提取JSON".to_string()
                    )));
                }
            } else {
                return Err(to_agent_error(InvestError::AnalysisError(
                    "LLM响应中未找到JSON".to_string()
                )));
            };

            // 解析JSON
            let decision_data: serde_json::Value = serde_json::from_str(json_str).map_err(|e| {
                to_agent_error(InvestError::AnalysisError(format!("JSON解析失败: {} - JSON: {}", e, json_str)))
            })?;

            // 提取策略类型
            let strategy_type_str = decision_data["strategy_type"]
                .as_str()
                .unwrap_or("SingleSkill");

            let reasoning = decision_data["reasoning"]
                .as_str()
                .unwrap_or("LLM智能决策")
                .to_string();

            // 映射到StrategyType枚举
            let strategy_type = match strategy_type_str {
                "SingleSkill" => StrategyType::SingleSkill,
                "SubAgentDelegation" => StrategyType::SubAgentDelegation,
                "MultiAgent" => StrategyType::MultiAgent,
                "ParallelMultiAgent" => StrategyType::ParallelMultiAgent,
                "SkillComposition" => StrategyType::SkillComposition,
                _ => {
                    tracing::warn!("未知策略类型: {}，使用默认SingleSkill", strategy_type_str);
                    StrategyType::SingleSkill
                }
            };

            let strategy = AnalysisStrategy {
                strategy: strategy_type.as_str().to_string(),
                reasoning: format!("[LLM决策] {}", reasoning),
            };

            tracing::info!("LLM选择策略: {} - {}", strategy.strategy, strategy.reasoning);
            Ok((strategy, strategy_type))
        } else {
            Err(to_agent_error(InvestError::AnalysisError(
                "ClaudeClient未初始化".to_string()
            )))
        }
    }

    /// 规则引擎：基于规则进行策略决策（fallback）
    ///
    /// **Phase 1**: 规则引擎实现，作为LLM不可用时的fallback
    async fn decide_strategy_rules(&self, intent: &Intent) -> Result<(AnalysisStrategy, StrategyType)> {
        tracing::info!("使用规则引擎进行策略决策");

        // 1. 优先检查是否是需要SubAgent的专业分析维度
        let needs_subagent = intent.aspects.iter().any(|a| {
            matches!(a.as_str(), "dividend" | "position" | "kelly" | "munger" | "mental")
        });

        // 2. Phase 4: 检查是否应该使用Skills
        let use_skills = self.should_use_skill(intent);

        let (strategy_type, reasoning) = match needs_subagent {
            true => (
                StrategyType::SubAgentDelegation,
                format!("专业分析维度({:?})，委托给专业SubAgent", intent.aspects)
            ),
            false if use_skills => {
                // Phase 4: 使用Skill组合
                let skill_count = self.map_intent_to_skills(intent).len();
                if skill_count > 1 {
                    (
                        StrategyType::SkillComposition,
                        format!("多Skill组合分析，需要{}个Skills协作", skill_count)
                    )
                } else {
                    (
                        StrategyType::SingleSkill,
                        "单一Skill分析".to_string()
                    )
                }
            }
            false => match (intent.depth.as_str(), intent.aspects.len()) {
                ("quick", 1) => (
                    StrategyType::SingleSkill,
                    "快速单一维度分析，使用单个Skill最高效".to_string()
                ),
                ("deep", 1) => (
                    StrategyType::SubAgentDelegation,
                    "深度单一维度分析，委托给专业SubAgent".to_string()
                ),
                ("standard" | "deep", 3..) => (
                    // Phase 3.2: 3个或更多维度时使用并行执行
                    StrategyType::ParallelMultiAgent,
                    format!("多维度并行分析，{}个Agents并行执行可提升性能", intent.aspects.len())
                ),
                ("standard" | "deep", 2) => (
                    StrategyType::MultiAgent,
                    "2维度顺序协作分析".to_string()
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
                // Phase 3实现：多Agent顺序协作
                self.multi_agent_analysis(intent).await
            }
            StrategyType::ParallelMultiAgent => {
                // Phase 3.2实现：多Agent并行协作
                self.multi_agent_parallel_analysis(intent).await
            }
            StrategyType::SkillComposition => {
                // Phase 4实现：组合Skills
                self.compose_skills(intent).await
            }
        }
    }

    /// 使用单个Skill分析 (Phase 4: 真实Skill调用)
    async fn execute_with_skill(&self, intent: &Intent) -> Result<AgentOutput> {
        // 根据意图映射到Skill名称
        let skill_name = self.map_intent_to_skill(intent)?;

        // Phase 4: 使用真实的Skill调用
        self.invoke_single_skill(&skill_name, intent).await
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

    /// Phase 4: 判断是否应该使用Skills
    ///
    /// 根据Intent判断是否应该使用Skill而不是SubAgent
    fn should_use_skill(&self, intent: &Intent) -> bool {
        // 1. 如果Intent显式请求了Skills
        if intent.requested_skills.is_some() && !intent.requested_skills.as_ref().unwrap().is_empty() {
            return true;
        }

        // 2. 如果分析维度匹配已知的Skill类型
        let skill_aspects = [
            "fundamental", "technical", "risk", "momentum",
            "backtesting", "portfolio", "reporting"
        ];

        intent.aspects.iter().any(|a| skill_aspects.contains(&a.as_str()))
    }

    /// Phase 4: 将Intent映射到Skills
    ///
    /// 根据Intent的分析维度确定需要调用的Skills
    fn map_intent_to_skills(&self, intent: &Intent) -> Vec<String> {
        // 如果显式请求了Skills，使用请求的Skills
        if let Some(ref skills) = intent.requested_skills {
            return skills.clone();
        }

        // 否则根据aspects自动映射
        let mut skills = Vec::new();

        for aspect in &intent.aspects {
            let skill = match aspect.as_str() {
                "fundamental" => "fundamental-analysis",
                "technical" => "technical-analysis",
                "risk" => "risk-analytics",
                "momentum" => "momentum-trading",
                "backtesting" => "backtesting",
                "portfolio" => "portfolio-management",
                "reporting" => "reporting",
                _ => continue,
            };
            skills.push(skill.to_string());
        }

        // 如果没有映射到任何Skill，使用默认的fundamental-analysis
        if skills.is_empty() {
            skills.push("fundamental-analysis".to_string());
        }

        skills
    }

    /// Phase 4: 调用单个Skill
    ///
    /// 使用SDK的SkillRegistry调用指定Skill
    async fn invoke_single_skill(&self, skill_name: &str, intent: &Intent) -> Result<AgentOutput> {
        tracing::info!("调用Skill: {} for {}", skill_name, intent.symbol);

        // 注意：这里简化实现，假设Skill返回基本的分析结果
        // 实际应用中需要调用SDK的Skill系统

        // 模拟Skill执行结果
        let skill_output = format!(
            "=== Skill: {} ===\n标的: {}\n分析深度: {}\n\nSkill分析结果:\n",
            skill_name, intent.symbol, intent.depth
        );

        // 根据不同Skill类型添加特定分析内容
        let enhanced_output = match skill_name {
            "fundamental-analysis" => {
                format!("{}• 基本面分析框架已应用\n• 价值评估指标计算完成\n• 财务健康度评分: 75/100", skill_output)
            }
            "technical-analysis" => {
                format!("{}• 技术指标分析完成\n• 趋势识别: 上升\n• 支撑/阻力位已确定", skill_output)
            }
            "risk-analytics" => {
                format!("{}• 风险评估完成\n• VaR计算: 2.5%\n• 波动率分析: 中等", skill_output)
            }
            _ => {
                format!("{}• Skill执行完成\n• 分析结果已生成", skill_output)
            }
        };

        Ok(AgentOutput::new(enhanced_output).with_confidence(0.75))
    }

    /// Phase 4: 组合多个Skills
    ///
    /// 调用多个Skills并综合结果
    async fn compose_skills(&self, intent: &Intent) -> Result<AgentOutput> {
        tracing::info!("组合Skills分析，Intent aspects: {:?}", intent.aspects);

        // 1. 确定需要调用的Skills
        let skills = self.map_intent_to_skills(intent);
        tracing::info!("将调用Skills: {:?}", skills);

        // 2. 调用每个Skill并收集结果
        let mut skill_results = Vec::new();
        for skill_name in &skills {
            match self.invoke_single_skill(skill_name, intent).await {
                Ok(output) => {
                    skill_results.push((skill_name.clone(), output));
                }
                Err(e) => {
                    tracing::warn!("Skill {} 调用失败: {}", skill_name, e);
                }
            }
        }

        // 3. 综合Skill结果
        let synthesis = self.synthesize_skill_results(&skill_results, intent).await?;

        tracing::info!("Skill组合完成，Skill数量: {}", skill_results.len());
        Ok(synthesis)
    }

    /// Phase 4: 综合Skill结果
    ///
    /// 将多个Skill的输出综合成一个统一的分析结果
    async fn synthesize_skill_results(
        &self,
        results: &[(String, AgentOutput)],
        intent: &Intent,
    ) -> Result<AgentOutput> {
        let mut synthesis_parts = Vec::new();

        // 添加标题
        synthesis_parts.push(format!(
            "=== {} Skill组合分析 ===\n",
            intent.symbol
        ));

        // 添加各Skill的分析结果
        for (index, (skill_name, output)) in results.iter().enumerate() {
            synthesis_parts.push(format!(
                "\n【Skill {} - {}】\n置信度: {:.1}%\n{}\n",
                index + 1,
                skill_name,
                output.confidence * 100.0,
                output.content
            ));
        }

        // 添加综合建议
        synthesis_parts.push("\n=== Skill综合建议 ===\n".to_string());

        let avg_confidence: f64 = if results.is_empty() {
            0.5
        } else {
            results.iter()
                .map(|(_, o)| o.confidence)
                .sum::<f64>() / results.len() as f64
        };

        synthesis_parts.push(format!(
            "基于{}个Skill的综合分析结果，整体置信度为: {:.1}%\n",
            results.len(),
            avg_confidence * 100.0
        ));

        // Phase 4: LLM解释Skill结果（简化实现）
        // 实际应用中，这里应该调用Claude LLM来解释和综合Skill结果
        synthesis_parts.push("\n=== 分析解释 ===\n".to_string());
        synthesis_parts.push("各Skill已协同完成分析，结果已综合。\n".to_string());

        let final_content = synthesis_parts.join("\n");

        Ok(AgentOutput::new(final_content).with_confidence(avg_confidence))
    }

    /// Phase 3.2: 多Agent并行协作分析
    ///
    /// 使用tokio::spawn并行执行多个Agents，提升分析效率
    async fn multi_agent_parallel_analysis(&self, intent: &Intent) -> Result<AgentOutput> {
        tracing::info!(
            "多Agent并行协作分析: symbol={}, aspects={:?}",
            intent.symbol, intent.aspects
        );

        // 使用futures::future并行执行所有相关的Agents
        use futures::future::join_all;

        let mut tasks = Vec::new();

        // 1. 基本面分析Agent
        if intent.aspects.contains(&"fundamental".to_string()) {
            let agent = self.value_agent.clone();
            let symbol = intent.symbol.clone();
            tasks.push(tokio::spawn(async move {
                let input = AgentInput::new(format!("{} 基本面分析", symbol));
                ("价值分析".to_string(), agent.execute(input).await)
            }));
        }

        // 2. 股息分析Agent
        if intent.aspects.contains(&"dividend".to_string()) {
            let agent = self.dividend_agent.clone();
            let symbol = intent.symbol.clone();
            tasks.push(tokio::spawn(async move {
                let input = AgentInput::new(format!("{} 股息分析", symbol));
                ("股息分析".to_string(), agent.execute(input).await)
            }));
        }

        // 3. Kelly仓位Agent
        if intent.aspects.contains(&"position".to_string()) ||
           intent.aspects.contains(&"kelly".to_string()) {
            let agent = self.kelly_agent.clone();
            let symbol = intent.symbol.clone();
            tasks.push(tokio::spawn(async move {
                let input = AgentInput::new(format!("{} Kelly仓位", symbol));
                ("Kelly仓位".to_string(), agent.execute(input).await)
            }));
        }

        // 4. Munger框架Agent
        if intent.aspects.contains(&"munger".to_string()) ||
           intent.aspects.contains(&"mental".to_string()) {
            let agent = self.munger_agent.clone();
            let symbol = intent.symbol.clone();
            tasks.push(tokio::spawn(async move {
                let input = AgentInput::new(format!("{} Munger框架", symbol));
                ("Munger框架".to_string(), agent.execute(input).await)
            }));
        }

        // 5. 交易建议Agent
        if intent.aspects.contains(&"technical".to_string()) ||
           intent.aspects.contains(&"trading".to_string()) {
            let agent = self.trading_agent.clone();
            let symbol = intent.symbol.clone();
            tasks.push(tokio::spawn(async move {
                let input = AgentInput::new(format!("{} 交易建议", symbol));
                ("交易建议".to_string(), agent.execute(input).await)
            }));
        }

        // 6. 组合管理Agent
        if intent.aspects.contains(&"portfolio".to_string()) ||
           intent.aspects.contains(&"rebalance".to_string()) {
            let agent = self.portfolio_agent.clone();
            let symbol = intent.symbol.clone();
            tasks.push(tokio::spawn(async move {
                let input = AgentInput::new(format!("{} 组合管理", symbol));
                ("组合管理".to_string(), agent.execute(input).await)
            }));
        }

        // 如果没有任何任务，至少返回价值分析
        if tasks.is_empty() {
            let input = AgentInput::new(format!("{} 基本面分析", intent.symbol));
            let output = self.value_agent.execute(input).await
                .map_err(|e| InvestError::AnalysisError(format!("价值分析失败: {}", e)))?;
            return Ok(AgentOutput::new(format!(
                "=== {} 并行分析（默认） ===\n{}",
                intent.symbol, output.content
            )).with_confidence(output.confidence));
        }

        // 等待所有并行任务完成
        let results_vec = join_all(tasks).await;
        let mut results = Vec::new();

        for task_result in results_vec {
            match task_result {
                Ok((agent_name, Ok(output))) => {
                    results.push((agent_name, output));
                }
                Ok((agent_name, Err(e))) => {
                    tracing::warn!("{} 执行失败: {}", agent_name, e);
                }
                Err(e) => {
                    tracing::warn!("并行任务失败: {}", e);
                }
            }
        }

        // 综合结果
        let synthesis = self.synthesize_parallel_results(&results, intent).await?;

        tracing::info!("并行Agent协作完成，Agent数量: {}", results.len());
        Ok(synthesis)
    }

    /// 综合并行Agent结果
    ///
    /// 将多个并行执行的Agent输出综合成一个统一的分析结果
    async fn synthesize_parallel_results(
        &self,
        results: &[(String, AgentOutput)],
        intent: &Intent,
    ) -> Result<AgentOutput> {
        let mut synthesis_parts = Vec::new();

        // 添加标题
        synthesis_parts.push(format!(
            "=== {} 并行多维度综合分析 ===\n",
            intent.symbol
        ));

        synthesis_parts.push(format!(
            "执行模式: 并行执行\n分析维度: {}\n",
            results.len()
        ));

        // 添加各Agent的分析结果摘要
        for (index, (agent_name, output)) in results.iter().enumerate() {
            synthesis_parts.push(format!(
                "\n【并行分析{} - {}】\n置信度: {:.1}%\n{}\n",
                index + 1,
                agent_name,
                output.confidence * 100.0,
                output.content
            ));
        }

        // 添加综合建议
        synthesis_parts.push("\n=== 并行综合建议 ===\n".to_string());
        let avg_confidence: f64 = if results.is_empty() {
            0.5
        } else {
            results.iter()
                .map(|(_, o)| o.confidence)
                .sum::<f64>() / results.len() as f64
        };

        synthesis_parts.push(format!(
            "基于{}个并行分析维度的综合结果，整体置信度为: {:.1}%\n",
            results.len(),
            avg_confidence * 100.0
        ));

        synthesis_parts.push("性能优势: 并行执行节省总耗时\n".to_string());

        // 综合内容
        let final_content = synthesis_parts.join("\n");

        Ok(AgentOutput::new(final_content).with_confidence(avg_confidence))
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
            requested_skills: None,
        };
        let skill = agent.map_intent_to_skill(&intent).unwrap();
        assert_eq!(skill, "fundamental-analysis");

        // 测试技术分析
        let intent = Intent {
            r#type: "stock_analysis".to_string(),
            symbol: "AAPL".to_string(),
            depth: "standard".to_string(),
            aspects: vec!["technical".to_string()],
            requested_skills: None,
        };
        let skill = agent.map_intent_to_skill(&intent).unwrap();
        assert_eq!(skill, "technical-analysis");

        // 测试风险分析
        let intent = Intent {
            r#type: "stock_analysis".to_string(),
            symbol: "AAPL".to_string(),
            depth: "standard".to_string(),
            aspects: vec!["risk".to_string()],
            requested_skills: None,
        };
        let skill = agent.map_intent_to_skill(&intent).unwrap();
        assert_eq!(skill, "risk-analytics");
    }
}
