# SiYuan Rune 客户端迁移计划

基线：fork `xiufeigo/siyuan` 分支 `rune`（已同步官方 v3.8.12），2026-12-06。本计划取代此前"内存壳验证"的收窄目标，目标是把 SiYuan 客户端从 Electron 整体迁移到 [rune](https://github.com/anomalyco/rune) 原生框架，覆盖桌面与 Android（手机/平板）。

## 1. 侦查结论（本计划的证据基础）

### 1.1 三份审计的核心事实

| 来源 | 关键结论 |
|---|---|
| 前人代码审计 | `clients/rune` 是 1685 行的界面验证壳：假数据、零内核对接、10+ 空按钮；但 Android 打包链路、无头测试模式、官方几何规格三样可复用 |
| 功能面清单 | `app/src` 非测试 29.6 万行 TS（Protyle 占 13.7 万行）；内核 726 个 API 路径；Android 现为"原生壳 + WebView + 内嵌 Go 内核" |
| rune 框架调研 | wgpu 自绘 + Taffy 布局 + Parley 文本 + AccessKit 无障碍；IME/中文输入覆盖完整（IMM32/InputConnection/CJK 回退/ICU 分词）；**无 WebView**（#412 仍 open，框架明确拒绝）；pre-release，pin rev，自带 9 个 vendored patch |

### 1.2 三条不可回避的结论

1. **没有捷径**：rune 无 WebView，"壳 + 嵌现有 Web 前端"不可行，UI 层必须原生重写。原生重写富文本块编辑器（caret/选区/IME/undo）是全项目最高风险项，必须最先验证而非最后。
2. **内核不动**：迁移对象是 Electron 客户端。Go 内核（`.sy` 读写、事务、同步、加密、搜索）保留并被客户端经 HTTP + WebSocket `/ws` 调用。Rust 重写内核不在本计划任何阶段的范围内。
3. **前人代码按"知识 > 代码"处理**：壳的视图/模型推倒重写，但打包脚本、CI、几何规格、决策日志（`decisions.tsv`）全部继承——那是两天原型的真正产出。

## 2. 目标与非目标

**目标**

- 用 rune 原生客户端替换 Electron 客户端：桌面（Windows 优先，macOS/Linux 跟进）+ Android（手机 + 平板）。
- 功能以官方 SiYuan 客户端为基准分阶段对齐（见 §5 里程碑），界面与官方默认外观 1:1（继承已钉死的几何测试）。
- 长期可维护：多代理并行开发流程、无头自动化测试、双端模拟器验收内建于工程体系。

**非目标**

- 不重写 Go 内核；内核改动仅限客户端确需的 API 补口（走 API 契约流程）。
- 第三方 JS 插件、CSS 主题、代码片段默认不加载；未来"chrome 兼容层"开关后置设计（见 §11 决策 2）。
- iOS / Web（wasm）后置：rune 的 iOS 里程碑自身仍在 in progress。
- 不保持与 Electron 客户端同一进程形态：桌面端内核以子进程方式运行（与今日 Electron 相同的部署模型）。

## 3. 目标架构

```
+-------------------------------------------------------------+
|  siyuan-rune 客户端 (Rust, rune)                              |
|  +----------+ +----------+ +---------+ +---------+ +-------+ |
|  | ui       | | editor   | | model   | | sync    | | i18n  | |
|  | 壳/树/面板| | 块编辑器 | | 块模型  | | WS/事务 | | 多语言| |
|  +----+-----+ +----+-----+ +----+----+ +----+----+ +-------+ |
|       +------------+----------+---------+                    |
|                 kernel-client (HTTP + WS, Token 认证)        |
+------------------------+------------------------------------+
                         | 127.0.0.1 + /ws
+------------------------+------------------------------------+
|  Go 内核（不变）        |  桌面: kernel 子进程               |
|  .sy / 事务 / 搜索 /    |  Android: gomobile kernel.aar      |
|  同步 / 加密 / 历史     |  （进程内启动, 同今日 Android 工程）|
+-------------------------------------------------------------+
```

### 3.1 workspace 布局（在 `clients/rune` 内重构）

```
clients/rune/
  Cargo.toml            # workspace + rune rev 钉定 + [patch.crates-io] 9 条（check_pins.py 校验）
  crates/
    kernel-client/      # 内核 API 客户端：认证、REST、WS 事务流、bootProgress
    model/              # 文档/块模型、块类型注册表、事务(doOperations)映射
    editor/             # 块编辑器：rune-edit 集成、IME、选区、undo 桥
    ui/                 # 壳与视图：chrome、文档树、编辑区、面板、菜单；桌面/移动自适应
    testkit/            # 无头测试基架：Runtime/Env 封装、几何断言、snap 出图
  desktop/              # 桌面入口：窗口、内核子进程生命周期
  android/              # Android 入口：android_main!、内核 aar 接线、返回键/键盘 insets
  scripts/              # android-apk.sh、check_pins.py（继承）+ 内核打包
  PLAN.md / decisions.tsv / VERSION
```

### 3.2 关键架构决策

| 决策 | 选择 | 理由 |
|---|---|---|
| 编辑权威 | 内核事务（`/api/transactions`）权威，客户端块模型为投影 | 撤销历史本就在内核；多端一致由 WS 推送保证 |
| 编辑粒度 | **块级自绘**，块内文本用 `rune-edit` 的 `TextEdit`（IME/undo/多光标现成） | 不做字符级 DOM 仿真；块操作（回车/退格/升降级）映射为事务 |
| 渲染 | 块类型注册表：核心块自绘，挂件分级复用 `rune-kit`（Mermaid 17 种、math、CodeView、Markdown） | JS 挂件（echarts/abcjs/flowchart）逐步替代或服务端渲染兜底 |
| 布局断点 | 720 点单断点，桌面/手机同一份视图（继承前人决策） | 宽=页签带+文档树+正文并排；窄=单栏+返回栈 |
| i18n | 复用 `app/appearance/langs/*.json` 作为翻译数据源，构建期编入 | 官方翻译资产直接继承，避免重写 14 种语言 |
| rune rev | pin rev + 每阶段升级一次 dev，重锁 9 条 patch（`check_pins.py` 已就位） | pre-release 无 semver；升级是唯一获取 IME/Android 修复的途径 |

## 4. 前人代码处置

| 部分 | 处置 |
|---|---|
| `scripts/android-apk.sh`、`AndroidManifest.xml` 宿主接线 | **保留**，随包名/入口调整 |
| `scripts/check_pins.py` | **保留** |
| `.github/workflows/rune-release.yml` | **保留并修复**（README/CI 的 GNU-vs-MSVC 不一致） |
| 无头测试套路（`Runtime/Env/find/tap`）与几何黄金断言 | **迁移**进 `testkit`，作为界面 1:1 的验收基准 |
| `theme.rs` 尺寸/色板（逆自官方 daylight/midnight theme.css） | **迁移**为规格数据 |
| `icons.rs`（源自官方 `litheness/icon.js`） | **迁移**为数据 |
| `decisions.tsv` | **续写**，已拍板的产品取舍（断点/返回键/尺寸）不得丢失 |
| `model.rs` 内存模型、`view.rs` 演示壳 | **废弃重写**（其布局结构可作对照） |

## 5. 里程碑

每个里程碑有明确验收；未过验收不进入下一个。估算是**日历时间假设多代理并行**（见 §8），单人全职等效工作量另标。

### M0 基建（1–2 周；等效 2–4 人周）

- 范围：workspace 重构落地；`kernel-client`（loginAuth、bootProgress、lsNotebooks、listDocsByPath、getDoc、getBlockKramdown、transactions、`/ws`）；内核子进程管理（桌面）；`testkit` 无头基架；CI 跑 `cargo test` + `check_pins.py`。
- 验收：集成测试对**真实内核**（临时 data 目录）完成"登录 → 列笔记本 → 列文档 → 读文档 → 提交一笔事务 → WS 收到推送"闭环；无头 snap 显示真实笔记本树。

### M1 只读浏览（2–4 周；等效 1–2 人月）

- 范围：官方 chrome 外壳（继承几何测试：树宽 232、dock 42、顶带 42、底栏 32；手机顶/底栏 48）；笔记本开关、文档树（虚拟化，5 万节点不卡）、滚动、720 断点、手机返回栈；块渲染注册表 v1（段落/标题/列表/引用/代码/表格/图片/公式/分割线/嵌入只读）；Android 内核 aar 接线。
- 验收：桌面 + 手机 + 平板打开真实工作区浏览文档，与官方截图逐屏对比通过；模拟器双端实测（手机 `Medium_Phone_API_37.0`、平板 `Medium_Tablet`）。

### M2 块编辑 MVP（4–8 周；等效 2–4 人月）——**最高风险里程碑**

- 范围：块内编辑（`rune-edit`）、中文 IME 全链路（preedit 渲染、候选窗、提交边界）、事务提交与乐观更新、undo/redo（含选区/视口恢复）、回车/退格/缩进块操作、复制粘贴（纯文本/kramdown/HTML）、快捷键。
- 验收：中文长文连续输入 30 分钟无光标错位；undo/redo 至少 50 步一致；双端各跑一次完整"新建文档 → 输入 → 关闭 → 重开"流程；无头测试覆盖输入/事务/undo 语义。

### M3 工作流闭环（3–6 周；等效 2–3 人月）

- 范围：全局搜索（fullTextSearchBlock）、引用/反链/大纲/标签/书签、图片粘贴上传与资源预览、表格编辑、属性面板、菜单/右键、设置最小面（外观/编辑器）、i18n 接入、深浅色主题。
- 验收：日常记笔记全流程无 Electron；双端验收 + 几何/交互回归全绿。

### M4 数据与进阶（4–8 周；等效 3–5 人月）

- 范围：属性视图（AV 表格/看板/日历，分级）、闪卡、历史/快照回滚、同步（进度/冲突/多端）、**加密笔记本**（解锁/使用，兼容性红线：老数据必须可读）、设置全量、导入导出。
- 验收：与官方客户端同数据集（含加密笔记本、同步提供者）双向操作无数据丢失；加密回归测试覆盖既有格式。

### M5 平台打磨与无障碍（2–4 周；等效 1–2 人月）

- 范围：系统托盘、原生文件对话框、拖放、全局快捷键、Android 返回键/键盘 insets/分屏/深色、AccessKit 语义走查、性能基线（冷启动、大文档滚动、内存）。
- 验收：Windows + Android 双端平台细节与官方体验对齐；无头性能基准入 CI。

### M6 发布与替换（2–4 周；等效 1–2 人月）

- 范围：`siyuan-rune` 打包（继承 rune-release.yml）、签名、更新通道、崩溃上报、文档/迁移指引、Electron 客户端退役决策。
- 验收：公开预发布；从 Electron 客户端迁移的真实用户工作区双端验证通过。

## 6. 编辑器技术方案（最高风险项，先于 M2 详设）

1. **文档模型**：客户端维护块树投影（id/类型/属性/子块/文本），文本以 `rope` 类结构承载；所有变更生成 `doOperations` 提交，内核回执后落定（失败回滚）。
2. **块内编辑**：每块一个 `TextEdit` 实例（懒挂载），IME 语义完全交给 `rune-edit`；preedit 期间不提交事务，提交时合并为一笔。
3. **块间操作**：回车拆块/新建块、退格合并、Tab/Shift+Tab 升降级、拖拽移动 → 全部是事务，不在本地私自改树。
4. **undo/redo**：内核权威（`/api/transactions/undo|redo`），客户端记录"事务 → 选区/视口快照"映射用于恢复；IME 组合边界对齐 `nativeInputUndo` 的既有语义。
5. **剪贴板**：内核 `lute/*` 与 `clipboard` API 负责格式转换，客户端只做平台 flavor 装配（Windows CF_HTML/RTF、Android ClipData）。
6. **风险前置验证**（Sprint 0 即做）：一个 spike——单块多行文本 + 中文 IME + undo + 模拟器实测，通不过就重估 M2 方案。

## 7. 测试与质量策略

| 层 | 手段 | 节奏 |
|---|---|---|
| 单元/集成 | `cargo test`（model/事务映射/kernel-client 对真实内核） | 每任务 |
| 无头 UI | `testkit`：`Runtime` 几何断言 + `--snap` 出图 + `--tree` 树快照 | 每任务 |
| 双端手测 | 模拟器**一次只启一个**（OOM 红线）：手机 `Medium_Phone_API_37.0`（API 37）、平板 `Medium_Tablet`/`QA_Spread_API_35`（API 35）；缺镜像时新建，`--snap` 不足的交互（IME、手势、返回键）必须真机/模拟器过 | 每里程碑 |
| 回归 | 几何黄金测试（官方 chrome 尺寸）+ 加密笔记本兼容回归（M4 起） | 持续 |
| 内核侧 | 不动内核则跑既有 `go test`；动内核走 API 契约 + `pnpm run lint`/`go test ./apicontract/...` 流程 | 视改动 |

Android 模拟器注意：rune 走 Vulkan/GLES 自绘，模拟器 GPU 兼容性是已知风险，模拟器验收与真机抽测并行，模拟器异常先查渲染后端再定缺陷归属。

## 8. 多代理工程流程

| 角色 | 模型 | 职责 |
|---|---|---|
| 调研 | `minimax-cn-coding-plan/MiniMax-M3.1-Flash` | 资料搜集、上游 rune 文档/issue 追踪 |
| 实现 | `stepfun-step-plan/step-5#high` | 编码、测试编写 |
| 审查/深推 | `commandcode/deepseek/deepseek-v4.1-flash#high`、`opencode-go/deepseek-v4.1-flash#high` | 代码审查、难题推理、验收把关 |

流程：任务 claim（`worktree/tasks.json`）→ 实现代理产出 → 自测（cargo test + 无头）→ 审查代理把关 → 主会话集成（串行合入 `rune` 分支）→ `decisions.tsv` 留痕 → 模拟器验收按里程碑。提交沿用仓库风格（英文 gitmoji + 主题），禁止未审查的批量合入；同一时间只有一个集成动作。

## 9. 风险登记

| # | 风险 | 等级 | 缓解 |
|---|---|---|---|
| R1 | 富文本编辑器（caret/选区/IME/undo）自研 | 高 | 块级模型 + 内核事务权威 + Sprint 0 spike 前置；`rune-edit` 承担块内文本 |
| R2 | rune pre-release：无 semver、不接 PR、API 可变 | 高 | pin rev + 每阶段升级 + `check_pins.py` + 影子测试锁定行为 |
| R3 | JS 挂件生态（echarts/abcjs/flowchart/plantuml）替代 | 中 | `rune-kit` 覆盖 Mermaid/math/代码；其余服务端渲染或逐步移植 |
| R4 | 插件/主题/片段生态断裂（产品风险） | 中 | §11 决策 2：默认不加载，chrome 兼容层开关后置 |
| R5 | 模拟器 GPU/IME 与真机差异 | 中 | 模拟器 + 真机双轨验收；渲染后端可切 GLES |
| R6 | 全量对齐周期长，中途需求漂移 | 中 | 里程碑验收 + `decisions.tsv` + 每阶段向用户回报 |
| R7 | 加密笔记本/同步兼容性红线 | 高 | 只读不写先行、既有格式回归测试、内核权威不动格式 |

## 10. Sprint 0（立即执行项）

1. ~~决策确认（§11）~~ 已完成，见 §11。
2. rune rev 升级到 dev 最新，重锁 9 条 patch，`cargo check` 三 target（windows-msvc、aarch64-linux-android、x86_64-linux-android）全绿。
3. workspace 重构：新 crate 骨架 + 前人资产迁移（脚本/CI/规格/图标/decisions）。
4. 编辑器 spike：单块中文 IME + undo + 模拟器实测（R1 前置验证）。
5. `kernel-client` MVP + 真实内核集成测试（M0 验收前置）。

## 11. 已确认决策（2026-12-06 用户拍板）

1. **功能推进顺序**：按 M0→M6 线性推进，逐里程碑验收。
2. **扩展生态**：第三方 JS/CSS 扩展默认不加载；如需支持，走"chrome 兼容层"开关（参考 opencode-rune），开关关闭时不加载任何扩展。兼容层设计后置，另立设计文档。
3. **平台节奏**：Windows + Android（手机/平板）先行，macOS/Linux 在 M6 后跟进。
