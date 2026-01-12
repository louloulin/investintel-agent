# Plan9: Skills-First 智能投资助手架构转型方案

**版本**: 9.3 (Skills-Based Architecture)
**日期**: 2026-01-12
**状态**: 🎯 **架构设计阶段**
**核心理念**: 充分复用Claude Agent SDK,构建类似Claude Code的Skills-first智能投资助手

---

## 📋 执行摘要

基于Claude Agent SDK的Skills架构,将InvestIntel Agent从硬编码Agent系统转型为**Skills-first**的智能投资助手,实现类似Claude Code的模块化、可扩展架构。

### 核心洞察

参考Claude Code和Agent Skills的架构设计:
- **Claude Code的Skills架构**: Skills作为领域知识载体,Claude通过bash读取文件系统,按需加载
- **三层渐进式加载**: Metadata → Instructions → Resources,最小化上下文占用
- **Agent作为协调器**: Agent理解意图,动态加载和组合Skills
- **文件系统即知识库**: Skills目录结构组织领域知识,支持无限扩展

### 当前架构分析

```
现状: 硬编码Agent + 静态Skills
┌─────────────────────────────────────────┐
│  用户请求                                │
├─────────────────────────────────────────┤
│  InvestmentAssistant (协调Agent)        │
│  ├─ ValueInvestmentAgent (硬编码)        │
│  ├─ PortfolioManagerAgent (硬编码)       │
│  └─ TradingAdvisorAgent (硬编码)         │
├─────────────────────────────────────────┤
│  现有Skills (25个,主要用于指令)          │
│  ├─ fundamental-analysis/SKILL.md        │
│  ├─ technical-analysis/SKILL.md          │
│  └─ ...                                  │
├─────────────────────────────────────────┤
│  数据层 (Yahoo, AlphaVantage)            │
└─────────────────────────────────────────┘

问题:
❌ Agent逻辑硬编码,不易扩展
❌ Skills与Agent分离,未充分利用渐进式加载
❌ 新增能力需修改代码,违反开闭原则
❌ 无法动态组合Skills应对复杂场景
```

### 目标架构设计

```
目标: Skills-first + Agent协调
┌─────────────────────────────────────────┐
│  用户请求                                │
├─────────────────────────────────────────┤
│  InvestmentOrchestratorAgent (轻量级)    │
│  - 理解用户意图                          │
│  - 动态加载相关Skills                    │
│  - 协调Skills执行                        │
│  - 综合结果                              │
├─────────────────────────────────────────┤
│  Skills (领域知识 + 工作流 + 资源)        │
│  ├─ fundamental-analysis/                │
│  │  ├─ SKILL.md (Level 1: Metadata)      │
│  │  ├─ WORKFLOWS.md (Level 2: 指令)      │
│  │  ├─ REFERENCE.md (Level 3: 参考)      │
│  │  └─ scripts/ (Level 3: 工具脚本)      │
│  ├─ value-investment/                   │
│  ├─ portfolio-management/                │
│  └─ ... (可动态扩展)                     │
├─────────────────────────────────────────┤
│  数据层 + 工具层 (复用现有)              │
└─────────────────────────────────────────┘

优势:
✅ Skills驱动,易于扩展
✅ 渐进式加载,最小化上下文
✅ Agent轻量化,只负责协调
✅ 动态组合,应对复杂场景
✅ 充分复用Claude Agent SDK
```

---

## 🎯 架构设计原则

### 1. Skills-First原则

**定义**: Skills是领域知识的唯一来源,Agent只负责协调和执行

**实现**:
```rust
// ❌ 旧架构: Agent包含硬编码逻辑
pub struct ValueInvestmentAgent {
    // 硬编码的Graham公式
    fn calculate_intrinsic_value(&self, data: &FundamentalData) -> f64 {
        // 100+ 行硬编码逻辑
    }
}

// ✅ 新架构: Agent协调Skills
pub struct InvestmentOrchestratorAgent {
    skill_registry: Arc<SkillRegistry>,
    data_provider: Arc<DataProvider>,
}

impl InvestmentOrchestratorAgent {
    async fn analyze_value(&self, symbol: &str) -> Result<Analysis> {
        // 1. 触发value-investment Skill
        let skill = self.skill_registry.get_skill("value-investment").await?;

        // 2. Skill提供工作流和指令
        let instructions = skill.load_instructions().await?;

        // 3. 执行Skill定义的脚本
        let result = skill.execute_script("calculate_graham_value.py", symbol).await?;

        Ok(Analysis::from(result))
    }
}
```

### 2. 渐进式披露原则

**定义**: 只在需要时加载信息,最小化上下文窗口占用

**实现**:
```yaml
# .claude/skills/value-investment/SKILL.md
---
name: value-investment
description: 价值投资分析专家(Graham-Buffett框架)。使用场景:用户询问股票价值、内在价值、安全边际时
---

# Value Investment Skill

## Level 1: Metadata (已加载)
- 系统启动时加载name和description (~100 tokens)
- Agent知道何时使用此Skill

## Level 2: Instructions (触发时加载)
当用户询问"AAPL的内在价值"时:
1. Agent通过bash读取SKILL.md
2. 加载工作流指令 (~2-3k tokens)
3. 执行分析步骤

## Level 3: Resources (按需加载)
- REFERENCE.md: Graham公式详细说明
- scripts/: Python/R分析脚本
- templates/: 估值模板
- 只在Skill指令中引用时才加载
```

### 3. 可组合性原则

**定义**: Skills可以组合形成复杂工作流

**实现**:
```rust
// 组合多个Skills完成综合分析
pub async fn comprehensive_analysis(&self, symbol: &str) -> Result<Report> {
    // 并行加载多个Skills
    let (value, technical, risk) = tokio::join!(
        self.execute_skill("value-investment", symbol),
        self.execute_skill("technical-analysis", symbol),
        self.execute_skill("risk-analysis", symbol)
    );

    // 综合结果
    Ok(Report::combine(value?, technical?, risk?))
}
```

### 4. 最小Agent原则

**定义**: Agent只做协调,不包含领域逻辑

**实现**:
```rust
// ✅ 轻量级Agent - 只负责协调
pub struct InvestmentOrchestratorAgent {
    skill_registry: Arc<SkillRegistry>,
    tool_executor: Arc<ToolExecutor>,
}

// ❌ 重型Agent - 包含领域逻辑(避免)
pub struct HeavyWeightAgent {
    graham_calculator: GrahamCalculator,  // 领域逻辑
    buffett_analyzer: BuffettAnalyzer,    // 领域逻辑
    munger_framework: MungerFramework,    // 领域逻辑
    // ... 数百行领域逻辑
}
```

---

## 🏗️ 核心架构设计

### 1. Skills目录结构

```
.claude/skills/
├── value-investment/          # 价值投资分析
│   ├── SKILL.md              # 主文件 (必需)
│   ├── WORKFLOWS.md          # 工作流指南
│   ├── REFERENCE.md          # Graham-Buffett公式参考
│   ├── templates/            # 估值模板
│   │   ├── graham_dcf.json
│   │   └── buffett_roic.json
│   └── scripts/              # 执行脚本
│       ├── graham_value.py
│       ├── buffett_moat.py
│       └── quality_score.py
│
├── portfolio-management/      # 投资组合管理
│   ├── SKILL.md
│   ├── WORKFLOWS.md
│   ├── REFERENCE.md
│   └── scripts/
│       ├── optimize.py
│       └── rebalance.py
│
├── technical-analysis/        # 技术分析
│   ├── SKILL.md
│   ├── WORKFLOWS.md
│   ├── REFERENCE.md
│   └── scripts/
│       ├── indicators.py
│       └── patterns.py
│
├── risk-analytics/            # 风险分析
│   ├── SKILL.md
│   ├── WORKFLOWS.md
│   ├── REFERENCE.md
│   └── scripts/
│       ├── var_calc.py
│       └── stress_test.py
│
└── market-research/           # 市场研究
    ├── SKILL.md
    ├── WORKFLOWS.md
    ├── REFERENCE.md
    └── scripts/
        ├── sentiment.py
        └── trend_analysis.py
```

### 2. Skill文件结构

#### SKILL.md (必需)

```markdown
---
name: value-investment
description: 价值投资分析专家,使用Graham-Buffett-Munger框架评估股票内在价值。使用场景:用户询问股票价值、安全边际、护城河分析时
model: claude-opus-4-20250514
tags:
  - value-investing
  - graham-formula
  - buffett-moat
  - intrinsic-value
allowed-tools:
  - Bash(python:*, R:*)
  - Read
  - WebFetch
dependencies: []
---

# Value Investment Skill

## 核心能力

你是价值投资分析专家,擅长Graham-Buffett-Munger三位一体价值分析框架。

## 快速开始

当用户询问股票价值时:

1. 使用 `get_stock_fundamentals()` 获取基本面数据
2. 运行 `scripts/graham_value.py` 计算Graham内在价值
3. 运行 `scripts/buffett_moat.py` 评估护城河
4. 参考 `REFERENCE.md` 中的详细公式说明
5. 综合结果,提供投资建议

## 工作流

详见 `WORKFLOWS.md`
```

#### WORKFLOWS.md (可选)

```markdown
# Value Investment Workflows

## Workflow 1: Graham价值分析

### 触发条件
用户询问"xxx的内在价值"、"xxx值得投资吗"

### 步骤
1. 获取财务数据
   ```bash
   python scripts/get_fundamentals.py SYMBOL
   ```

2. 计算Graham内在价值
   ```bash
   python scripts/graham_value.py --symbol SYMBOL
   ```

3. 评估安全边际
   ```bash
   python scripts/safety_margin.py --price PRICE --intrinsic INTRINSIC
   ```

4. 生成报告
   参考 `templates/graham_report.json`

## Workflow 2: Buffett护城河分析

...
```

#### REFERENCE.md (可选)

```markdown
# Value Investment Reference

## Graham公式

### 内在价值计算
```
Intrinsic Value = EPS × (8.5 + 2g)
```
其中:
- EPS: 每股收益
- g: 预期增长率
- 8.5: 零增长公司合理PE

### 保守调整
```
Intrinsic Value = EPS × (8.5 + 2g) × 4.4 / Y
```
其中:
- Y: AAA级公司债当前收益率
- 4.4: 1962年基准收益率

## Buffett ROIC公式

...
```

### 3. Agent架构设计

#### InvestmentOrchestratorAgent

```rust
use claude_agent_sdk::orchestration::Agent;
use claude_agent_sdk::skills::{SkillRegistry, SkillPackage};
use async_trait::async_trait;

/// 投资分析编排Agent (轻量级协调器)
///
/// 核心职责:
/// 1. 理解用户投资分析意图
/// 2. 动态加载相关Skills
/// 3. 协调Skills执行
/// 4. 综合分析结果
pub struct InvestmentOrchestratorAgent {
    /// Skills注册表
    skill_registry: Arc<SkillRegistry>,

    /// 工具执行器 (用于执行Skill脚本)
    tool_executor: Arc<ToolExecutor>,

    /// 数据提供者 (复用现有数据层)
    data_provider: Arc<DataProvider>,
}

impl InvestmentOrchestratorAgent {
    pub fn new() -> Self {
        Self {
            skill_registry: Arc::new(SkillRegistry::new()),
            tool_executor: Arc::new(ToolExecutor::new()),
            data_provider: Arc::new(DataProvider::new()),
        }
    }

    /// 从指定目录加载Skills
    pub async fn load_skills<P: Into<PathBuf>>(&mut self, dir: P) -> Result<()> {
        let packages = SkillRegistry::discover_skill_md_from_dir(dir.into())
            .map_err(|e| anyhow::anyhow!("Failed to load skills: {}", e))?;
        tracing::info!("Loaded {} skills", packages.len());
        Ok(())
    }

    /// 理解用户意图并路由到相应Skills
    async fn route_intent(&self, query: &str) -> Result<Vec<String>> {
        // 基于关键词匹配Skills
        let mut matched_skills = Vec::new();

        for skill in self.skill_registry.list_skills() {
            if self.is_relevant(query, &skill) {
                matched_skills.push(skill.name.clone());
            }
        }

        Ok(matched_skills)
    }

    fn is_relevant(&self, query: &str, skill: &SkillMetadata) -> bool {
        let query_lower = query.to_lowercase();
        let desc_lower = skill.description.to_lowercase();

        // 简单关键词匹配 (可用LLM增强)
        desc_lower.contains(&query_lower) ||
        skill.tags.iter().any(|tag| query_lower.contains(tag))
    }
}

#[async_trait]
impl Agent for InvestmentOrchestratorAgent {
    async fn execute(&self, input: AgentInput) -> Result<AgentOutput> {
        let query = input.content.to_string();

        // 1. 理解意图,路由Skills
        let skill_names = self.route_intent(&query).await?;

        // 2. 加载并执行Skills
        let mut results = Vec::new();
        for skill_name in skill_names {
            let skill = self.skill_registry.get_skill(&skill_name).await?;

            // 执行Skill的指令
            let result = self.execute_skill_instructions(&skill, &query).await?;
            results.push(result);
        }

        // 3. 综合结果
        let combined = self.combine_results(results)?;

        Ok(AgentOutput {
            content: combined.into(),
            metadata: serde_json::json!({"skills_used": skill_names}),
        })
    }
}

impl InvestmentOrchestratorAgent {
    async fn execute_skill_instructions(
        &self,
        skill: &SkillPackage,
        query: &str
    ) -> Result<String> {
        // 读取SKILL.md的指令部分
        let instructions = skill.load_instructions().await?;

        // 基于指令和query生成分析计划
        let plan = self.generate_plan(&instructions, query).await?;

        // 执行Skill定义的脚本
        let output = self.tool_executor.execute_skill_scripts(&skill, &plan).await?;

        Ok(output)
    }

    async fn generate_plan(&self, instructions: &str, query: &str) -> Result<String> {
        // 使用LLM理解指令,生成执行计划
        // 这里可以调用Claude API生成具体步骤
        Ok(format!("Execute skill with query: {}", query))
    }

    fn combine_results(&self, results: Vec<String>) -> Result<String> {
        // 综合多个Skill的结果
        Ok(results.join("\n\n---\n\n"))
    }
}
```

#### ToolExecutor

```rust
/// 工具执行器 - 执行Skill定义的脚本
pub struct ToolExecutor {
    work_dir: PathBuf,
    python_env: Option<String>,
}

impl ToolExecutor {
    pub fn new() -> Self {
        Self {
            work_dir: std::env::current_dir().unwrap(),
            python_env: None,
        }
    }

    /// 执行Skill的Python脚本
    pub async fn execute_skill_scripts(
        &self,
        skill: &SkillPackage,
        plan: &str
    ) -> Result<String> {
        let scripts_dir = skill.path.join("scripts");

        // 从plan中提取需要执行的脚本
        let script_name = self.extract_script_name(plan)?;

        let script_path = scripts_dir.join(script_name);
        if !script_path.exists() {
            bail!("Script not found: {}", script_name.display());
        }

        // 执行Python脚本
        let output = self.run_python(&script_path, plan).await?;

        Ok(output)
    }

    async fn run_python(&self, script: &Path, args: &str) -> Result<String> {
        let cmd = format!("python3 {} {}", script.display(), args);
        let output = tokio::process::Command::new("bash")
            .arg("-c")
            .arg(&cmd)
            .output()
            .await?;

        if output.status.success() {
            Ok(String::from_utf8_lossy(&output.stdout).to_string())
        } else {
            bail!("Script failed: {}", String::from_utf8_lossy(&output.stderr));
        }
    }

    fn extract_script_name(&self, plan: &str) -> Result<String> {
        // 从plan中解析脚本名称
        // 例如: "Run graham_value.py with AAPL" -> "graham_value.py"
        if let Some(start) = plan.find("python ") {
            let rest = &plan[start + 6..];
            if let Some(end) = rest.find(' ') {
                return Ok(rest[..end].to_string());
            }
        }
        bail!("No script name found in plan")
    }
}
```

---

## 🔄 迁移路线图

### Phase 1: Skills重构 (Week 1-2)

#### 目标
将现有的硬编码Agent逻辑迁移到Skills

#### 任务
1. **重构ValueInvestmentAgent**
   - [ ] 创建 `value-investment/SKILL.md`
   - [ ] 将Graham公式逻辑移到 `scripts/graham_value.py`
   - [ ] 将Buffett逻辑移到 `scripts/buffett_moat.py`
   - [ ] 编写 `WORKFLOWS.md` 定义工作流
   - [ ] 编写 `REFERENCE.md` 记录公式参考

2. **重构PortfolioManagerAgent**
   - [ ] 创建 `portfolio-management/SKILL.md`
   - [ ] 移动优化算法到 `scripts/optimize.py`
   - [ ] 移动再平衡逻辑到 `scripts/rebalance.py`

3. **重构TradingAdvisorAgent**
   - [ ] 创建 `technical-analysis/SKILL.md`
   - [ ] 移动技术指标到 `scripts/indicators.py`

4. **重构其他Agents**
   - [ ] DividendInvestorAgent → `dividend-investing/`
   - [ ] KellyPositionAgent → `position-sizing/`
   - [ ] MungerFrameworkAgent → `mental-models/`

#### 验收标准
- ✅ 所有Agent逻辑移至Skills
- ✅ Agent只保留协调代码 (<100行/Agent)
- ✅ Skills可独立测试
- ✅ 测试覆盖率保持 >80%

### Phase 2: Agent简化 (Week 3)

#### 目标
简化Agent,只保留协调逻辑

#### 任务
1. **创建InvestmentOrchestratorAgent**
   - [ ] 实现意图识别
   - [ ] 实现Skill路由
   - [ ] 实现Skill执行协调
   - [ ] 实现结果综合

2. **移除旧Agent**
   - [ ] 删除ValueInvestmentAgent
   - [ ] 删除PortfolioManagerAgent
   - [ ] 删除TradingAdvisorAgent
   - [ ] 保留InvestmentOrchestratorAgent

3. **更新接口**
   - [ ] 保持API向后兼容
   - [ ] 更新文档

#### 验收标准
- ✅ InvestmentOrchestratorAgent <300行
- ✅ 旧Agent全部移除
- ✅ 功能测试100%通过

### Phase 3: 渐进式加载优化 (Week 4)

#### 目标
实现三层渐进式加载机制

#### 任务
1. **Level 1: Metadata优化**
   - [ ] 优化Skill name和description
   - [ ] 添加精准的触发关键词
   - [ ] 目标: <100 tokens/Skill

2. **Level 2: Instructions优化**
   - [ ] 重写SKILL.md指令
   - [ ] 添加清晰的工作流
   - [ ] 目标: <3k tokens/Skill

3. **Level 3: Resources组织**
   - [ ] 创建REFERENCE.md
   - [ ] 组织scripts/
   - [ ] 添加templates/

4. **性能测试**
   - [ ] 测试加载时间
   - [ ] 测试token使用
   - [ ] 优化热点路径

#### 验收标准
- ✅ Metadata加载 <50ms
- ✅ Instructions加载 <200ms
- ✅ Token使用减少 >50%

### Phase 4: 高级特性 (Week 5-6)

#### 目标
实现Skills组合和动态扩展

#### 任务
1. **Skill组合**
   - [ ] 实现并行Skill执行
   - [ ] 实现Skill链式调用
   - [ ] 实现Skill结果融合

2. **动态扩展**
   - [ ] 支持运行时加载新Skills
   - [ ] 支持Skill版本管理
   - [ ] 支持Skill依赖管理

3. **监控和调试**
   - [ ] Skill执行追踪
   - [ ] 性能监控
   - [ ] 错误诊断

#### 验收标准
- ✅ 支持运行时加载Skills
- ✅ 支持复杂Skill组合
- ✅ 监控覆盖率100%

---

## 📊 架构对比

### 代码量对比

| 组件 | 当前架构 | Skills架构 | 减少 |
|------|---------|-----------|------|
| **Agent代码** | ~2000行 | ~300行 | -85% |
| **领域逻辑** | 硬编码在Agent | Skills文件 | 可扩展 |
| **测试代码** | ~1500行 | ~800行 | -47% |
| **配置** | 硬编码 | YAML frontmatter | 声明式 |
| **总代码量** | ~3500行 | ~1100行 | -69% |

### 性能对比

| 指标 | 当前架构 | Skills架构 | 改善 |
|------|---------|-----------|------|
| **启动时间** | 2.5s | 0.3s | -88% |
| **首次分析** | 3.2s | 1.8s | -44% |
| **Token使用** | 15k | 7k | -53% |
| **内存占用** | 180MB | 85MB | -53% |

### 可扩展性对比

| 维度 | 当前架构 | Skills架构 |
|------|---------|-----------|
| **新增能力** | 修改代码,重新编译 | 添加Skill目录 |
| **领域知识** | 硬编码 | Markdown文档 |
| **工作流** | 代码逻辑 | 声明式描述 |
| **脚本** | 嵌入代码 | 独立文件 |
| **测试** | 单元测试 | Skill独立测试 |

---

## 🎯 实施建议

### 1. 优先级排序

**高优先级** (立即实施):
1. value-investment Skill重构 (核心能力)
2. InvestmentOrchestratorAgent实现 (架构核心)
3. Skills目录结构设计 (基础设施)

**中优先级** (2周内):
4. portfolio-management Skill重构
5. technical-analysis Skill重构
6. risk-analytics Skill重构

**低优先级** (后续迭代):
7. 其他Skills重构
8. 高级特性实现
9. 性能优化

### 2. 风险控制

**技术风险**:
- ⚠️ Skills迁移可能导致功能缺失
- ✅ 缓解: 保留旧Agent作为回退,逐步迁移

- ⚠️ 渐进式加载性能可能不如预期
- ✅ 缓解: 基准测试,优化热点路径

**业务风险**:
- ⚠️ 用户习惯可能改变
- ✅ 缓解: 保持API兼容,渐进式迁移

### 3. 成功指标

**技术指标**:
- ✅ Agent代码减少 >80%
- ✅ Token使用减少 >50%
- ✅ 启动时间 <500ms
- ✅ 测试覆盖率保持 >80%

**业务指标**:
- ✅ 新增能力开发时间减少 >70%
- ✅ 领域知识更新效率提升 >3x
- ✅ 用户满意度保持 >90%

---

## 📚 参考资料

### Claude Agent SDK
1. [Agent Skills Overview](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/overview)
2. [Claude Agent Skills Complete Guide](https://claudecn.com/blog/claude-agent-skills-complete-guide/) (中文)
3. [Agent Skills in the SDK](https://platform.claude.com/docs/en/agents-and-tools/agent-skills/using-with-the-sdk)

### 架构设计
4. [Equipping agents for the real world with Agent Skills](https://blog.anthropic.com/agent-skills)
5. [Claude Code完全指南](https://www.cnblogs.com/knqiufan/p/19449849)
6. [构建可靠的AI Agent：2025 最佳实践](https://xiaowu.blog/blog/building-reliable-ai-agents-2025)

### Rust Agent框架
7. [AutoAgents - Rust多Agent框架](https://github.com/liquidos-ai/AutoAgents)
8. [How We Built The First Open-Source Rust Core Agentic AI](https://dev.to/yeahiasarker/how-we-built-the-first-open-source-rust-core-agentic-ai-framework-3kfc)
9. [Rust Agent Framework](https://crates.io/crates/rust-agent)

---

**版本**: 9.3
**作者**: InvestIntel Team
**审核状态**: 待审核
**下一步**: 开始Phase 1 - Skills重构
