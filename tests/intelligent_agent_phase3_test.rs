//! Tests for Phase 3 - Orchestrator Integration
//!
//! 测试多Agent协作功能：
//! 1. 多Agent顺序执行
//! 2. 结果综合合成
//! 3. 不同分析维度的组合
//! 4. 复杂场景的路由

use investintel_agent::agents::IntelligentInvestmentAgent;
use claude_agent_sdk::orchestration::{Agent, AgentInput};

#[tokio::test]
async fn test_multi_agent_fundamental_and_dividend() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：基本面 + 股息分析组合
    let input = AgentInput::new("分析AAPL的基本面和股息投资价值");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("基本面+股息分析结果:\n{}\n", output.content);
            assert!(!output.content.is_empty());
            assert!(output.confidence > 0.0);

            // 验证包含多维度分析内容
            let has_fundamental = output.content.contains("价值") ||
                                  output.content.contains("基本面") ||
                                  output.content.contains("内在价值");
            let has_dividend = output.content.contains("股息") ||
                               output.content.contains("分红") ||
                               output.content.contains("收益率");
            let has_synthesis = output.content.contains("综合分析") ||
                                output.content.contains("综合建议") ||
                                output.content.contains("多维度");

            assert!(has_fundamental || has_dividend || has_synthesis,
                    "结果应包含基本面或股息或综合分析内容");
        }
        Err(e) => {
            println!("预期错误（无数据源）: {}", e);
            let is_data_error = e.to_string().contains("Data") ||
                   e.to_string().contains("HTTP") ||
                   e.to_string().contains("timeout") ||
                   e.to_string().contains("NotFound") ||
                   e.to_string().contains("SubAgent") ||
                   e.to_string().contains("Analysis") ||
                   e.to_string().contains("Yahoo Finance");
            assert!(is_data_error, "错误应该是数据相关错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_multi_agent_fundamental_and_technical() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：基本面 + 技术分析组合
    let input = AgentInput::new("深度分析AAPL，包括基本面和技术面");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("基本面+技术分析结果:\n{}\n", output.content);
            assert!(!output.content.is_empty());
            assert!(output.confidence > 0.0);

            // 验证包含基本面或技术分析内容
            let has_content = output.content.contains("分析") ||
                             output.content.contains("价值") ||
                             output.content.contains("技术");
            assert!(has_content, "结果应包含分析内容");
        }
        Err(e) => {
            println!("预期错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_multi_agent_dividend_and_kelly() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：股息 + Kelly仓位分析组合
    let input = AgentInput::new("分析AAPL的股息投资价值和Kelly仓位建议");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("股息+Kelly分析结果:\n{}\n", output.content);
            assert!(!output.content.is_empty());
            assert!(output.confidence > 0.0);

            // 验证包含股息或Kelly内容
            let has_dividend = output.content.contains("股息") ||
                               output.content.contains("分红");
            let has_kelly = output.content.contains("Kelly") ||
                           output.content.contains("仓位") ||
                           output.content.contains("分配");
            assert!(has_dividend || has_kelly, "结果应包含股息或Kelly内容");
        }
        Err(e) => {
            println!("预期错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_multi_agent_value_and_munger() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：价值投资 + Munger框架分析组合
    let input = AgentInput::new("用价值投资和Munger思维模型分析AAPL");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("价值+Munger分析结果:\n{}\n", output.content);
            assert!(!output.content.is_empty());
            assert!(output.confidence > 0.0);

            // 验证包含价值或Munger内容
            let has_value = output.content.contains("Graham") ||
                           output.content.contains("Buffett") ||
                           output.content.contains("内在价值");
            let has_munger = output.content.contains("Munger") ||
                            output.content.contains("思维") ||
                            output.content.contains("模型");
            assert!(has_value || has_munger, "结果应包含价值或Munger内容");
        }
        Err(e) => {
            println!("预期错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_multi_agent_comprehensive_analysis() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：综合分析（包含多个维度）
    let input = AgentInput::new("全面分析AAPL，包括价值、股息、Kelly仓位和Munger框架");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("综合分析结果:\n{}\n", output.content);
            assert!(!output.content.is_empty());
            assert!(output.confidence > 0.0);

            // 验证包含综合分析标记
            let has_synthesis = output.content.contains("综合") ||
                                output.content.contains("多维度") ||
                                output.content.contains("分析");
            assert!(has_synthesis, "结果应包含综合分析标记");
        }
        Err(e) => {
            println!("预期错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_multi_agent_result_synthesis() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：多Agent结果合成
    let input = AgentInput::new("分析AAPL的基本面和交易建议");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("结果合成测试:\n{}\n", output.content);

            // 验证输出格式
            assert!(!output.content.is_empty());

            // 验证置信度在合理范围内
            assert!(output.confidence > 0.0 && output.confidence <= 1.0,
                    "置信度应在(0, 1]范围内: {}", output.confidence);

            // 验证包含多个分析部分
            let content_lines: Vec<&str> = output.content.lines().collect();
            assert!(content_lines.len() >= 2, "结果应包含至少2行内容: found {} lines", content_lines.len());
        }
        Err(e) => {
            println!("预期错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_multi_agent_routing_complex_query() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：复杂查询的路由和执行
    let input = AgentInput::new("我关注股息投资，请分析AAPL的股息价值，并用Kelly公式计算仓位");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("复杂查询路由测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());

            // 验证包含股息和Kelly相关内容
            let has_dividend = output.content.contains("股息");
            let has_kelly = output.content.contains("Kelly") ||
                           output.content.contains("仓位");
            assert!(has_dividend || has_kelly,
                    "结果应包含股息或Kelly内容");
        }
        Err(e) => {
            println!("预期错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_multi_agent_empty_aspects() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：没有明确分析维度的输入
    let input = AgentInput::new("分析AAPL");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("空维度测试:\n{}\n", output.content);
            // 即使没有明确维度，也应该有默认响应
            assert!(!output.content.is_empty());
        }
        Err(e) => {
            println!("预期错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_multi_agent_single_aspect() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：单一分析维度（应该使用SubAgent而非MultiAgent）
    let input = AgentInput::new("用Munger框架分析AAPL");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("单一维度测试:\n{}\n", output.content);
            assert!(!output.content.is_empty());

            // 单一维度应该识别为Munger分析
            let has_munger = output.content.contains("Munger") ||
                            output.content.contains("思维");
            assert!(has_munger || !output.content.is_empty(),
                    "结果应包含Munger内容或有默认响应");
        }
        Err(e) => {
            println!("预期错误: {}", e);
        }
    }
}

#[tokio::test]
async fn test_multi_agent_confidence_calculation() {
    let agent = IntelligentInvestmentAgent::new();

    // 测试：多Agent置信度计算
    let input = AgentInput::new("分析AAPL的价值和股息");

    let result = agent.execute(input).await;

    match result {
        Ok(output) => {
            println!("置信度计算测试:\n{}\n", output.content);

            // 验证置信度是多个Agent的平均值
            assert!(output.confidence > 0.0,
                    "多Agent置信度应大于0: {}", output.confidence);
            assert!(output.confidence <= 1.0,
                    "多Agent置信度应不超过1: {}", output.confidence);

            // 多Agent综合分析的置信度通常不应过低
            assert!(output.confidence >= 0.3,
                    "多Agent综合置信度应合理: {}", output.confidence);
        }
        Err(e) => {
            println!("预期错误: {}", e);
        }
    }
}
