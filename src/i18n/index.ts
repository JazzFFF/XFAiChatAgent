import type { Locale } from "./types";

export type Messages = {
  brand: string;
  nav: {
    chat: string;
    allChats: string;
    folders: string;
    promptsSection: string;
    prompts: string;
    characters: string;
    modelsSection: string;
    models: string;
    plugins: string;
    settingsSection: string;
    settings: string;
    team: string;
    later: string;
    roadmap: string;
  };
  menu: {
    file: string;
    edit: string;
    chat: string;
    model: string;
    plugin: string;
    view: string;
    help: string;
  };
  table: {
    search: string;
    viewTable: string;
    viewCards: string;
    selected: string;
    deleteSelected: string;
    deleteConfirm: string;
    total: string;
    perPage: string;
    empty: string;
  };
  pin: {
    newChat: string;
    stop: string;
    exportMd: string;
    lang: string;
  };
  layout: {
    collapseNav: string;
    expandNav: string;
    collapseList: string;
    expandList: string;
    collapseInspector: string;
    expandInspector: string;
    enterFocus: string;
    exitFocus: string;
  };
  shell: {
    closeConfirm: string;
    menuImport: string;
    menuExportMd: string;
    menuSettings: string;
    menuSearchChats: string;
    menuCycleTheme: string;
  };
  pages: {
    chatTitle: string;
    chatSub: string;
    onboardingTitle: string;
    onboardingSub: string;
    onboardingLead: string;
    onboardingStep1Title: string;
    onboardingStep1Desc: string;
    onboardingStep2Title: string;
    onboardingStep2Desc: string;
    onboardingStep3Title: string;
    onboardingStep3Desc: string;
    onboardingCta: string;
    onboardingLater: string;
    onboardingFoot: string;
    modelsTitle: string;
    modelsSub: string;
    msStep1: string;
    msStep1Hint: string;
    msStep2: string;
    msStep2Hint: string;
    msStep3: string;
    msStep3Hint: string;
    provider: string;
    timeoutSecs: string;
    displayName: string;
    apiKey: string;
    keyMasked: string;
    keyPlaceholder: string;
    keyPlaceholderReplace: string;
    show: string;
    hide: string;
    getApiKey: string;
    clearKey: string;
    openCatalog: string;
    searchModels: string;
    refreshModels: string;
    noModelsYet: string;
    useModel: string;
    savedProviders: string;
    backOnboarding: string;
    testConnection: string;
    save: string;
    enterChat: string;
    promptsTitle: string;
    promptsSub: string;
    settingsTitle: string;
    settingsSub: string;
    theme: string;
    themeSystem: string;
    themeLight: string;
    themeDark: string;
    language: string;
    appearanceSection: string;
    rigorousSection: string;
    rigorousHint: string;
    rigorousEnable: string;
    rigorousSave: string;
    rigorousChatHint: string;
    rigorousSearchHint: string;
    dataSection: string;
    dataDir: string;
    vaultHint: string;
    backupHint: string;
    backupExport: string;
    backupRestore: string;
    backupRestoreConfirm: string;
    backupDone: string;
    restoreDone: string;
    uninstallHint: string;
    retry: string;
    contextTrimmed: string;
    needModel: string;
    importChat: string;
    importChatgpt: string;
    importHistory: string;
    importHistoryHint: string;
    importHistoryDone: string;
    importHistorySkipped: string;
    exportLabel: string;
    exportMdOpt: string;
    exportJsonOpt: string;
    exportPdfOpt: string;
    exportPdfHint: string;
    newChatBtn: string;
    saveParams: string;
    summaryTitle: string;
    summarizeBtn: string;
    summarizing: string;
    summaryEmpty: string;
    summaryInstructionLabel: string;
    summaryInstructionPlaceholder: string;
    summaryInstructionHint: string;
    summaryCopy: string;
    summaryCopied: string;
    branchBtn: string;
    branchPrompt: string;
    askWizard: string;
    wizardTitle: string;
    wizardPick: string;
    wizardNext: string;
    wizardBack: string;
    wizardStart: string;
    wizardCancel: string;
    wizardSearchPlaceholder: string;
    attachBtn: string;
    searchWeb: string;
    searchSection: string;
    searchHint: string;
    searchProvider: string;
    searchApiKey: string;
    searchEndpoint: string;
    saveSearch: string;
    searchSaved: string;
    voiceStart: string;
    voiceStop: string;
    voiceWorking: string;
    sttSection: string;
    sttHint: string;
    sttEndpoint: string;
    sttApiKey: string;
    sttModel: string;
    saveStt: string;
    searchChats: string;
    allFolders: string;
    newFolder: string;
    allTags: string;
    newTag: string;
    editTags: string;
    newTagPrompt: string;
    editTagsHint: string;
    noTagsYet: string;
    emptySearch: string;
    emptyFolder: string;
    moveToFolder: string;
    noFolder: string;
    pin: string;
    rename: string;
    del: string;
    loading: string;
    insertPromptHint: string;
    shortcutsSection: string;
    shortcutSend: string;
    shortcutNewChat: string;
    shortcutSearch: string;
    shortcutStop: string;
    shortcutLocale: string;
    backToChat: string;
    about: string;
    aboutBody: string;
    placeholder: string;
    speakBtn: string;
    pluginsSection: string;
    pluginsHint: string;
    pluginsEmpty: string;
    pluginImportBtn: string;
    pluginImportHint: string;
    pluginImportPrompt: string;
    pluginImportOk: string;
    pluginDeleteBtn: string;
    pluginDeleteConfirm: string;
    convPluginsTitle: string;
    convPluginsHint: string;
    convPluginsInherit: string;
    convPluginsOn: string;
    convPluginsOff: string;
    convPluginsInheritHint: string;
    convPluginsOnHint: string;
    convPluginsOffHint: string;
    convPluginsEffectiveOn: string;
    convPluginsEffectiveOff: string;
    pluginDescCurrentTime: string;
    pluginDescHttpGet: string;
    pluginDescCalc: string;
    pluginDescUuid: string;
    pluginDescJson: string;
    pluginDescWebSearch: string;
    pluginDescCustom: string;
    inspectorTab: string;
    inspectorModel: string;
    inspectorModelRef: string;
    inspectorGeneration: string;
    inspectorTemp: string;
    inspectorSelectModel: string;
    inspectorOptional: string;
    inspectorPanelHint: string;
    inspectorModelHint: string;
    inspectorPresetLabel: string;
    inspectorPresetPrecise: string;
    inspectorPresetBalanced: string;
    inspectorPresetCreative: string;
    inspectorPresetCustom: string;
    inspectorPresetPreciseHint: string;
    inspectorPresetBalancedHint: string;
    inspectorPresetCreativeHint: string;
    inspectorTempHint: string;
    inspectorTopP: string;
    inspectorTopPHint: string;
    inspectorTopK: string;
    inspectorTopKHint: string;
    inspectorFreq: string;
    inspectorFreqHint: string;
    inspectorPres: string;
    inspectorPresHint: string;
    inspectorMaxTokens: string;
    inspectorMaxTokensHint: string;
    inspectorCtx: string;
    inspectorCtxHint: string;
    inspectorAdvanced: string;
    inspectorAdvancedHide: string;
    promptPick: string;
    promptInsert: string;
    characterPick: string;
    characterApply: string;
    promptSearchPlaceholder: string;
    characterSearchPlaceholder: string;
    pickerNoMatch: string;
    promptRecommendedRole: string;
    promptRecommendedHint: string;
    sendBtn: string;
    stopBtn: string;
    charactersTitle: string;
    charactersSub: string;
    tabPrompts: string;
    tabCharacters: string;
    newPrompt: string;
    newCharacter: string;
    editPrompt: string;
    editCharacter: string;
    colTitle: string;
    colCategory: string;
    colVariables: string;
    colUpdated: string;
    colActions: string;
    colName: string;
    colSystemPrompt: string;
    actionPreview: string;
    actionEdit: string;
    actionDelete: string;
    actionSave: string;
    actionCancel: string;
    searchPrompts: string;
    searchCharacters: string;
    allCategories: string;
    clearCategory: string;
    uncategorized: string;
    promptsEmpty: string;
    promptsNoMatch: string;
    charactersEmpty: string;
    charactersNoMatch: string;
    promptTitleRequired: string;
    charNameRequired: string;
    promptSaved: string;
    characterSaved: string;
    promptBodyLabel: string;
    builtinBadge: string;
    lockTitle: string;
    lockSub: string;
    lockPassword: string;
    lockUnlock: string;
    lockWrong: string;
    lockSection: string;
    lockEnabled: string;
    lockDisabled: string;
    lockConfirm: string;
    lockSet: string;
    lockClear: string;
    lockTooShort: string;
    lockMismatch: string;
    lockSetOk: string;
    lockCleared: string;
    localApiSection: string;
    localApiHint: string;
    localApiPort: string;
    localApiBind: string;
    localApiBindLoopback: string;
    localApiBindLan: string;
    localApiLanWarn: string;
    localApiLanConfirm: string;
    localApiToken: string;
    localApiTokenRegen: string;
    localApiTokenRegenOk: string;
    localApiEnable: string;
    localApiDisable: string;
    localApiOn: string;
    localApiOff: string;
  };
  errors: {
    fallbackDetail: string;
    retry: string;
    codes: {
      VALIDATION: string;
      NOT_FOUND: string;
      IO: string;
      DB: string;
      NETWORK: string;
      AUTH: string;
      VAULT: string;
      PARSE: string;
      CANCELLED: string;
      NO_PROVIDER: string;
      INTERNAL: string;
    };
  };
};

const zh: Messages = {
  brand: "XFAi Chat",
  nav: {
    chat: "聊天",
    allChats: "全部会话",
    folders: "文件夹",
    promptsSection: "提示与角色",
    prompts: "提示词库",
    characters: "AI 角色",
    modelsSection: "模型与插件",
    models: "模型连接",
    plugins: "插件中心",
    settingsSection: "设置",
    settings: "通用设置",
    team: "团队白标",
    later: "后期",
    roadmap: "路线图",
  },
  menu: {
    file: "文件",
    edit: "编辑",
    chat: "会话",
    model: "模型",
    plugin: "插件",
    view: "视图",
    help: "帮助",
  },
  table: {
    search: "搜索…",
    viewTable: "表格",
    viewCards: "卡片",
    selected: "已选",
    deleteSelected: "删除所选",
    deleteConfirm: "确定删除 {n} 项？",
    total: "共 {n} 条",
    perPage: "每页",
    empty: "暂无数据",
  },
  pin: {
    newChat: "新会话",
    stop: "停止生成",
    exportMd: "导出 MD",
    lang: "中 / EN",
  },
  layout: {
    collapseNav: "收起导航",
    expandNav: "展开导航",
    collapseList: "收起会话",
    expandList: "展开会话",
    collapseInspector: "收起参数",
    expandInspector: "展开参数",
    enterFocus: "专注聊天",
    exitFocus: "恢复侧栏",
  },
  shell: {
    closeConfirm: "仍有内容正在生成。确认后将停止生成并退出。",
    menuImport: "导入会话…",
    menuExportMd: "导出 Markdown…",
    menuSettings: "设置…",
    menuSearchChats: "搜索会话",
    menuCycleTheme: "切换主题",
  },
  pages: {
    chatTitle: "全部会话",
    chatSub: "配置模型后即可开始多轮对话。本期 M1：应用壳已就绪。",
    onboardingTitle: "先连接一个模型",
    onboardingSub: "本机保存会话与密钥。",
    onboardingLead:
      "本机保存会话与密钥。对话内容只会发往你配置的 API 或本地 Ollama。",
    onboardingStep1Title: "选择供应商",
    onboardingStep1Desc: "OpenAI 兼容 / DeepSeek / OpenRouter / Ollama",
    onboardingStep2Title: "填入 API Key",
    onboardingStep2Desc: "加密存储；界面仅显示掩码。",
    onboardingStep3Title: "测试连通",
    onboardingStep3Desc: "成功后再进入聊天，避免半配置状态。",
    onboardingCta: "开始配置模型",
    onboardingLater: "稍后再说（只读浏览）",
    onboardingFoot: "空态：尚无会话 · 发送将被拦截并带回此引导",
    modelsTitle: "模型连接",
    modelsSub: "三步：连接供应商 → 确认当前模型 → 从推荐/目录挑选。密钥不明文回显。",
    msStep1: "① 连接",
    msStep1Hint: "多厂商切换；可改 Base URL 与超时。",
    msStep2: "② 当前模型",
    msStep2Hint: "可手改完整 model ID；与会话切换联动。",
    msStep3: "③ 挑选",
    msStep3Hint: "先推荐卡，再打开完整目录。",
    provider: "供应商",
    timeoutSecs: "请求超时（秒）",
    displayName: "显示名称",
    apiKey: "API Key",
    keyMasked: "已保存 · 掩码",
    keyPlaceholder: "粘贴 API Key",
    keyPlaceholderReplace: "留空保留原 Key，或粘贴新 Key 替换",
    show: "显示",
    hide: "隐藏",
    getApiKey: "获取 API Key",
    clearKey: "清除 Key",
    openCatalog: "打开完整目录",
    searchModels: "搜索模型名…",
    refreshModels: "刷新列表",
    noModelsYet: "暂无模型 — 先测通并刷新列表",
    useModel: "选用",
    savedProviders: "已保存的供应商",
    backOnboarding: "返回引导",
    testConnection: "测试连通",
    save: "保存",
    enterChat: "进入聊天",
    promptsTitle: "提示词库",
    promptsSub: "含多行业内置模板（可改可删）；也可自建。聊天页可用 Prompt→Insert / Character→Apply。",
    settingsTitle: "通用设置",
    settingsSub: "主题 · 语言 · 数据目录 · 关于。更改立即生效。",
    theme: "主题",
    themeSystem: "跟随系统",
    themeLight: "浅色",
    themeDark: "深色",
    language: "界面语言",
    appearanceSection: "外观与语言",
    rigorousSection: "严谨回答（防幻觉）",
    rigorousHint:
      "开启后，每次对话会自动附加系统约束：不确定就直说、禁止编造出处与数据。不能保证零幻觉，但可降低胡编概率。建议同时勾选「网页搜索」核对事实。",
    rigorousEnable: "启用严谨回答模式（默认开）",
    rigorousSave: "保存",
    rigorousChatHint: "严谨模式已开",
    rigorousSearchHint: "建议勾选网页搜索以核对事实",
    dataSection: "数据与安全",
    dataDir: "数据目录（只读）",
    vaultHint: "API Key 使用本机加密存储，不会上传到自有云。",
    backupHint:
      "备份建议：导出 ZIP 全库（不含 API Key），或导出 Markdown/JSON。云同步为本期后能力。",
    backupExport: "导出全库 ZIP…",
    backupRestore: "从 ZIP 恢复…",
    backupRestoreConfirm:
      "将用备份覆盖当前本地数据库（会话/模型元数据等）。API Key 仍在本机 vault，不会从 ZIP 恢复。是否继续？",
    backupDone: "备份已保存：",
    restoreDone: "已从备份恢复。",
    uninstallHint:
      "卸载应用不会删除你在第三方模型服务商处的账号与云端数据；本机库文件是否保留取决于系统卸载方式。",
    retry: "重试",
    contextTrimmed: "上下文超限：已裁剪较早消息后再发送。",
    needModel: "请先在模型设置中选择模型。",
    importChat: "导入",
    importChatgpt: "导入 ChatGPT…",
    importHistory: "导入历史",
    importHistoryHint:
      "支持 ChatGPT / Claude / 本应用 / Chatbox / DeepSeek 类 / 通用 JSON / Markdown",
    importHistoryDone: "已导入 {n} 个会话（识别为 {format}）",
    importHistorySkipped: "跳过 {n}",
    exportLabel: "导出",
    exportMdOpt: "会话 Markdown…",
    exportJsonOpt: "会话 JSON…",
    exportPdfOpt: "可打印 HTML（PDF）…",
    exportPdfHint:
      "已保存可打印 HTML。用浏览器打开后按 Ctrl+P →「另存为 PDF」即可（中文安全）。",
    newChatBtn: "新会话",
    saveParams: "保存参数",
    summaryTitle: "会话总结",
    summarizeBtn: "生成总结",
    summarizing: "总结中…",
    summaryEmpty: "暂无总结。",
    summaryInstructionLabel: "总结侧重（可选）",
    summaryInstructionPlaceholder:
      "例如：只提炼待办与负责人；或：给老板看的一页纸决策摘要",
    summaryInstructionHint:
      "留空则按默认策略（主题 / 结论 / 未决 / 待办）。描述会按会话保存，下次打开仍在。",
    summaryCopy: "复制",
    summaryCopied: "已复制",
    branchBtn: "从此分叉…",
    branchPrompt: "在此消息下开新枝，输入用户内容：",
    askWizard: "提问向导",
    wizardTitle: "提问向导",
    wizardPick: "选择一个向导：",
    wizardNext: "下一步",
    wizardBack: "上一步",
    wizardStart: "生成并开聊",
    wizardCancel: "取消",
    wizardSearchPlaceholder: "搜索向导（学段、科目、排错…）",
    attachBtn: "附件",
    searchWeb: "网页搜索",
    searchSection: "网页搜索",
    searchHint: "聊天勾选「网页搜索」时，先检索再回答。默认 DuckDuckGo（无需 Key）；Tavily 需填 API Key。",
    searchProvider: "提供商",
    searchApiKey: "API Key",
    searchEndpoint: "自定义 Endpoint（可选）",
    saveSearch: "保存搜索设置",
    searchSaved: "已保存",
    voiceStart: "语音",
    voiceStop: "停止录音",
    voiceWorking: "转写中…",
    sttSection: "语音输入（Whisper）",
    sttHint:
      "Composer 麦克风：录音后上传到 OpenAI 兼容 /audio/transcriptions。需配置 Endpoint 与 API Key（例如 https://api.openai.com/v1/audio/transcriptions）。",
    sttEndpoint: "Transcription Endpoint",
    sttApiKey: "STT API Key",
    sttModel: "模型（默认 whisper-1）",
    saveStt: "保存语音设置",
    searchChats: "搜索会话…",
    allFolders: "全部文件夹",
    newFolder: "新建文件夹",
    allTags: "全部标签",
    newTag: "新建标签",
    editTags: "标签",
    newTagPrompt: "标签名称",
    editTagsHint: "输入标签名（逗号分隔）；可新建不存在的名称",
    noTagsYet: "请先新建标签",
    emptySearch: "无匹配会话。",
    emptyFolder: "此文件夹暂无会话。",
    moveToFolder: "移到文件夹",
    noFolder: "（无文件夹）",
    pin: "钉选",
    rename: "重命名",
    del: "删除",
    loading: "加载中…",
    insertPromptHint: "请先选择提示词",
    shortcutsSection: "快捷键（节选）",
    shortcutSend: "发送消息",
    shortcutNewChat: "新建会话",
    shortcutSearch: "搜索会话",
    shortcutStop: "停止生成",
    shortcutLocale: "切换语言",
    backToChat: "← 返回聊天",
    about: "关于",
    aboutBody: "XFAi Chat · v0.1.0",
    placeholder: "暂无内容。",
    speakBtn: "朗读",
    pluginsSection: "插件",
    pluginsHint:
      "启用后，发送消息前最多 2 轮工具调用（current_time / http_get / calc / uuid_gen / json_format / web_search），再进入流式回答。可在聊天侧栏按会话覆盖。",
    pluginsEmpty: "暂无插件。",
    pluginImportBtn: "导入自定义插件 JSON",
    pluginImportHint:
      '格式示例：{"id":"my_http","name":"My HTTP","kind":"http_get","config":{"allowlist":["api.github.com"]},"enabled":false}',
    pluginImportPrompt: "粘贴插件 JSON：",
    pluginImportOk: "已导入插件",
    pluginDeleteBtn: "删除",
    pluginDeleteConfirm: "删除自定义插件",
    convPluginsTitle: "插件（本会话）",
    convPluginsHint:
      "这些是 AI 在回答前可调用的小工具（算数、搜网页等）。平时选「继承全局」即可；只有本会话想例外时，再强制开/关。全局总开关在「模型与插件」页。",
    convPluginsInherit: "继承全局",
    convPluginsOn: "强制开",
    convPluginsOff: "强制关",
    convPluginsInheritHint: "跟「模型与插件」页里的全局开关一致，本会话不单独改。",
    convPluginsOnHint: "本会话一定启用，即使全局是关的。",
    convPluginsOffHint: "本会话一定不用，即使全局是开的。",
    convPluginsEffectiveOn: "当前生效：可用",
    convPluginsEffectiveOff: "当前生效：不可用",
    pluginDescCurrentTime: "让 AI 查询现在的日期与时间，避免瞎猜「今天几号」。",
    pluginDescHttpGet: "按白名单域名发起只读网页 GET，用于拉取公开接口/页面片段。",
    pluginDescCalc: "安全计算加减乘除等表达式，减少心算或口算出错。",
    pluginDescUuid: "生成随机 UUID，适合当临时 ID、测试数据。",
    pluginDescJson: "美化或压缩 JSON 文本，方便整理接口数据。",
    pluginDescWebSearch: "按设置里的搜索源检索网页摘要，回答更有依据（仍可能不准，需核对）。",
    pluginDescCustom: "自定义工具：按导入时的类型在对话中调用。",
    inspectorTab: "参数",
    inspectorModel: "模型",
    inspectorModelRef: "当前会话模型",
    inspectorGeneration: "回答风格",
    inspectorTemp: "温度",
    inspectorSelectModel: "选择…",
    inspectorOptional: "可选",
    inspectorPanelHint: "一般保持默认即可。想改风格用下面三档；高级参数多数情况不用动。",
    inspectorModelHint: "只影响本会话用哪个模型，可随时换。",
    inspectorPresetLabel: "风格预设",
    inspectorPresetPrecise: "精确",
    inspectorPresetBalanced: "平衡",
    inspectorPresetCreative: "创意",
    inspectorPresetCustom: "自定义",
    inspectorPresetPreciseHint: "更稳、少发挥，适合问答、代码、事实核对。",
    inspectorPresetBalancedHint: "日常聊天推荐，稳与灵活折中。",
    inspectorPresetCreativeHint: "更发散，适合头脑风暴、文案灵感。",
    inspectorTempHint: "越高越活泼、越敢发挥；越低越稳、越「死板」。常见 0.2～1.0。",
    inspectorTopP: "候选范围 topP",
    inspectorTopPHint: "从概率最高的一部分词里抽样。一般保持 1；与温度一起调时别同时极端。",
    inspectorTopK: "候选个数 topK",
    inspectorTopKHint: "只考虑前 K 个最可能的词。留空=不限制；本地模型偶用。",
    inspectorFreq: "少重复用词",
    inspectorFreqHint: "值越大越少重复相同用词。一般 0；范围约 -2～2。",
    inspectorPres: "少翻旧话题",
    inspectorPresHint: "值越大越少反复同一话题。一般 0；范围约 -2～2。",
    inspectorMaxTokens: "最长回答",
    inspectorMaxTokensHint: "单次回答大约最多多少 token。留空用服务商默认；太小会截断。",
    inspectorCtx: "上下文长度",
    inspectorCtxHint: "带着多少历史消息去聊。太大更费、太小容易「失忆」。常见 4096～8192。",
    inspectorAdvanced: "显示高级参数",
    inspectorAdvancedHide: "收起高级参数",
    promptPick: "提示词…",
    promptInsert: "插入",
    characterPick: "角色…",
    characterApply: "应用",
    promptSearchPlaceholder: "搜索提示词…",
    characterSearchPlaceholder: "搜索角色…",
    pickerNoMatch: "无匹配项",
    promptRecommendedRole: "推荐角色",
    promptRecommendedHint: "推荐角色：{role}（已预选；点「应用」或「插入」时写入本会话）",
    sendBtn: "发送",
    stopBtn: "停止",
    charactersTitle: "AI 角色",
    charactersSub: "可应用到会话的系统人设。",
    tabPrompts: "提示词",
    tabCharacters: "角色",
    newPrompt: "新建提示词",
    newCharacter: "新建角色",
    editPrompt: "编辑提示词",
    editCharacter: "编辑角色",
    colTitle: "标题",
    colCategory: "分类",
    colVariables: "变量",
    colUpdated: "更新时间",
    colActions: "操作",
    colName: "名称",
    colSystemPrompt: "系统提示",
    actionPreview: "预览",
    actionEdit: "编辑",
    actionDelete: "删除",
    actionSave: "保存",
    actionCancel: "取消",
    searchPrompts: "搜索标题 / 分类 / 正文…",
    searchCharacters: "搜索名称 / 系统提示…",
    allCategories: "全部分类",
    clearCategory: "清空分类",
    uncategorized: "未分类",
    promptsEmpty: "暂无提示词。可新建，或使用内置模板。",
    promptsNoMatch: "无匹配提示词。",
    charactersEmpty: "暂无角色。可新建带系统提示的人设。",
    charactersNoMatch: "无匹配角色。",
    promptTitleRequired: "标题不能为空",
    charNameRequired: "名称不能为空",
    promptSaved: "提示词已保存",
    characterSaved: "角色已保存",
    promptBodyLabel: "正文（支持 {{变量}}）",
    builtinBadge: "内置",
    lockTitle: "应用已锁定",
    lockSub: "输入密码以继续（本会话内只需解锁一次）。",
    lockPassword: "密码",
    lockUnlock: "解锁",
    lockWrong: "密码不正确",
    lockSection: "应用锁",
    lockEnabled: "已启用应用锁",
    lockDisabled: "未设置应用锁",
    lockConfirm: "确认密码",
    lockSet: "设置 / 更新密码",
    lockClear: "清除密码",
    lockTooShort: "密码至少 4 位",
    lockMismatch: "两次输入不一致",
    lockSetOk: "应用锁已设置",
    lockCleared: "应用锁已清除",
    localApiSection: "本机 / 局域网 API",
    localApiHint:
      "默认关闭、仅本机。可选绑定 0.0.0.0 供局域网访问；须 Bearer token。路由：GET /health、GET /conversations、POST /chat。含 CORS。",
    localApiPort: "端口",
    localApiBind: "监听地址",
    localApiBindLoopback: "仅本机 (127.0.0.1)",
    localApiBindLan: "局域网 / 全部网卡 (0.0.0.0)",
    localApiLanWarn:
      "警告：绑定 0.0.0.0 后，同一网络内其他设备可访问该端口。请确认防火墙与 token 安全。",
    localApiLanConfirm:
      "将监听 0.0.0.0（局域网可达）。请确保 Bearer token 保密，并检查防火墙。确定继续？",
    localApiToken: "Bearer Token",
    localApiTokenRegen: "重新生成 Token",
    localApiTokenRegenOk: "Token 已重新生成",
    localApiEnable: "启用并监听",
    localApiDisable: "关闭",
    localApiOn: "API 已启用",
    localApiOff: "API 已关闭",
  },
  errors: {
    fallbackDetail: "发生未知错误。",
    retry: "重试",
    codes: {
      VALIDATION: "输入无效",
      NOT_FOUND: "未找到",
      IO: "文件读写失败",
      DB: "数据库错误",
      NETWORK: "网络或模型服务不可用",
      AUTH: "认证失败（请检查 API Key）",
      VAULT: "密钥保管失败",
      PARSE: "数据解析失败",
      CANCELLED: "已取消",
      NO_PROVIDER: "尚未配置模型",
      INTERNAL: "内部错误",
    },
  },
};

const en: Messages = {
  brand: "XFAi Chat",
  nav: {
    chat: "Chat",
    allChats: "All chats",
    folders: "Folders",
    promptsSection: "Prompts & characters",
    prompts: "Prompt library",
    characters: "AI characters",
    modelsSection: "Models & plugins",
    models: "Model setup",
    plugins: "Plugins",
    settingsSection: "Settings",
    settings: "General",
    team: "Team white-label",
    later: "Later",
    roadmap: "Roadmap",
  },
  menu: {
    file: "File",
    edit: "Edit",
    chat: "Chat",
    model: "Model",
    plugin: "Plugin",
    view: "View",
    help: "Help",
  },
  table: {
    search: "Search…",
    viewTable: "Table",
    viewCards: "Cards",
    selected: "Selected",
    deleteSelected: "Delete selected",
    deleteConfirm: "Delete {n} item(s)?",
    total: "{n} total",
    perPage: "Per page",
    empty: "No items yet.",
  },
  pin: {
    newChat: "New chat",
    stop: "Stop",
    exportMd: "Export MD",
    lang: "中 / EN",
  },
  layout: {
    collapseNav: "Hide nav",
    expandNav: "Show nav",
    collapseList: "Hide chats",
    expandList: "Show chats",
    collapseInspector: "Hide params",
    expandInspector: "Show params",
    enterFocus: "Focus chat",
    exitFocus: "Show sidebars",
  },
  shell: {
    closeConfirm:
      "A response is still generating. Confirm to stop generation and quit.",
    menuImport: "Import chat…",
    menuExportMd: "Export Markdown…",
    menuSettings: "Settings…",
    menuSearchChats: "Search chats",
    menuCycleTheme: "Cycle theme",
  },
  pages: {
    chatTitle: "All chats",
    chatSub: "Configure a model to start chatting.",
    onboardingTitle: "Connect a model first",
    onboardingSub: "Keys and chats stay on this device.",
    onboardingLead:
      "Sessions and keys stay on this device. Messages only go to your API or local Ollama.",
    onboardingStep1Title: "Pick a provider",
    onboardingStep1Desc: "OpenAI-compatible / DeepSeek / OpenRouter / Ollama",
    onboardingStep2Title: "Enter API Key",
    onboardingStep2Desc: "Encrypted at rest; UI shows a mask only.",
    onboardingStep3Title: "Test connectivity",
    onboardingStep3Desc: "Enter chat only after a successful test.",
    onboardingCta: "Set up models",
    onboardingLater: "Later (browse read-only)",
    onboardingFoot: "Empty state: no chats yet · send will bring you back here",
    modelsTitle: "Model setup",
    modelsSub:
      "Steps: connect → current model → pick from catalog. Keys are never echoed in full.",
    msStep1: "1. Connect",
    msStep1Hint: "Switch vendors; edit Base URL and timeout.",
    msStep2: "2. Current model",
    msStep2Hint: "Edit the full model ID; links to conversation selection.",
    msStep3: "3. Pick",
    msStep3Hint: "Recommended cards, then full catalog.",
    provider: "Provider",
    timeoutSecs: "Timeout (seconds)",
    displayName: "Display name",
    apiKey: "API Key",
    keyMasked: "saved · masked",
    keyPlaceholder: "Paste API key",
    keyPlaceholderReplace: "Leave blank to keep, or paste a new key",
    show: "Show",
    hide: "Hide",
    getApiKey: "Get API Key",
    clearKey: "Clear key",
    openCatalog: "Open full catalog",
    searchModels: "Search models…",
    refreshModels: "Refresh list",
    noModelsYet: "No models yet — test then refresh",
    useModel: "Use",
    savedProviders: "Saved providers",
    backOnboarding: "Back to onboarding",
    testConnection: "Test connection",
    save: "Save",
    enterChat: "Enter chat",
    promptsTitle: "Prompt library",
    promptsSub:
      "Includes built-in industry starters (editable/deletable). Use Prompt→Insert / Character→Apply in chat.",
    settingsTitle: "General settings",
    settingsSub: "Theme · language · data directory · about. Changes apply immediately.",
    theme: "Theme",
    themeSystem: "System",
    themeLight: "Light",
    themeDark: "Dark",
    language: "Language",
    appearanceSection: "Appearance & language",
    rigorousSection: "Rigorous answers (anti-hallucination)",
    rigorousHint:
      "When on, every chat gets system rules: admit uncertainty, no fabricated citations or data. Not zero-hallucination — reduces fabrication. Prefer enabling Web search for facts.",
    rigorousEnable: "Enable rigorous mode (on by default)",
    rigorousSave: "Save",
    rigorousChatHint: "Rigorous mode on",
    rigorousSearchHint: "Tip: enable Web search to verify facts",
    dataSection: "Data & security",
    dataDir: "Data directory (read-only)",
    vaultHint: "API keys are encrypted on this device and are not uploaded to our cloud.",
    backupHint:
      "Backup tip: export a full-DB ZIP (API keys excluded), or export chats as Markdown/JSON. Cloud sync is later.",
    backupExport: "Export full backup ZIP…",
    backupRestore: "Restore from ZIP…",
    backupRestoreConfirm:
      "This replaces your local database (chats, model metadata, …). API keys stay in the OS vault and are not restored from the ZIP. Continue?",
    backupDone: "Backup saved:",
    restoreDone: "Restored from backup.",
    uninstallHint:
      "Uninstalling does not remove your accounts at third-party model providers; local DB retention depends on how the OS uninstalls the app.",
    retry: "Retry",
    contextTrimmed: "Context over limit: older messages were trimmed before send.",
    needModel: "Pick a model in Model setup first.",
    importChat: "Import",
    importChatgpt: "Import ChatGPT…",
    importHistory: "Import history",
    importHistoryHint:
      "ChatGPT / Claude / XFAi / Chatbox / DeepSeek-like / generic JSON / Markdown",
    importHistoryDone: "Imported {n} chat(s) as {format}",
    importHistorySkipped: "skipped {n}",
    exportLabel: "Export",
    exportMdOpt: "Conversation as Markdown…",
    exportJsonOpt: "Conversation as JSON…",
    exportPdfOpt: "Printable HTML (PDF)…",
    exportPdfHint:
      "Saved printable HTML. Open in a browser, then Ctrl+P → Save as PDF (CJK-safe).",
    newChatBtn: "New chat",
    saveParams: "Save params",
    summaryTitle: "Summary",
    summarizeBtn: "Generate summary",
    summarizing: "Summarizing…",
    summaryEmpty: "No summary yet.",
    summaryInstructionLabel: "Focus (optional)",
    summaryInstructionPlaceholder:
      "e.g. action items only; or a one-pager for stakeholders",
    summaryInstructionHint:
      "Leave empty for the default (topic / decisions / open questions / actions). Saved per chat for next time.",
    summaryCopy: "Copy",
    summaryCopied: "Copied",
    branchBtn: "Branch…",
    branchPrompt: "Start a new branch under this message — enter user text:",
    askWizard: "Ask wizard",
    wizardTitle: "Ask wizard",
    wizardPick: "Pick a wizard:",
    wizardNext: "Next",
    wizardBack: "Back",
    wizardStart: "Compose & chat",
    wizardCancel: "Cancel",
    wizardSearchPlaceholder: "Search wizards…",
    attachBtn: "Attach",
    searchWeb: "Web search",
    searchSection: "Web search",
    searchHint:
      "When enabled in chat, results are fetched before answering. Default DuckDuckGo (no key); Tavily needs an API key.",
    searchProvider: "Provider",
    searchApiKey: "API key",
    searchEndpoint: "Custom endpoint (optional)",
    saveSearch: "Save search settings",
    searchSaved: "Saved",
    voiceStart: "Voice",
    voiceStop: "Stop mic",
    voiceWorking: "Transcribing…",
    sttSection: "Voice input (Whisper)",
    sttHint:
      "Composer mic: record then upload to an OpenAI-compatible /audio/transcriptions endpoint. Configure endpoint + API key (e.g. https://api.openai.com/v1/audio/transcriptions).",
    sttEndpoint: "Transcription endpoint",
    sttApiKey: "STT API key",
    sttModel: "Model (default whisper-1)",
    saveStt: "Save voice settings",
    searchChats: "Search chats…",
    allFolders: "All folders",
    newFolder: "New folder",
    allTags: "All tags",
    newTag: "New tag",
    editTags: "Tags",
    newTagPrompt: "Tag name",
    editTagsHint: "Comma-separated tag names; unknown names will be created",
    noTagsYet: "Create a tag first",
    emptySearch: "No chats match.",
    emptyFolder: "No chats in this folder.",
    moveToFolder: "Move to folder",
    noFolder: "(no folder)",
    pin: "Pin",
    rename: "Rename",
    del: "Delete",
    loading: "Loading…",
    insertPromptHint: "Select a prompt first",
    shortcutsSection: "Keyboard shortcuts",
    shortcutSend: "Send message",
    shortcutNewChat: "New chat",
    shortcutSearch: "Search chats",
    shortcutStop: "Stop generation",
    shortcutLocale: "Toggle language",
    backToChat: "← Back to chat",
    about: "About",
    aboutBody: "XFAi Chat · v0.1.0",
    placeholder: "Nothing here yet.",
    speakBtn: "Speak",
    pluginsSection: "Plugins",
    pluginsHint:
      "When enabled, up to 2 tool rounds (current_time / http_get / calc / uuid_gen / json_format / web_search) run before streaming. Per-chat overrides live in the inspector.",
    pluginsEmpty: "No plugins yet.",
    pluginImportBtn: "Import custom plugin JSON",
    pluginImportHint:
      'Example: {"id":"my_http","name":"My HTTP","kind":"http_get","config":{"allowlist":["api.github.com"]},"enabled":false}',
    pluginImportPrompt: "Paste plugin JSON:",
    pluginImportOk: "Plugin imported",
    pluginDeleteBtn: "Delete",
    pluginDeleteConfirm: "Delete custom plugin",
    convPluginsTitle: "Plugins (this chat)",
    convPluginsHint:
      "Tools the AI may call before answering (math, web search, …). Leave “Inherit” unless this chat needs an exception. Global switches live under Models & plugins.",
    convPluginsInherit: "Inherit",
    convPluginsOn: "Force on",
    convPluginsOff: "Force off",
    convPluginsInheritHint: "Follow the global switch on the Models & plugins page.",
    convPluginsOnHint: "Always on for this chat, even if global is off.",
    convPluginsOffHint: "Always off for this chat, even if global is on.",
    convPluginsEffectiveOn: "Effective: on",
    convPluginsEffectiveOff: "Effective: off",
    pluginDescCurrentTime: "Lets the AI read the current date/time instead of guessing.",
    pluginDescHttpGet: "Read-only HTTP GET to allowlisted hosts for public APIs/pages.",
    pluginDescCalc: "Evaluates safe arithmetic so the model doesn’t invent numbers.",
    pluginDescUuid: "Generates random UUIDs for IDs or test data.",
    pluginDescJson: "Pretty-print or minify JSON for cleaning up payloads.",
    pluginDescWebSearch: "Fetches web snippets via your search settings (still verify facts).",
    pluginDescCustom: "Custom tool: runs according to its imported kind.",
    inspectorTab: "Params",
    inspectorModel: "Model",
    inspectorModelRef: "Model for this chat",
    inspectorGeneration: "Reply style",
    inspectorTemp: "Temperature",
    inspectorSelectModel: "Select…",
    inspectorOptional: "optional",
    inspectorPanelHint:
      "Defaults are fine for most chats. Use the three presets for style; leave advanced alone unless needed.",
    inspectorModelHint: "Only changes which model this conversation uses.",
    inspectorPresetLabel: "Style preset",
    inspectorPresetPrecise: "Precise",
    inspectorPresetBalanced: "Balanced",
    inspectorPresetCreative: "Creative",
    inspectorPresetCustom: "Custom",
    inspectorPresetPreciseHint: "More stable, less invention — Q&A, code, facts.",
    inspectorPresetBalancedHint: "Everyday chat — balanced stability and flexibility.",
    inspectorPresetCreativeHint: "More open-ended — brainstorming and copy ideas.",
    inspectorTempHint:
      "Higher = more lively/creative; lower = more deterministic. Typical 0.2–1.0.",
    inspectorTopP: "topP (nucleus)",
    inspectorTopPHint:
      "Sample from the top probability mass. Usually leave at 1; avoid extreme with temperature.",
    inspectorTopK: "topK",
    inspectorTopKHint: "Only consider the top K tokens. Empty = unlimited; sometimes used locally.",
    inspectorFreq: "frequencyPenalty",
    inspectorFreqHint: "Higher = less repeated wording. Usually 0; range about -2…2.",
    inspectorPres: "presencePenalty",
    inspectorPresHint: "Higher = less revisiting the same topics. Usually 0; range about -2…2.",
    inspectorMaxTokens: "maxTokens",
    inspectorMaxTokensHint:
      "Approx. max length per reply. Empty = provider default; too small truncates.",
    inspectorCtx: "contextWindow",
    inspectorCtxHint:
      "How much history to keep. Larger costs more; too small forgets earlier turns. Often 4096–8192.",
    inspectorAdvanced: "Show advanced",
    inspectorAdvancedHide: "Hide advanced",
    promptPick: "Prompt…",
    promptInsert: "Insert",
    characterPick: "Character…",
    characterApply: "Apply",
    promptSearchPlaceholder: "Search prompts…",
    characterSearchPlaceholder: "Search characters…",
    pickerNoMatch: "No matches",
    promptRecommendedRole: "Suggested role",
    promptRecommendedHint:
      "Suggested role: {role} (pre-selected; Apply or Insert writes it to this chat)",
    sendBtn: "Send",
    stopBtn: "Stop",
    charactersTitle: "AI Characters",
    charactersSub: "System personas you can apply to a chat.",
    tabPrompts: "Prompts",
    tabCharacters: "Characters",
    newPrompt: "New prompt",
    newCharacter: "New character",
    editPrompt: "Edit prompt",
    editCharacter: "Edit character",
    colTitle: "Title",
    colCategory: "Category",
    colVariables: "Variables",
    colUpdated: "Updated",
    colActions: "Actions",
    colName: "Name",
    colSystemPrompt: "System prompt",
    actionPreview: "Preview",
    actionEdit: "Edit",
    actionDelete: "Delete",
    actionSave: "Save",
    actionCancel: "Cancel",
    searchPrompts: "Search title / category / body…",
    searchCharacters: "Search name / system prompt…",
    allCategories: "All categories",
    clearCategory: "Clear category",
    uncategorized: "Uncategorized",
    promptsEmpty: "No prompts yet. Create one or use built-ins.",
    promptsNoMatch: "No prompts match this search.",
    charactersEmpty: "No characters yet. Create a persona with a system prompt.",
    charactersNoMatch: "No characters match this search.",
    promptTitleRequired: "Title is required",
    charNameRequired: "Name is required",
    promptSaved: "Prompt saved",
    characterSaved: "Character saved",
    promptBodyLabel: "Body (supports {{var}})",
    builtinBadge: "Built-in",
    lockTitle: "App locked",
    lockSub: "Enter your password to continue (once per session).",
    lockPassword: "Password",
    lockUnlock: "Unlock",
    lockWrong: "Incorrect password",
    lockSection: "App lock",
    lockEnabled: "App lock is enabled",
    lockDisabled: "App lock is not set",
    lockConfirm: "Confirm password",
    lockSet: "Set / update password",
    lockClear: "Clear password",
    lockTooShort: "Password must be at least 4 characters",
    lockMismatch: "Passwords do not match",
    lockSetOk: "App lock password saved",
    lockCleared: "App lock cleared",
    localApiSection: "Local / LAN API",
    localApiHint:
      "Off by default; loopback only. Optionally bind 0.0.0.0 for LAN. Bearer token required. Routes: GET /health, GET /conversations, POST /chat. CORS enabled.",
    localApiPort: "Port",
    localApiBind: "Bind address",
    localApiBindLoopback: "This device only (127.0.0.1)",
    localApiBindLan: "LAN / all interfaces (0.0.0.0)",
    localApiLanWarn:
      "Warning: binding 0.0.0.0 exposes this port on your network. Keep the token secret and check your firewall.",
    localApiLanConfirm:
      "Listen on 0.0.0.0 (reachable on LAN). Keep the Bearer token secret and check your firewall. Continue?",
    localApiToken: "Bearer Token",
    localApiTokenRegen: "Regenerate token",
    localApiTokenRegenOk: "Token regenerated",
    localApiEnable: "Enable & listen",
    localApiDisable: "Disable",
    localApiOn: "API enabled",
    localApiOff: "API disabled",
  },
  errors: {
    fallbackDetail: "An unexpected error occurred.",
    retry: "Retry",
    codes: {
      VALIDATION: "Invalid input",
      NOT_FOUND: "Not found",
      IO: "File I/O failed",
      DB: "Database error",
      NETWORK: "Network or model service unavailable",
      AUTH: "Authentication failed (check API key)",
      VAULT: "Secret vault error",
      PARSE: "Parse error",
      CANCELLED: "Cancelled",
      NO_PROVIDER: "No model provider configured",
      INTERNAL: "Internal error",
    },
  },
};

export const messages = { zh, en };

export function t(locale: Locale): Messages {
  return messages[locale];
}
