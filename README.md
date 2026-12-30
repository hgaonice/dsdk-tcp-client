# dsdk-tcp-client

一款基于 **Rust** 开发的轻量级、单文件 **银行 TCP（DsDk 12–24 协议）三端合一调试工具**，单个可执行文件 `dsdk.exe`（约 6 MB、零运行库依赖）同时提供：

- **PC 图形桌面端（GUI）**：双击直接启动（无黑色终端窗口），支持双向报文联动、可视化表单与多行明细表格
- **命令行工具（CLI）**：支持动态 `-p key=value` 传参、脚本批处理与 `--json` 结构化输出
- **MCP Server**：标准 `stdio` JSON-RPC 2.0 协议，供 AI Agent（Claude / Cursor / Antigravity 等）直接调用 12–24 全业务

---

## 为什么需要这个工具？

在银行代收/代扣 TCP 前置机联调与排障场景中，传统手工拼接报文 + 脚本/终端发送存在明显痛点：

1. **GBK 包长极易算错**：报文为 `43 字节定长头 + GBK 业务数据` 且无结束符，含中文（如签约开户名、地址）时每个汉字占 2 字节，错 1 字节即被前置机拒收或超时。
2. **业务字段多且易错位**：12–24 共 11 类业务（查询、缴费、冲正、发票、对账、签约/变更/解约/协议查询），各业务字段数、必填/选填与分隔符要求各不相同。
3. **裸 TCP 兼容性坑多**：普通 Telnet 工具会发送 IAC 选项协商字节（`FF FB ...`），导致前置机拆帧失败。
4. **回包难以人工核对**：响应为紧凑 GBK 字符串（含多行水费明细或费项明细），人工逐段核对效率低。

**`dsdk-tcp-client` 一次性解决上述问题：**

- 实时按 GBK 字节重算并校验 43B 报文头、字段长度上限、合法日期、金额与枚举；
- 支持 **表单 ↔ 原始报文双向联动**：既可下拉选择银行与业务填表自动组包，也可直接粘贴外部现成报文自动校验、回选下拉框并回填全部输入框，还支持一键「修正包长」；
- 裸 TCP Socket 精确按 `Header[34..38)` 声明包长拆帧收包（彻底防半包/粘包），自动解析成功/失败状态、18 个三位结果码中文释义、主信息 KV 与多行明细表；
- 对写库类业务（`14/15/18/21/22/23`）内置防误触保护（GUI 二次确认、CLI `--confirm-write`、MCP `confirm_write: true`）；
- **批量代扣回盘文件生成（PC / CLI / MCP 三端支持）**：支持 7 家银行（建行 `001` SM4-GCM / 工行 `002` / 中行 `004` 200B定宽 / 兴业 `006` 纯定长 214B / 交行 `008` 12列 / 农商 `009` / 邮储 `010` 224/226B混合定宽），导入送盘 `SC*.TXT` 后可逐户或批量选择 11 种回盘状态（`2000` 成功、`2041` 余额不足、`2099` 未作代扣等），一键生成对应银行格式的 `YH*.TXT` 回盘文件。

---

## 技术栈

| 层次 | 技术选型 | 说明 |
|---|---|---|
| 核心语言 | **Rust**（Edition 2024） | 内存安全、原生性能、单文件零依赖分发 |
| 协议编解码 | `encoding_rs`（GBK）、`chrono`（严格日期校验）、`thiserror` | 严格 GBK 字节计算、43B 拆帧、11 个独立业务模块 |
| PC 桌面界面 | **`eframe` / `egui` 0.31**（主产物）；另保留 **`gpui` 0.2.2** 模块 | Windows `WINDOWS_GUI` 子系统无黑框，自动加载系统中文字体 |
| 命令行解析 | `clap` 4（derive） | 支持子命令、动态重复 `-p key=val` 与 JSON 输出 |
| MCP 协议 | 原生 `stdio` + `serde` / `serde_json`（JSON-RPC 2.0） | 零重型异步运行时，协议版本 `2024-11-05`，体积极小 |
| Windows 终端复用 | Win32 `AttachConsole` FFI | 双击 GUI 无黑框，终端执行 `dsdk cli` 自动挂载父控制台输出 |

---

## 项目架构

代码遵循高内聚、低耦合拆分原则（全仓 41 个 `.rs` 文件均严格 `<= 200` 行）：

```text
dsdk-tcp-client/
├── docs/
│   └── protocol-12-24.md            # 12–24 全业务参数、报文结构与结果码完整规范
└── crates/
    ├── dsdk-core/                   # 独立协议与传输核心库（三端共享）
    │   ├── src/
    │   │   ├── error.rs             # 错误类型与 18 个三位结果码字典
    │   │   ├── protocol.rs          # 43B 定长头、GBK 编解码、定长补位/切片工具
    │   │   ├── transport.rs         # 裸 TCP Socket 精确拆帧收发
    │   │   └── bus/
    │   │       ├── mod.rs           # BusCode 枚举与 11 类业务分发
    │   │       ├── builder.rs       # 组包与字段级全量校验
    │   │       ├── parser.rs        # 响应帧解析与协议头一致性校验
    │   │       ├── request_parser.rs# 原始请求报文反向解析与一键包长修正
    │   │       └── op12..op24.rs    # 12–24 共 11 个独立业务模块
    │   └── tests/protocol_tests.rs  # 6 家银行 × 11 类业务 (66 组) 裸 TCP 往返与校验测试
    ├── dsdk-app/                    # 三端合一可执行文件 `dsdk.exe`
    │   └── src/
    │       ├── main.rs              # 启动模式路由（无参 GUI / cli / mcp）+ AttachConsole
    │       ├── gui/                 # PC 界面（mod / actions / top_bar / request_panel / response_panel）
    │       ├── cli/                 # 命令行子命令（mod / handlers）
    │       └── mcp/                 # stdio MCP Server（mod / tools）
    └── dsdk-gui/                    # GPUI 原生前端实验性实现（模块化拆分保留）
```

---

## 快速使用（三端合一 `dsdk.exe`）

### 1. PC 图形窗口模式

直接双击 `dsdk.exe`（或终端无参执行 `.\dsdk.exe`）：

1. 顶部配置服务端 **IP、端口、超时时间** 与 **分隔符（`|` 或空格）**；
2. 左侧选择 **银行（002/004/006/008/009/010）** 与 **业务（12–24）**，按红色 `* 必填` / 灰色 `(选填)` 填写参数；
3. 或直接在底部 **「组装报文」** 输入框粘贴外部完整报文，自动校验并回选下拉框与表单；若修改报文导致包长不符，点击 **「修正包长」** 自动重算；
4. 点击 **「发送 TCP 报文」**（写库业务需二次确认），右侧实时展示结果码、失败原因、主信息 KV、明细表及原始回包。

### 2. CLI 命令行模式

```powershell
# 查看所有支持的银行码与 12-24 业务入参字段（支持 --json）
.\dsdk.exe cli list

# 仅组包与校验（不发送 TCP）
.\dsdk.exe cli build --bank 009 --bus 12 -p clientCode=1003389

# 发送只读请求（12 用户信息查询）
.\dsdk.exe cli send --host 127.0.0.1 --port 18808 --bank 009 --bus 12 -p clientCode=1003389

# 发送多参数请求（13 费用查询-未缴，动态追加多个 -p）
.\dsdk.exe cli send --host 127.0.0.1 --port 18808 --bank 008 --bus 13 `
  -p clientCode=100001 -p chargeCancelState=0 -p bgnChargeDate=20250101 -p endChargeDate=20261231

# 发送写库请求（14/15/18/21/22/23 必须显式加 --confirm-write）
.\dsdk.exe cli send --host 127.0.0.1 --port 18808 --bank 008 --bus 14 `
  -p clientCode=100001 -p bgnChargeDate=20250101 -p endChargeDate=20261231 `
  -p cciPayAmount=22.50 -p invoiceNum=000000000001 --confirm-write --json

# 批量代扣回盘文件生成（支持 001/002/004/006/008/009/010）
.\dsdk.exe cli withhold list
.\dsdk.exe cli withhold parse --bank 009 -i SC00920261215.TXT
.\dsdk.exe cli withhold generate --bank 009 -i SC00920261215.TXT --default-status 2000 -s 2=2041 -s 100002=2099
```

### 3. MCP Server 模式（供 AI Agent 调用）

在支持 MCP 的客户端（Claude Desktop / Cursor / Antigravity 等）配置中加入：

```json
{
  "mcpServers": {
    "dsdk-bank-tcp": {
      "command": "/path/to/dsdk.exe",
      "args": ["mcp"]
    }
  }
}
```

暴露给 Agent 的 4 个工具：

| 工具名 | 作用 |
|---|---|
| `dsdk_list_operations` | 获取内置银行码与 12–24 共 11 类业务的字段定义、GBK 字节上限及是否写库 |
| `dsdk_build_packet` | 按银行码、业务码与动态参数组包校验（只读不发送） |
| `dsdk_send_packet` | 发送裸 TCP 请求并返回结构化 JSON（入参、报文、结果码、KV、明细；写库需 `confirm_write: true`） |
| `dsdk_explain_error` | 查询 DsDk 三位结果码（`000`–`016`、`999`）中文释义 |
| `dsdk_withhold_list_banks` | 列出 7 家代扣银行格式规范、送盘 10 列表头与 11 种回盘状态码 |
| `dsdk_withhold_parse_send_file` | 解析本地送盘文件（`SC*.TXT`，建行支持 SM4-GCM 解密）并返回结构化行表 |
| `dsdk_withhold_generate_return_file` | 按默认状态与逐户状态覆盖生成对应银行格式的 `YH*.TXT` 回盘文件 |

---

## 本地构建与测试

前置依赖：Rust stable 工具链（含 `cargo`）；Windows 需安装 Visual Studio C++ Build Tools。

```powershell
# 运行核心协议集成测试（含 6 家银行 × 11 类业务 = 66 组裸 TCP 往返、参数校验与双向解析）
cargo test -p dsdk-core

# 编译三端合一单文件发布版（产物：target/release/dsdk.exe）
cargo build -p dsdk-app --release
```

---

## 自动打包与发布（GitHub Actions）

已内置 [.github/workflows/release.yml](.github/workflows/release.yml)，推送 `v*` 标签后会自动执行 `cargo test -p dsdk-core`、编译 Windows 发布版并上传 `dsdk.exe`、`dsdk-windows-x86_64-<tag>.zip` 与 `SHA256SUMS.txt` 到 GitHub Releases：

```powershell
git tag v0.1.0
git push origin v0.1.0
```

---

## 协议文档

- 完整的 43 字节定长头、GBK 包长计算规则、12–24 各业务请求/响应字段表、脱敏报文示例及错误码字典，详见：[docs/protocol-12-24.md](docs/protocol-12-24.md)。
