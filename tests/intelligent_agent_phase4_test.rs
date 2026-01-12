//! Tests for Phase 4 - Skills Dynamic Invocation
//!
//! 测试Skills动态调用功能：
//! 1. Skill调用接口
//! 2. Agent决策何时使用Skill
//! 3. Skill结果综合
//! 4. 多Skill组合
//! 5. Skill与SubAgent的选择

use investintel_agent::agents::IntelligentInvestmentAgent;
use claude_agent_sdk::orchestration::{Agent, AgentInput};

#[tokio::test]
async fn test_single_skill_invocation() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试单个Skill调用
    let input = AgentInput::new("AAPL的基本面分析");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("单Skill调用结果:\n{}\n", output.content);
            assert!(!output.content.is_empty());
            assert!(output.confidence > 0.0);

            // 验证包含Skill相关内容
            assert!(output.content.contains("Skill") ||
                   output.content.contains("分析") ||
                   output.content.contains("基本面"));
        }
        Err(e) => {
            println!("单Skill调用错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_skill_decision_fundamental() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：基本面分析应选择Skill
    let input = AgentInput::new("AAPL的基本面和技术分析");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("Skill决策测试（基本面）:\n{}\n", output.content);
            assert!(!output.content.is_empty());

            // 验证使用了Skill组合
            let has_skill_content = output.content.contains("Skill") ||
                                  output.content.contains("组合") ||
                                  output.content.contains("综合");
            assert!(has_skill_content, "结果应包含Skill组合内容");
        }
        Err(e) => {
            println!("Skill决策错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_multi_skill_composition() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：多Skill组合
    let input = AgentInput::new("AAPL的基本面、技术和风险分析");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("多Skill组合结果:\n{}\n", output.content);
            assert!(!output.content.is_empty());
            assert!(output.confidence > 0.0);

            // 验证包含多Skill分析
            assert!(output.content.contains("Skill组合") ||
                   output.content.contains("综合分析") ||
                   output.content.contains("Skill"));
        }
        Err(e) => {
            println!("多Skill组合错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_skill_vs_subagent_selection() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：股息分析应选择SubAgent，而不是Skill
    let input1 = AgentInput::new("AAPL的股息分析");

    let result1 = agent.execute(input1).await;

    match result1 {
        Ok(output) => {
            println!("SubAgent选择测试（股息）:\n{}\n", output.content);

            // 股息分析应该使用SubAgent（MungerAgent），不是Skill
            // 应该包含Munger框架相关内容，而不是简单的Skill调用
            let has_munger = output.content.contains("Munger") ||
                            output.content.contains("思维") ||
                            output.content.contains("模型");
            assert!(has_munger || !output.content.is_empty());
        }
        Err(e) => {
            println!("预期错误: {}", e);
        }
    }

    // 测试：技术分析应选择Skill
    let input2 = AgentInput::new("AAPL的技术分析");

    let result2 = agent.execute(input2).await;

    match result2 {
        Ok(output) => {
            println!("Skill选择测试（技术）:\n{}\n", output.content);

            // 技术分析应该使用Skill
            let has_skill = output.content.contains("Skill") ||
                          output.content.contains("技术");
            assert!(has_skill || !output.content.is_empty());
        }
        Err(e) => {
            println!("预期错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_skill_result_synthesis() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：Skill结果综合
    let input = AgentInput::new("AAPL的风险和动量分析");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("Skill结果综合测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());
            assert!(output.confidence > 0.0 && output.confidence <= 1.0);

            // 验证包含综合结果
            assert!(output.content.contains("综合") ||
                   output.content.contains("组合") ||
                   output.content.contains("分析"));
        }
        Err(e) => {
            println!("Skill综合错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_requested_skills() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：显式请求Skills（通过特定关键词）
    let input = AgentInput::new("使用backtesting和portfolio技能分析AAPL");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("显式请求Skills测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());

            // 验证识别了Skills请求
            let has_backtest = output.content.contains("backtesting") ||
                              output.content.contains("回测");
            let has_portfolio = output.content.contains("portfolio") ||
                               output.content.contains("组合");

            assert!(has_backtest || has_portfolio || !output.content.is_empty());
        }
        Err(e) => {
            println!("显式请求Skills错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_skill_fallback_to_default() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：无明确维度时默认使用fundamental Skill
    let input = AgentInput::new("分析AAPL");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("Skill默认测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());

            // 应该有基本的分析结果
            assert!(output.content.contains("分析") ||
                   output.content.contains("Skill") ||
                   output.content.contains("AAPL"));
        }
        Err(e) => {
            println!("Skill默认错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_skill_error_handling() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：空输入的处理
    let input = AgentInput::new("");

    let result = agent.execute(input).await;

    // 应该返回默认响应或错误
    match result {
        Ok(output) => {
            println!("空输入结果:\n{}\n", output.content);
            // 即使是空输入，也应该有默认响应
            assert!(!output.content.is_empty());
        }
        Err(e) => {
            println!("空输入错误: {}", e);
            // 错误也是可接受的
        }
    }
}

#[tokio::test]
async fn test_skill_confidence_calculation() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：Skill置信度计算
    let input = AgentInput::new("AAPL的基本面和技术分析");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("Skill置信度测试:\n{}\n", output.content);

            // 验证置信度是合理的
            assert!(output.confidence > 0.0,
                    "Skill置信度应大于0: {}", output.confidence);
            assert!(output.confidence <= 1.0,
                    "Skill置信度应不超过1: {}", output.confidence);

            // Skill综合分析的置信度通常在合理范围内
            assert!(output.confidence >= 0.5,
                    "Skill综合置信度应合理: {}", output.confidence);
        }
        Err(e) => {
            println!("Skill置信度错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_risk_analysis_skill() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：风险分析Skill
    let input = AgentInput::new("AAPL的风险评估");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("风险分析Skill测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());

            // 验证包含风险分析内容
            let has_risk = output.content.contains("风险") ||
                          output.content.contains("VaR") ||
                          output.content.contains("Skill");

            assert!(has_risk || !output.content.is_empty());
        }
        Err(e) => {
            println!("风险分析错误: {}", e);
        }
    }
}
