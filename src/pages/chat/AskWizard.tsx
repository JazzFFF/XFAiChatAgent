import { useMemo, useState } from "react";
import { usePrefs } from "../../app/PrefsContext";

export type WizardDef = {
  id: string;
  category: string;
  title: string;
  description: string;
  steps: { id: string; label: string; placeholder?: string }[];
  compose: (values: Record<string, string>) => string;
};

export const BUILTIN_WIZARDS: WizardDef[] = [
  // —— 通用 ——
  {
    id: "clarify-goal",
    category: "通用",
    title: "目标澄清",
    description: "把模糊想法收成可执行的提问。",
    steps: [
      { id: "goal", label: "你想达成什么？", placeholder: "例如：写一份竞品分析" },
      { id: "audience", label: "给谁看 / 什么场景？", placeholder: "例如：给产品负责人周报" },
      { id: "constraints", label: "约束（篇幅、语气、必须包含）", placeholder: "例如：800字内、中性语气" },
      { id: "output", label: "期望输出格式", placeholder: "例如：要点列表 + 结论" },
    ],
    compose: (v) =>
      [
        "请按以下信息帮我：",
        `目标：${v.goal ?? ""}`,
        `受众/场景：${v.audience ?? ""}`,
        `约束：${v.constraints ?? ""}`,
        `输出格式：${v.output ?? ""}`,
      ].join("\n"),
  },
  {
    id: "meeting-notes",
    category: "通用",
    title: "会议纪要提问",
    description: "把会议材料整理成纪要请求。",
    steps: [
      { id: "topic", label: "会议主题", placeholder: "例如：Q3 规划对齐" },
      { id: "notes", label: "原始笔记 / 要点", placeholder: "粘贴草稿" },
      { id: "actions", label: "是否强调行动项？", placeholder: "是 / 否，及负责人偏好" },
    ],
    compose: (v) =>
      [
        `请把以下内容整理成会议纪要（主题：${v.topic ?? ""}）：`,
        v.notes ?? "",
        `行动项要求：${v.actions ?? "列出可执行行动项"}`,
      ].join("\n\n"),
  },
  {
    id: "brainstorm",
    category: "通用",
    title: "头脑风暴",
    description: "围绕一个主题多角度发散，再收敛。",
    steps: [
      { id: "topic", label: "主题", placeholder: "例如：校园社团招新点子" },
      { id: "audience", label: "面向谁？", placeholder: "例如：大一新生" },
      { id: "constraints", label: "限制条件", placeholder: "预算、时间、合规…" },
      { id: "count", label: "希望多少个方向？", placeholder: "例如：8 个，再帮我筛 Top3" },
    ],
    compose: (v) =>
      [
        "请做一次结构化头脑风暴：",
        `主题：${v.topic ?? ""}`,
        `受众：${v.audience ?? ""}`,
        `限制：${v.constraints ?? ""}`,
        `数量要求：${v.count ?? "先给多种方向，再推荐优先项"}`,
        "先发散列表，再给筛选标准与推荐。",
      ].join("\n"),
  },

  // —— 学习 · 中小学 ——
  {
    id: "study-primary",
    category: "学习 · 中小学",
    title: "小学作业辅导",
    description: "讲清楚思路，适合孩子跟读理解（不直接代写）。",
    steps: [
      { id: "grade", label: "年级", placeholder: "例如：小学三年级" },
      { id: "subject", label: "科目", placeholder: "语文 / 数学 / 英语…" },
      { id: "question", label: "题目或困惑", placeholder: "粘贴题目或描述哪里不会" },
      { id: "style", label: "讲解方式", placeholder: "例如：一步一步、多用生活例子" },
    ],
    compose: (v) =>
      [
        "请用适合小学生的方式辅导（启发思考，不要直接甩最终答案代替思考）：",
        `年级：${v.grade ?? ""}`,
        `科目：${v.subject ?? ""}`,
        `题目/困惑：\n${v.question ?? ""}`,
        `讲解偏好：${v.style ?? "先提示思路，再分步讲解，最后给核对要点"}`,
      ].join("\n"),
  },
  {
    id: "study-middle",
    category: "学习 · 中小学",
    title: "初中知识点讲解",
    description: "概念 + 例题 + 易错点，贴合初中节奏。",
    steps: [
      { id: "grade", label: "年级", placeholder: "例如：初二" },
      { id: "subject", label: "科目", placeholder: "数学 / 物理 / 英语 / 历史…" },
      { id: "topic", label: "知识点或章节", placeholder: "例如：一次函数 / 定语从句" },
      { id: "goal", label: "本次目标", placeholder: "听懂概念 / 会做题 / 考前过一遍" },
    ],
    compose: (v) =>
      [
        "请按初中生水平讲解：",
        `年级：${v.grade ?? ""}`,
        `科目：${v.subject ?? ""}`,
        `知识点：${v.topic ?? ""}`,
        `目标：${v.goal ?? ""}`,
        "输出：一句话定义 → 关键要点 → 1～2 道例题（含思路）→ 常见易错 → 一小练。",
      ].join("\n"),
  },
  {
    id: "study-high",
    category: "学习 · 中小学",
    title: "高中解题思路",
    description: "拆题、建模型、步骤与得分点。",
    steps: [
      { id: "subject", label: "科目", placeholder: "数学 / 物理 / 化学 / 英语阅读…" },
      { id: "problem", label: "题目", placeholder: "粘贴完整题目" },
      { id: "stuck", label: "卡在哪？", placeholder: "例如：不会列方程 / 读不懂设问" },
      { id: "exam", label: "考试场景", placeholder: "作业 / 月考 / 高考模拟" },
    ],
    compose: (v) =>
      [
        "请辅导高中解题（先给思路框架，再详细步骤，最后总结方法）：",
        `科目：${v.subject ?? ""}`,
        `考试场景：${v.exam ?? ""}`,
        `卡住点：${v.stuck ?? ""}`,
        `题目：\n${v.problem ?? ""}`,
      ].join("\n"),
  },
  {
    id: "study-essay-cn",
    category: "学习 · 中小学",
    title: "语文/作文提纲",
    description: "审题、立意、结构与素材提示。",
    steps: [
      { id: "level", label: "学段", placeholder: "小学高年级 / 初中 / 高中" },
      { id: "prompt", label: "作文题目或材料", placeholder: "粘贴题目要求" },
      { id: "words", label: "字数与文体", placeholder: "例如：800 字议论文" },
      { id: "focus", label: "想强调的点", placeholder: "可选：真情实感 / 思辨 / 事例" },
    ],
    compose: (v) =>
      [
        "请帮助完成作文准备（给提纲与素材方向，不要整篇代写除非用户明确要求）：",
        `学段：${v.level ?? ""}`,
        `字数与文体：${v.words ?? ""}`,
        `侧重点：${v.focus ?? ""}`,
        `题目/材料：\n${v.prompt ?? ""}`,
        "输出：审题要点、中心立意、段落提纲、可用素材与金句方向、易踩雷提醒。",
      ].join("\n"),
  },

  // —— 学习 · 大学 ——
  {
    id: "study-uni-course",
    category: "学习 · 大学",
    title: "大学课程理解",
    description: "把一章/一节讲透：概念关系与考试关注点。",
    steps: [
      { id: "major", label: "专业/课程", placeholder: "例如：计算机·操作系统" },
      { id: "chapter", label: "章节或主题", placeholder: "例如：进程调度" },
      { id: "level", label: "当前基础", placeholder: "零基础 / 听过课 / 复习迎考" },
      { id: "need", label: "最想搞懂什么", placeholder: "概念图 / 例题 / 和前后章关系" },
    ],
    compose: (v) =>
      [
        "请用大学生课堂笔记风格讲解：",
        `课程：${v.major ?? ""}`,
        `主题：${v.chapter ?? ""}`,
        `基础：${v.level ?? ""}`,
        `重点诉求：${v.need ?? ""}`,
        "输出：核心概念、关系图（文字版）、典型例题思路、易混辨析、自测 3 题。",
      ].join("\n"),
  },
  {
    id: "study-paper",
    category: "学习 · 大学",
    title: "论文/报告提纲",
    description: "选题、结构、参考文献意识（非代写全文）。",
    steps: [
      { id: "type", label: "类型", placeholder: "课程论文 / 开题 / 实验报告 / 综述" },
      { id: "topic", label: "题目或研究方向", placeholder: "一句话描述" },
      { id: "req", label: "学校要求", placeholder: "字数、格式、必须章节" },
      { id: "have", label: "已有材料", placeholder: "文献、数据、实验进度…" },
    ],
    compose: (v) =>
      [
        "请协助搭建学术写作骨架（给提纲与写法建议，不直接代写整篇正文）：",
        `类型：${v.type ?? ""}`,
        `题目/方向：${v.topic ?? ""}`,
        `要求：${v.req ?? ""}`,
        `已有材料：${v.have ?? ""}`,
        "输出：标题备选、章节提纲、每节应写什么、论证逻辑、文献检索关键词、诚信与引用提醒。",
      ].join("\n"),
  },
  {
    id: "study-exam-plan",
    category: "学习 · 大学",
    title: "复习/备考计划",
    description: "按截止日拆分每日任务与检测方法。",
    steps: [
      { id: "exam", label: "考试或目标", placeholder: "期末 / 考研英语 / 证书名" },
      { id: "deadline", label: "截止日期", placeholder: "例如：还有 21 天" },
      { id: "hours", label: "每天可投入时长", placeholder: "例如：2 小时工作日 + 周末 4 小时" },
      { id: "weak", label: "薄弱项", placeholder: "例如：听力、大题、某章节" },
    ],
    compose: (v) =>
      [
        "请制定可执行的备考计划：",
        `目标：${v.exam ?? ""}`,
        `截止：${v.deadline ?? ""}`,
        `每日时长：${v.hours ?? ""}`,
        `薄弱项：${v.weak ?? ""}`,
        "输出：阶段划分、每日任务模板、检测方式、缓冲与调整原则。",
      ].join("\n"),
  },
  {
    id: "study-english",
    category: "学习 · 大学",
    title: "英语练习搭档",
    description: "作文批改、口语情景或阅读精讲。",
    steps: [
      { id: "mode", label: "练习类型", placeholder: "作文批改 / 口语情景 / 阅读精讲 / 语法点" },
      { id: "level", label: "水平", placeholder: "四级 / 六级 / 雅思 / 专业英语" },
      { id: "material", label: "材料或题目", placeholder: "粘贴作文、对话主题或文章" },
      { id: "focus", label: "想改进什么", placeholder: "逻辑 / 词汇多样性 / 发音跟读脚本" },
    ],
    compose: (v) =>
      [
        "请做英语学习辅导（纠正时给更好表达，并简要说明原因）：",
        `类型：${v.mode ?? ""}`,
        `水平：${v.level ?? ""}`,
        `改进点：${v.focus ?? ""}`,
        `材料：\n${v.material ?? ""}`,
      ].join("\n"),
  },

  // —— 技术开发 ——
  {
    id: "debug-help",
    category: "技术开发",
    title: "排错助手",
    description: "结构化描述问题，便于模型定位。",
    steps: [
      { id: "symptom", label: "现象是什么？", placeholder: "报错 / 行为异常" },
      { id: "expect", label: "期望行为？", placeholder: "应该怎样" },
      { id: "tried", label: "已尝试？", placeholder: "查过日志、重启…" },
      { id: "context", label: "环境/版本/相关代码片段", placeholder: "可选" },
    ],
    compose: (v) =>
      [
        "请帮我排查问题：",
        `现象：${v.symptom ?? ""}`,
        `期望：${v.expect ?? ""}`,
        `已尝试：${v.tried ?? ""}`,
        `环境与上下文：${v.context ?? ""}`,
        "请给出最可能原因与下一步验证步骤。",
      ].join("\n"),
  },
  {
    id: "tech-explain-code",
    category: "技术开发",
    title: "讲解这段代码",
    description: "读懂逻辑、数据流与边界条件。",
    steps: [
      { id: "lang", label: "语言/框架", placeholder: "例如：TypeScript + React" },
      { id: "code", label: "代码", placeholder: "粘贴代码" },
      { id: "ask", label: "特别想弄清", placeholder: "例如：这段为什么这样写 / 有没有坑" },
    ],
    compose: (v) =>
      [
        "请解释代码（先总览再细节，标出风险与可改进点）：",
        `技术栈：${v.lang ?? ""}`,
        `关注点：${v.ask ?? ""}`,
        "代码：",
        "```",
        v.code ?? "",
        "```",
      ].join("\n"),
  },
  {
    id: "tech-system-design",
    category: "技术开发",
    title: "系统设计提问",
    description: "从需求到模块边界、数据与权衡。",
    steps: [
      { id: "product", label: "要做什么系统？", placeholder: "一句话" },
      { id: "scale", label: "规模与约束", placeholder: "用户量、延迟、成本、必须用的技术" },
      { id: "focus", label: "想深入的部分", placeholder: "存储 / 一致性 / 鉴权 / 可观测性" },
      { id: "level", label: "回答深度", placeholder: "面试级概览 / 可落地草案" },
    ],
    compose: (v) =>
      [
        "请协助系统设计讨论：",
        `系统：${v.product ?? ""}`,
        `规模与约束：${v.scale ?? ""}`,
        `重点：${v.focus ?? ""}`,
        `深度：${v.level ?? ""}`,
        "输出：需求澄清问题、架构草图（文字）、关键组件、数据模型要点、权衡与风险。",
      ].join("\n"),
  },
  {
    id: "tech-compare",
    category: "技术开发",
    title: "技术选型对比",
    description: "多方案对比维度与推荐场景。",
    steps: [
      { id: "scene", label: "使用场景", placeholder: "例如：桌面客户端 UI" },
      { id: "options", label: "候选方案", placeholder: "例如：Electron / Tauri / Flutter" },
      { id: "criteria", label: "看重什么", placeholder: "包体积、生态、团队技能、性能" },
      { id: "deadline", label: "时间与人力", placeholder: "可选" },
    ],
    compose: (v) =>
      [
        "请做技术选型对比：",
        `场景：${v.scene ?? ""}`,
        `候选：${v.options ?? ""}`,
        `评价维度：${v.criteria ?? ""}`,
        `时间与人力：${v.deadline ?? ""}`,
        "输出：对比表、适用/不适用、推荐与迁移成本提示。",
      ].join("\n"),
  },
  {
    id: "tech-learn-path",
    category: "技术开发",
    title: "学新技术路线图",
    description: "从零到能动手的阶段任务与项目练习。",
    steps: [
      { id: "topic", label: "想学什么", placeholder: "例如：Rust / LLM 应用 / 前端工程化" },
      { id: "background", label: "已有基础", placeholder: "例如：会 Python，无系统编程" },
      { id: "goal", label: "多久达成什么", placeholder: "例如：4 周做出小工具" },
      { id: "weekly", label: "每周可投入", placeholder: "例如：10 小时" },
    ],
    compose: (v) =>
      [
        "请制定技术学习路线（可执行、带小项目）：",
        `主题：${v.topic ?? ""}`,
        `基础：${v.background ?? ""}`,
        `目标：${v.goal ?? ""}`,
        `每周时长：${v.weekly ?? ""}`,
        "输出：阶段目标、资源类型建议、每周任务、检验标准、常见弯路。",
      ].join("\n"),
  },
  {
    id: "tech-api",
    category: "技术开发",
    title: "API / 接口设计",
    description: "资源、错误码、鉴权与示例请求。",
    steps: [
      { id: "feature", label: "功能/业务", placeholder: "例如：会话附件上传" },
      { id: "clients", label: "调用方", placeholder: "Web / 移动 / 内部服务" },
      { id: "constraints", label: "约束", placeholder: "鉴权、幂等、文件大小…" },
      { id: "style", label: "风格偏好", placeholder: "REST / RPC；要不要 OpenAPI 草稿" },
    ],
    compose: (v) =>
      [
        "请设计接口草案：",
        `功能：${v.feature ?? ""}`,
        `调用方：${v.clients ?? ""}`,
        `约束：${v.constraints ?? ""}`,
        `风格：${v.style ?? "REST/JSON"}`,
        "输出：资源与路径、请求/响应示例、错误码、鉴权注意、边界情况。",
      ].join("\n"),
  },

  // —— 产品与职场 ——
  {
    id: "pm-prd",
    category: "产品与职场",
    title: "需求/PRD 提问",
    description: "把模糊需求问清楚并结构化。",
    steps: [
      { id: "feature", label: "功能名", placeholder: "一句话" },
      { id: "user", label: "用户与场景", placeholder: "谁在什么情况下用" },
      { id: "metric", label: "成功怎么衡量", placeholder: "可选指标" },
      { id: "scope", label: "已知范围外", placeholder: "明确不做的" },
    ],
    compose: (v) =>
      [
        "请帮我整理成可评审的需求说明，并先列出还需确认的问题：",
        `功能：${v.feature ?? ""}`,
        `用户与场景：${v.user ?? ""}`,
        `成功指标：${v.metric ?? ""}`,
        `范围外：${v.scope ?? ""}`,
        "输出：背景、用户故事、主流程、边界、验收标准、开放问题。",
      ].join("\n"),
  },
  {
    id: "career-interview",
    category: "产品与职场",
    title: "面试准备",
    description: "岗位匹配、可能问答与 STAR 练习。",
    steps: [
      { id: "role", label: "目标岗位", placeholder: "例如：后端实习 / 产品助理" },
      { id: "jd", label: "JD 要点", placeholder: "粘贴或概括要求" },
      { id: "exp", label: "我的经历", placeholder: "项目、课程、实习亮点" },
      { id: "worry", label: "最担心的问题", placeholder: "例如：手写算法 / 项目深度" },
    ],
    compose: (v) =>
      [
        "请帮我做面试准备：",
        `岗位：${v.role ?? ""}`,
        `JD 要点：${v.jd ?? ""}`,
        `我的经历：${v.exp ?? ""}`,
        `担心点：${v.worry ?? ""}`,
        "输出：匹配分析、可能问答、STAR 故事提纲、反问面试官清单。",
      ].join("\n"),
  },
  {
    id: "career-resume",
    category: "产品与职场",
    title: "简历项目改写",
    description: "量化成果、动词开头、匹配岗位关键词。",
    steps: [
      { id: "role", label: "投递方向", placeholder: "岗位类型" },
      { id: "raw", label: "原项目描述", placeholder: "粘贴现有条目" },
      { id: "impact", label: "可量化结果", placeholder: "性能、人数、完成度…" },
    ],
    compose: (v) =>
      [
        "请改写简历项目描述（真诚、可核验，不虚构）：",
        `投递方向：${v.role ?? ""}`,
        `可量化信息：${v.impact ?? ""}`,
        `原文：\n${v.raw ?? ""}`,
        "给出 2～3 个版本（简洁 / 技术向 / 成果向）。",
      ].join("\n"),
  },

  // —— 写作与营销 ——
  {
    id: "write-polish",
    category: "写作与营销",
    title: "润色改写请求",
    description: "保持原意，调语气与清晰度。",
    steps: [
      { id: "tone", label: "目标语气", placeholder: "专业 / 口语 / 正式邮件" },
      { id: "draft", label: "原文", placeholder: "粘贴" },
      { id: "must", label: "必须保留", placeholder: "术语、数据、承诺…" },
    ],
    compose: (v) =>
      [
        "请润色以下文字，保持原意：",
        `语气：${v.tone ?? ""}`,
        `必须保留：${v.must ?? ""}`,
        `原文：\n${v.draft ?? ""}`,
        "输出润色版 + 不超过 5 条修改要点。",
      ].join("\n"),
  },
  {
    id: "mkt-copy",
    category: "写作与营销",
    title: "营销文案 brief",
    description: "多版本标题与 CTA。",
    steps: [
      { id: "product", label: "产品/活动", placeholder: "名称 + 一句话卖点" },
      { id: "audience", label: "受众", placeholder: "谁、痛点" },
      { id: "channel", label: "渠道", placeholder: "朋友圈 / 详情页 / 邮件" },
      { id: "ban", label: "禁用表述", placeholder: "夸张收益、医疗承诺等" },
    ],
    compose: (v) =>
      [
        "请按 brief 写营销文案（避免虚假承诺）：",
        `产品：${v.product ?? ""}`,
        `受众：${v.audience ?? ""}`,
        `渠道：${v.channel ?? ""}`,
        `禁用：${v.ban ?? ""}`,
        "输出 3 版（专业/活泼/紧迫），每版含标题、正文、CTA。",
      ].join("\n"),
  },

  // —— 其他行业参考 ——
  {
    id: "legal-brief",
    category: "其他参考",
    title: "合同要点梳理（参考）",
    description: "仅学习参考，不构成法律意见。",
    steps: [
      { id: "text", label: "条款或摘要", placeholder: "粘贴需梳理的内容" },
      { id: "worry", label: "最关心的风险", placeholder: "违约 / 保密 / 付款…" },
    ],
    compose: (v) =>
      [
        "【免责】仅供学习参考，不构成法律意见或代理。请提醒咨询持证律师。",
        `关注点：${v.worry ?? ""}`,
        `文本：\n${v.text ?? ""}`,
        "请输出：关键义务、风险点、建议确认问题清单。",
      ].join("\n"),
  },
  {
    id: "health-edu",
    category: "其他参考",
    title: "健康科普提问（非诊疗）",
    description: "一般知识向；不能替代就医。",
    steps: [
      { id: "topic", label: "想了解的主题", placeholder: "例如：如何科学补水" },
      { id: "context", label: "背景（非诊断）", placeholder: "一般兴趣 / 课程作业" },
    ],
    compose: (v) =>
      [
        "【重要】非诊断、非处方；有不适请就医。请用谨慎科普语气回答。",
        `主题：${v.topic ?? ""}`,
        `背景：${v.context ?? ""}`,
        "说明：是什么、常见相关因素、一般生活建议、何时应就医；避免恐吓与绝对化。",
      ].join("\n"),
  },
];

type Props = {
  open: boolean;
  onClose: () => void;
  onSubmit: (composed: string, title: string) => void;
  labels: {
    title: string;
    next: string;
    back: string;
    start: string;
    cancel: string;
    pick: string;
  };
};

export function AskWizard({ open, onClose, onSubmit, labels }: Props) {
  const { messages: m } = usePrefs();
  const [wizardId, setWizardId] = useState<string | null>(null);
  const [step, setStep] = useState(0);
  const [values, setValues] = useState<Record<string, string>>({});
  const [q, setQ] = useState("");

  const wizard = useMemo(
    () => BUILTIN_WIZARDS.find((w) => w.id === wizardId) ?? null,
    [wizardId],
  );

  const filtered = useMemo(() => {
    const needle = q.trim().toLowerCase();
    if (!needle) return BUILTIN_WIZARDS;
    return BUILTIN_WIZARDS.filter((w) =>
      `${w.category} ${w.title} ${w.description}`.toLowerCase().includes(needle),
    );
  }, [q]);

  const grouped = useMemo(() => {
    const map = new Map<string, WizardDef[]>();
    for (const w of filtered) {
      const list = map.get(w.category) ?? [];
      list.push(w);
      map.set(w.category, list);
    }
    return [...map.entries()];
  }, [filtered]);

  if (!open) return null;

  function reset() {
    setWizardId(null);
    setStep(0);
    setValues({});
    setQ("");
  }

  function handleClose() {
    reset();
    onClose();
  }

  return (
    <div
      className="wizard-overlay"
      style={{
        position: "fixed",
        inset: 0,
        background: "rgba(15,23,42,0.45)",
        zIndex: 80,
        display: "flex",
        alignItems: "center",
        justifyContent: "center",
        padding: 16,
      }}
      onMouseDown={(e) => {
        if (e.target === e.currentTarget) handleClose();
      }}
    >
      <div
        className="wizard-panel"
        style={{
          background: "var(--bg, #fff)",
          borderRadius: 12,
          maxWidth: 520,
          width: "100%",
          maxHeight: "min(88vh, 720px)",
          padding: 20,
          boxShadow: "0 12px 40px rgba(0,0,0,0.18)",
          display: "flex",
          flexDirection: "column",
          minHeight: 0,
        }}
      >
        <h2 style={{ marginTop: 0 }}>{labels.title}</h2>
        {!wizard ? (
          <>
            <p className="sub" style={{ marginBottom: 8 }}>
              {labels.pick}
            </p>
            <input
              type="search"
              className="wizard-search"
              placeholder={m.pages.wizardSearchPlaceholder}
              value={q}
              onChange={(e) => setQ(e.target.value)}
              style={{
                width: "100%",
                marginBottom: 10,
                padding: "8px 10px",
                border: "1px solid var(--border)",
                borderRadius: 6,
                font: "inherit",
                background: "var(--bg)",
              }}
            />
            <div
              style={{
                display: "grid",
                gap: 10,
                overflow: "auto",
                flex: 1,
                minHeight: 0,
                paddingRight: 4,
              }}
            >
              {grouped.length === 0 ? (
                <p className="empty-hint">{m.pages.pickerNoMatch}</p>
              ) : (
                grouped.map(([cat, list]) => (
                  <div key={cat}>
                    <div
                      style={{
                        fontSize: 11,
                        fontWeight: 600,
                        letterSpacing: "0.04em",
                        textTransform: "uppercase",
                        color: "var(--text-muted)",
                        margin: "4px 0 6px",
                      }}
                    >
                      {cat}
                    </div>
                    <div style={{ display: "grid", gap: 6 }}>
                      {list.map((w) => (
                        <button
                          key={w.id}
                          type="button"
                          className="btn"
                          style={{ textAlign: "left", padding: "10px 12px" }}
                          onClick={() => {
                            setWizardId(w.id);
                            setStep(0);
                            setValues({});
                          }}
                        >
                          <strong>{w.title}</strong>
                          <div style={{ fontSize: 13, opacity: 0.75 }}>
                            {w.description}
                          </div>
                        </button>
                      ))}
                    </div>
                  </div>
                ))
              )}
            </div>
            <div style={{ marginTop: 16, textAlign: "right" }}>
              <button type="button" className="btn" onClick={handleClose}>
                {labels.cancel}
              </button>
            </div>
          </>
        ) : (
          <>
            <p className="sub">
              {wizard.category} · {wizard.title} · {step + 1}/
              {wizard.steps.length}
            </p>
            <div className="field">
              <label htmlFor="wiz-step">{wizard.steps[step]!.label}</label>
              <textarea
                id="wiz-step"
                rows={4}
                value={values[wizard.steps[step]!.id] ?? ""}
                placeholder={wizard.steps[step]!.placeholder}
                onChange={(e) =>
                  setValues((v) => ({
                    ...v,
                    [wizard.steps[step]!.id]: e.target.value,
                  }))
                }
                style={{ width: "100%" }}
              />
            </div>
            <div
              style={{
                marginTop: 16,
                display: "flex",
                gap: 8,
                justifyContent: "flex-end",
              }}
            >
              <button type="button" className="btn" onClick={handleClose}>
                {labels.cancel}
              </button>
              {step > 0 ? (
                <button
                  type="button"
                  className="btn"
                  onClick={() => setStep((s) => s - 1)}
                >
                  {labels.back}
                </button>
              ) : (
                <button
                  type="button"
                  className="btn"
                  onClick={() => setWizardId(null)}
                >
                  {labels.back}
                </button>
              )}
              {step < wizard.steps.length - 1 ? (
                <button
                  type="button"
                  className="btn primary"
                  onClick={() => setStep((s) => s + 1)}
                >
                  {labels.next}
                </button>
              ) : (
                <button
                  type="button"
                  className="btn primary"
                  onClick={() => {
                    const composed = wizard.compose(values).trim();
                    if (!composed) return;
                    onSubmit(composed, wizard.title);
                    reset();
                  }}
                >
                  {labels.start}
                </button>
              )}
            </div>
          </>
        )}
      </div>
    </div>
  );
}
