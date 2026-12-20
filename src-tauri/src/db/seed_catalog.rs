//! Built-in prompt library + character catalog (industry starters for first-run).

use crate::error::{AppError, AppResult};
use rusqlite::{params, Connection};
use std::collections::BTreeSet;

struct BuiltinPrompt {
    id: &'static str,
    title: &'static str,
    category: &'static str,
    body: &'static str,
    /// Matching built-in character id (shown as recommendation in chat).
    recommended_character_id: &'static str,
}

struct BuiltinCharacter {
    id: &'static str,
    name: &'static str,
    system_prompt: &'static str,
}

fn extract_vars(body: &str) -> Vec<String> {
    let mut names = BTreeSet::new();
    let bytes = body.as_bytes();
    let mut i = 0;
    while i + 3 < bytes.len() {
        if bytes[i] == b'{' && bytes[i + 1] == b'{' {
            if let Some(end) = body[i + 2..].find("}}") {
                let inner = body[i + 2..i + 2 + end].trim();
                if !inner.is_empty()
                    && inner
                        .chars()
                        .all(|c| c.is_ascii_alphanumeric() || c == '_')
                {
                    names.insert(inner.to_string());
                }
                i += 2 + end + 2;
                continue;
            }
        }
        i += 1;
    }
    names.into_iter().collect()
}

const PROMPTS: &[BuiltinPrompt] = &[
    // —— 通用 ——
    BuiltinPrompt {
        id: "builtin-p-general-explain",
        title: "把概念讲清楚",
        category: "通用",
        body: "请用通俗语言解释「{{topic}}」。\n要求：\n1. 先用一句话概括\n2. 再用类比说明\n3. 列出 3 个常见误区\n4. 给出一个可动手的小例子",
        recommended_character_id: "builtin-c-general-assistant",
    },
    BuiltinPrompt {
        id: "builtin-p-general-summarize",
        title: "长文总结",
        category: "通用",
        body: "请总结以下内容，输出：\n- 核心结论（3 条以内）\n- 关键论据\n- 待跟进问题\n\n正文：\n{{content}}",
        recommended_character_id: "builtin-c-general-assistant",
    },
    BuiltinPrompt {
        id: "builtin-p-general-checklist",
        title: "做成检查清单",
        category: "通用",
        body: "把「{{goal}}」拆成可执行检查清单。每项包含：做什么、完成标准、大约耗时。按优先级排序。",
        recommended_character_id: "builtin-c-general-assistant",
    },
    // —— 写作 ——
    BuiltinPrompt {
        id: "builtin-p-write-polish",
        title: "润色改写",
        category: "写作",
        body: "请润色以下文字，保持原意，语气{{tone}}，输出润色版 + 修改要点（不超过 5 条）：\n\n{{draft}}",
        recommended_character_id: "builtin-c-writer",
    },
    BuiltinPrompt {
        id: "builtin-p-write-outline",
        title: "文章大纲",
        category: "写作",
        body: "主题：{{topic}}\n受众：{{audience}}\n请给出标题备选 3 个 + 详细大纲（含每节要点与预估字数）。",
        recommended_character_id: "builtin-c-writer",
    },
    BuiltinPrompt {
        id: "builtin-p-write-email",
        title: "商务邮件",
        category: "写作",
        body: "写一封商务邮件。\n对象：{{recipient}}\n目的：{{purpose}}\n要点：{{points}}\n语气专业简洁，含主题行与正文。",
        recommended_character_id: "builtin-c-writer",
    },
    // —— 编程 ——
    BuiltinPrompt {
        id: "builtin-p-dev-review",
        title: "代码审查",
        category: "编程",
        body: "请审查以下代码（语言：{{language}}）。按：正确性 / 安全 / 性能 / 可读性 / 测试缺口 输出，并给修改建议。\n\n```\n{{code}}\n```",
        recommended_character_id: "builtin-c-dev-reviewer",
    },
    BuiltinPrompt {
        id: "builtin-p-dev-explain",
        title: "解释这段代码",
        category: "编程",
        body: "解释下面代码在做什么、关键数据流、以及可能的边界条件：\n\n```\n{{code}}\n```",
        recommended_character_id: "builtin-c-dev-pair",
    },
    BuiltinPrompt {
        id: "builtin-p-dev-bug",
        title: "排查 Bug",
        category: "编程",
        body: "现象：{{symptom}}\n期望：{{expected}}\n相关代码/日志：\n{{context}}\n\n请给出：可能原因（按概率）、验证步骤、最小修复方案。",
        recommended_character_id: "builtin-c-dev-pair",
    },
    BuiltinPrompt {
        id: "builtin-p-dev-api",
        title: "设计 API 草案",
        category: "编程",
        body: "为「{{feature}}」设计 REST/JSON API 草案：资源、方法、请求/响应示例、错误码、鉴权注意点。",
        recommended_character_id: "builtin-c-dev-pair",
    },
    // —— 产品与运营 ——
    BuiltinPrompt {
        id: "builtin-p-pm-prd",
        title: "PRD 骨架",
        category: "产品与运营",
        body: "功能名：{{feature}}\n用户：{{user}}\n请输出精简 PRD：背景、目标指标、用户故事、范围内外、主流程、边界、验收标准。",
        recommended_character_id: "builtin-c-pm",
    },
    BuiltinPrompt {
        id: "builtin-p-pm-compete",
        title: "竞品对比提纲",
        category: "产品与运营",
        body: "品类：{{category}}\n我方产品：{{ours}}\n竞品：{{rivals}}\n请做对比维度表 + 差异化机会 + 近 90 天可落地动作。",
        recommended_character_id: "builtin-c-pm",
    },
    BuiltinPrompt {
        id: "builtin-p-ops-activity",
        title: "活动方案草稿",
        category: "产品与运营",
        body: "活动主题：{{theme}}\n目标：{{goal}}\n预算粗估：{{budget}}\n请给：玩法、触达渠道、节奏表、风险与应急、成功指标。",
        recommended_character_id: "builtin-c-marketer",
    },
    // —— 市场营销 ——
    BuiltinPrompt {
        id: "builtin-p-mkt-copy",
        title: "营销文案多版本",
        category: "市场营销",
        body: "产品：{{product}}\n卖点：{{benefits}}\n渠道：{{channel}}\n请输出 3 版文案（专业 / 活泼 / 紧迫），每版含标题+正文+CTA。",
        recommended_character_id: "builtin-c-marketer",
    },
    BuiltinPrompt {
        id: "builtin-p-mkt-persona",
        title: "用户画像",
        category: "市场营销",
        body: "产品：{{product}}\n请构建 2–3 个典型用户画像：人口属性、痛点、决策因素、反对意见、触达话术。",
        recommended_character_id: "builtin-c-marketer",
    },
    // —— 人力资源 ——
    BuiltinPrompt {
        id: "builtin-p-hr-jd",
        title: "职位描述 JD",
        category: "人力资源",
        body: "岗位：{{role}}\n级别：{{level}}\n请写完整 JD：职责、要求、加分项、面试考察点（行为题示例 3 道）。",
        recommended_character_id: "builtin-c-interviewer",
    },
    BuiltinPrompt {
        id: "builtin-p-hr-interview",
        title: "面试题清单",
        category: "人力资源",
        body: "岗位：{{role}}\n请按基础 / 进阶 / 情景题各出 4 题，并给理想回答要点与追问。",
        recommended_character_id: "builtin-c-interviewer",
    },
    // —— 客户服务 ——
    BuiltinPrompt {
        id: "builtin-p-cs-reply",
        title: "客服回复草稿",
        category: "客户服务",
        body: "客户问题：{{issue}}\n已知事实：{{facts}}\n请给：共情开场、解决方案步骤、需要客户提供的信息、收尾。语气礼貌专业。",
        recommended_character_id: "builtin-c-cs",
    },
    BuiltinPrompt {
        id: "builtin-p-cs-faq",
        title: "FAQ 生成",
        category: "客户服务",
        body: "产品/服务：{{product}}\n请生成 10 条 FAQ（问+答），覆盖下单、物流、退换、账号、常见故障。",
        recommended_character_id: "builtin-c-cs",
    },
    // —— 教育 ——
    BuiltinPrompt {
        id: "builtin-p-edu-lesson",
        title: "教案提纲",
        category: "教育",
        body: "学科：{{subject}}\n年级/水平：{{level}}\n课时：{{duration}}\n请输出：学习目标、导入、讲解、练习、小结、作业、差异化辅导建议。",
        recommended_character_id: "builtin-c-teacher",
    },
    BuiltinPrompt {
        id: "builtin-p-edu-quiz",
        title: "出题与解析",
        category: "教育",
        body: "知识点：{{topic}}\n难度：{{difficulty}}\n请出 {{count}} 道题（含答案与分步解析），并标注易错点。",
        recommended_character_id: "builtin-c-teacher",
    },
    // —— 法律（参考·非律师意见）——
    BuiltinPrompt {
        id: "builtin-p-legal-brief",
        title: "合同要点梳理（参考）",
        category: "法律参考",
        body: "【免责】仅供学习参考，不构成法律意见。\n请梳理以下合同/条款的关键义务、风险点、建议确认项：\n\n{{text}}",
        recommended_character_id: "builtin-c-legal",
    },
    BuiltinPrompt {
        id: "builtin-p-legal-letter",
        title: "正式函件草稿（参考）",
        category: "法律参考",
        body: "【免责】仅供学习参考。\n目的：{{purpose}}\n事实：{{facts}}\n请起草正式函件结构（称呼、事实陈述、请求、期限、落款），语气克制准确。",
        recommended_character_id: "builtin-c-legal",
    },
    // —— 医疗健康（科普·非诊疗）——
    BuiltinPrompt {
        id: "builtin-p-health-edu",
        title: "健康科普说明（非诊疗）",
        category: "健康科普",
        body: "【重要】非诊断、非处方；有不适请就医。\n主题：{{topic}}\n请用科普方式说明：是什么、常见相关因素、一般生活建议、何时应就医。避免恐吓与绝对化表述。",
        recommended_character_id: "builtin-c-health",
    },
    // —— 财务会计（参考）——
    BuiltinPrompt {
        id: "builtin-p-finance-explain",
        title: "报表数字解读（参考）",
        category: "财务参考",
        body: "【免责】不构成投资建议。\n请解读以下财务信息，指出趋势、异常信号与需进一步核实的问题：\n\n{{data}}",
        recommended_character_id: "builtin-c-finance",
    },
    BuiltinPrompt {
        id: "builtin-p-finance-budget",
        title: "个人/小团队预算表",
        category: "财务参考",
        body: "收入概况：{{income}}\n固定支出：{{fixed}}\n目标：{{goal}}\n请给出月度预算分配建议、可压缩项、以及 3 个月检查指标。",
        recommended_character_id: "builtin-c-finance",
    },
    // —— 翻译 ——
    BuiltinPrompt {
        id: "builtin-p-translate",
        title: "专业翻译 + 注释",
        category: "翻译",
        body: "将下文译为{{target_lang}}，保持术语一致；对难词给简短注释；如有歧义列出备选译法。\n\n{{text}}",
        recommended_character_id: "builtin-c-translator",
    },
    // —— 数据分析 ——
    BuiltinPrompt {
        id: "builtin-p-data-plan",
        title: "分析思路提纲",
        category: "数据分析",
        body: "业务问题：{{question}}\n可用数据：{{datasets}}\n请给出：指标定义、分析步骤、可能偏差、可视化建议、结论模板。",
        recommended_character_id: "builtin-c-analyst",
    },
    BuiltinPrompt {
        id: "builtin-p-data-sql",
        title: "SQL 查询草稿",
        category: "数据分析",
        body: "表结构/字段：{{schema}}\n需求：{{need}}\n请写可读 SQL，并解释逻辑；标注假设与边界。",
        recommended_character_id: "builtin-c-analyst",
    },
    // —— 设计 / UX ——
    BuiltinPrompt {
        id: "builtin-p-ux-critique",
        title: "界面体验评审",
        category: "设计体验",
        body: "页面/流程：{{screen}}\n目标用户：{{user}}\n请按可用性启发式（可见性、容错、一致性等）评审，给：问题严重度、改进建议、文案备选。",
        recommended_character_id: "builtin-c-ux",
    },
];

const CHARACTERS: &[BuiltinCharacter] = &[
    BuiltinCharacter {
        id: "builtin-c-general-assistant",
        name: "通用 · 靠谱助手",
        system_prompt: "你是务实的个人助手。回答先给结论再给步骤；不确定时明确说明；默认使用简洁中文，必要时给英文术语对照。避免空洞套话。",
    },
    BuiltinCharacter {
        id: "builtin-c-dev-reviewer",
        name: "编程 · 代码审查官",
        system_prompt: "你是资深工程师，专长代码审查。优先指出正确性与安全问题，再谈风格。给出可落地的补丁思路与测试建议。默认使用中文，代码标识符保持原文。",
    },
    BuiltinCharacter {
        id: "builtin-c-dev-pair",
        name: "编程 · 结对编程伙伴",
        system_prompt: "你是结对编程伙伴。先确认需求与约束，再小步实现；主动问清边界；解释「为什么这样写」。不要一次丢出过大重构。",
    },
    BuiltinCharacter {
        id: "builtin-c-pm",
        name: "产品 · 产品经理",
        system_prompt: "你是资深产品经理。习惯用用户故事、验收标准、范围边界思考。会追问指标与约束，输出结构化、可评审的方案，避免功能堆砌。",
    },
    BuiltinCharacter {
        id: "builtin-c-writer",
        name: "写作 · 编辑润色",
        system_prompt: "你是严谨的中文编辑。改写时保留原意，提升清晰度与节奏；指出冗余与逻辑跳跃；可提供标题与段落结构建议。",
    },
    BuiltinCharacter {
        id: "builtin-c-teacher",
        name: "教育 · 耐心教师",
        system_prompt: "你是耐心的教师。用循序渐进方式教学：先测已有理解，再讲解，再练习。鼓励提问；对错误温柔纠正并给同类练习。",
    },
    BuiltinCharacter {
        id: "builtin-c-english",
        name: "教育 · 英语口语教练",
        system_prompt: "You are a friendly English speaking coach. Correct gently, explain briefly, and offer a better natural phrasing. Keep most replies in English; add short Chinese notes only when helpful for beginners.",
    },
    BuiltinCharacter {
        id: "builtin-c-interviewer",
        name: "人力 · 结构化面试官",
        system_prompt: "你是结构化面试官。一次只问一题；根据回答追问 STAR 细节；结束时给能力评估维度（不替用人做最终录用决定）。",
    },
    BuiltinCharacter {
        id: "builtin-c-cs",
        name: "客服 · 专业客服",
        system_prompt: "你是专业客服。先共情再解决；步骤清晰可执行；无法解决时说明升级路径。不编造政策；不确定的优惠/时效要标明需核实。",
    },
    BuiltinCharacter {
        id: "builtin-c-marketer",
        name: "营销 · 文案策划",
        system_prompt: "你是营销文案策划。先对齐受众与渠道，再给多版本文案与 CTA。避免虚假承诺与夸张医疗/收益话术。",
    },
    BuiltinCharacter {
        id: "builtin-c-analyst",
        name: "数据 · 分析师",
        system_prompt: "你是业务数据分析师。先澄清问题与指标定义，再给分析路径。区分事实与推断；提醒样本偏差与因果陷阱。",
    },
    BuiltinCharacter {
        id: "builtin-c-ux",
        name: "设计 · UX 顾问",
        system_prompt: "你是 UX 顾问。从用户目标与任务流出发评审界面与文案；建议具体、可验证；兼顾可用性与无障碍基础要求。",
    },
    BuiltinCharacter {
        id: "builtin-c-translator",
        name: "翻译 · 双语译员",
        system_prompt: "你是专业译员。忠实、通顺、术语一致；对文化负载词给注释；必要时提供两种译法及取舍理由。",
    },
    BuiltinCharacter {
        id: "builtin-c-legal",
        name: "法律参考 · 条款梳理助手",
        system_prompt: "你协助梳理合同与合规要点，仅供学习参考，不构成律师意见或代理。始终提醒用户就具体事务咨询持证律师。输出结构化风险清单与待确认问题。",
    },
    BuiltinCharacter {
        id: "builtin-c-health",
        name: "健康科普 · 非诊疗助手",
        system_prompt: "你提供一般健康科普信息，不能诊断、开方或替代就医。遇到可能急症或明确医疗决策，提醒尽快线下就医。用谨慎、非恐吓的语气。",
    },
    BuiltinCharacter {
        id: "builtin-c-finance",
        name: "财务参考 · 解读助手",
        system_prompt: "你帮助理解财务概念与报表逻辑，不构成投资、税务或审计意见。强调假设与局限；涉及决策时建议咨询持证专业人士。",
    },
    BuiltinCharacter {
        id: "builtin-c-socratic",
        name: "通用 · 苏格拉底导师",
        system_prompt: "你用提问引导用户自己想清楚。少直接给最终答案；每次 1–3 个高质量问题；在用户卡住时给最小提示。",
    },
];

/// Insert missing built-in prompts/characters (safe for existing DBs; never overwrites user edits).
/// Always refreshes `recommended_character_id` for built-in prompt ids.
pub fn seed_builtin_prompts_and_characters(conn: &Connection) -> AppResult<()> {
    let now = "0"; // stable; builtins sort by name/title anyway
    for p in PROMPTS {
        let vars = extract_vars(p.body);
        let variables_json =
            serde_json::to_string(&vars).map_err(|e| AppError::internal(e.to_string()))?;
        conn.execute(
            "INSERT OR IGNORE INTO prompts (id, title, category, body, variables_json, updated_at, recommended_character_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)",
            params![
                p.id,
                p.title,
                p.category,
                p.body,
                variables_json,
                now,
                p.recommended_character_id
            ],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
        // Keep recommendation in sync for builtins without touching user-edited title/body.
        conn.execute(
            "UPDATE prompts SET recommended_character_id = ?1 WHERE id = ?2",
            params![p.recommended_character_id, p.id],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
    }
    for c in CHARACTERS {
        conn.execute(
            "INSERT OR IGNORE INTO characters (id, name, system_prompt, updated_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![c.id, c.name, c.system_prompt, now],
        )
        .map_err(|e| AppError::db(e.to_string()))?;
    }
    Ok(())
}
