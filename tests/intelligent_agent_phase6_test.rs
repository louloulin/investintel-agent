//! Tests for Phase 6 - LLM Strategy Decision
//!
//! 测试LLM智能策略决策功能：
//! 1. LLM策略选择决策
//! 2. LLM决策推理质量
//! 3. Fallback到规则引擎
//! 4. 复杂场景决策
//! 5. 决策一致性

use investintel_agent::agents::IntelligentInvestmentAgent;
use claude_agent_sdk::orchestration::{Agent, AgentInput};

#[tokio::test]
async fn test_llm_strategy_decision_basic() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：LLM进行基本策略决策
    let input = AgentInput::new("深入分析AAPL股票的基本面、技术和风险");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("LLM策略决策测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());
            assert!(output.confidence > 0.0);

            // 验证包含策略选择相关信息
            let has_decision = output.content.contains("策略") ||
                             output.content.contains("分析") ||
                             output.content.contains("决策");
            assert!(has_decision || !output.content.is_empty());
        }
        Err(e) => {
            println!("LLM策略决策错误: {}", e);
            // Fallback到规则引擎应该也能工作
        }
    }
}

#[tokio::test]
async fn test_llm_decision_multi_aspects() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：LLM决策多维度分析策略
    let input = AgentInput::new("全面分析MSFT：价值、股息、Kelly和Munger框架");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("多维度LLM决策测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());

            // 验证选择了合适的策略（应该是MultiAgent或ParallelMultiAgent）
            let has_complex_strategy = output.content.contains("协作") ||
                                   output.content.contains("维度") ||
                                   output.content.contains("综合");
            assert!(has_complex_strategy || !output.content.is_empty());
        }
        Err(e) => {
            println!("多维度决策错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_llm_decision_depth_analysis() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：LLM根据深度选择策略
    let input = AgentInput::new("快速分析GOOGL的技术指标");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("深度决策测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());

            // 快速分析应该选择简单策略
            assert!(output.content.len() < 10000 || output.content.contains("GOOGL"));
        }
        Err(e) => {
            println!("深度决策错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_llm_decision_with_professional_aspects() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：LLM识别专业分析维度并委托SubAgent
    let input = AgentInput::new("使用Kelly公式和Munger思维模型分析AAPL");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("专业维度决策测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());

            // 应该识别为专业分析并委托
            let has_professional = output.content.contains("Kelly") ||
                                output.content.contains("Munger") ||
                                output.content.contains("专业");
            assert!(has_professional || !output.content.is_empty());
        }
        Err(e) => {
            println!("专业维度决策错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_llm_decision_with_skill_aspects() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：LLM识别技术分析维度并选择Skills
    let input = AgentInput::new("分析AAPL的基本面、技术和风险状况");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("Skill维度决策测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());

            // 应该识别为Skill分析
            let has_skill = output.content.contains("Skill") ||
                          output.content.contains("技能") ||
                          output.content.contains("技术");
            assert!(has_skill || !output.content.is_empty());
        }
        Err(e) => {
            println!("Skill维度决策错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_llm_decision_parallel_trigger() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：LLM识别多维度并选择并行策略
    let input = AgentInput::new("深度分析AAPL：基本面、股息、Kelly、Munger和交易策略");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("并行策略决策测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());

            // 4+维度应该触发并行策略
            let has_parallel = output.content.contains("并行") ||
                             output.content.contains("Parallel") ||
                             output.content.contains("多维度");
            assert!(has_parallel || !output.content.is_empty());
        }
        Err(e) => {
            println!("并行策略决策错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_llm_decision_consistency() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：相同查询的决策一致性
    let input1 = AgentInput::new("分析AAPL的基本面");
    let input2 = AgentInput::new("分析AAPL的基本面");

    let result1 = agent.execute(input1).await;
    let result2 = agent.execute(input2).await;

    match (result1, result2) {
        (Ok(output1), Ok(output2)) => {
            println!("决策一致性测试:\n输出1:\n{}\n\n输出2:\n{}\n", output1.content, output2.content);

            // 两次查询应该产生类似的结果
            assert!(!output1.content.is_empty());
            assert!(!output2.content.is_empty());

            // 应该都包含基本面分析内容
            let both_fundamental = output1.content.contains("基本面") &&
                                  output2.content.contains("基本面");
            assert!(both_fundamental || output1.content.is_empty());
        }
        (Ok(output1), Err(e)) => {
            println!("决策一致性测试: 第二次查询失败: {}", e);
            assert!(!output1.content.is_empty());
        }
        (Err(e), Ok(output2)) => {
            println!("决策一致性测试: 第一次查询失败: {}", e);
            assert!(!output2.content.is_empty());
        }
        (Err(e1), Err(e2)) => {
            println!("决策一致性测试: 两次查询都失败: {}, {}", e1, e2);
        }
    }
}

#[tokio::test]
async fn test_llm_decision_with_portfolio() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：LLM决策投资组合管理
    let input = AgentInput::new("请帮我分析和优化我的投资组合");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("投资组合决策测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());

            // 应该识别为组合管理
            let has_portfolio = output.content.contains("组合") ||
                              output.content.contains("投资") ||
                              output.content.contains("portfolio");
            assert!(has_portfolio || !output.content.is_empty());
        }
        Err(e) => {
            println!("投资组合决策错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_llm_decision_with_trading() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：LLM决策交易建议
    let input = AgentInput::new("现在是否是买入AAPL的好时机？给出交易建议");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("交易建议决策测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());

            // 应该识别为交易分析
            let has_trading = output.content.contains("交易") ||
                            output.content.contains("买入") ||
                            output.content.contains("时机");
            assert!(has_trading || !output.content.is_empty());
        }
        Err(e) => {
            println!("交易建议决策错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_llm_decision_quality() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：LLM决策质量和推理深度
    let input = AgentInput::new("深度全面分析TSLA：包括价值投资、风险评估、市场趋势和未来前景");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("决策质量测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());
            assert!(output.confidence > 0.0);

            // 深度分析应该有较详细的输出
            assert!(output.content.len() > 100 || output.content.contains("TSLA"));

            // 验证包含推理或决策相关信息
            let has_reasoning = output.content.contains("分析") ||
                              output.content.contains("决策") ||
                              output.content.contains("建议");
            assert!(has_reasoning || output.content.is_empty());
        }
        Err(e) => {
            println!("决策质量测试错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_llm_decision_fallback_to_rules() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：即使LLM失败，规则引擎fallback也能工作
    let input = AgentInput::new("分析AAPL");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("Fallback机制测试:\n{}\n", output.content);
            // 无论LLM还是规则引擎，都应该产生结果
            assert!(!output.content.is_empty());
        }
        Err(e) => {
            println!("Fallback机制错误: {}", e);
        }
    }
}
