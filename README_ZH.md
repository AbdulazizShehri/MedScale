[English](README.md) | 简体中文

# MedScale

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="assets/brand/medscale-horizontal-white.svg">
  <img src="assets/brand/medscale-horizontal-black.svg" alt="MedScale" width="304">
</picture>

**免费、采用 Apache License 2.0、本地优先的医疗健康 AI 平台与开发者工具包。可在自有硬件上直接运行临床 NLP、去标识化、FHIR/DICOM 工作流、本地 Whisper 语音转写，以及已编目模型评估。**

[![CI](https://github.com/AbdulazizShehri/MedScale/actions/workflows/ci.yml/badge.svg?branch=main)](https://github.com/AbdulazizShehri/MedScale/actions/workflows/ci.yml)
[![Desktop E2E](https://github.com/AbdulazizShehri/MedScale/actions/workflows/desktop-e2e.yml/badge.svg?branch=main)](https://github.com/AbdulazizShehri/MedScale/actions/workflows/desktop-e2e.yml)
[![Release v0.1.0](https://img.shields.io/badge/release-v0.1.0-blue.svg)](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0)
[![License: Apache-2.0](https://img.shields.io/badge/license-Apache--2.0-blue.svg)](LICENSE)

> [!IMPORTANT]
> **MedScale [`v0.1.0`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0) 现已发布（`immutable: true`）**，下载地址为 **[`https://medscale.si/download/`](https://medscale.si/download/)**，并保留 **`MedScale 0.1.0-beta.1`（Public Engineering Beta）** 于 [`v0.1.0-beta.1`](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0-beta.1)（`immutable: true`）作为回退版本。Windows、Linux 与 CLI 归档包**未经签名**，macOS DMG 为临时签名且**未经公证**（见 [`docs/release/ZERO_COST_DISTRIBUTION.md`](docs/release/ZERO_COST_DISTRIBUTION.md) 与 [`docs/release/CODE_SIGNING_POLICY.md`](docs/release/CODE_SIGNING_POLICY.md)）。
>
> **预期用途与范围：** MedScale 是开源研究平台与开发者工具包，**不是**经认证的医疗器械（本工具包版本不包含 `SFDA`/`FDA`/`CE` 认证）。仅限合成工作区，以及经选择加入、已获许可的非患者语音；**患者记录与实时临床部署均未获授权**（`REAL_PHI_AUTHORIZATION=NOT_AUTHORIZED`，`CLINICAL_USE_AUTHORIZATION=NOT_AUTHORIZED`，`RELEASE_READY=false`）。

---

## 快速开始（30 秒）

### 1. 桌面应用与独立 CLI（`v0.1.0`）

从 [`https://medscale.si/download/`](https://medscale.si/download/) 或 [GitHub Releases（`v0.1.0`）](https://github.com/AbdulazizShehri/MedScale/releases/tag/v0.1.0) 下载适用于 Windows、macOS（Apple Silicon 与 Intel）和 Linux 的已校验二进制文件，校验 `SHA256SUMS` 或 GitHub SLSA 来源证明，然后在无需任何账户或云端配置的情况下启动：

```sh
# Verify checksum & GitHub SLSA provenance (Linux / macOS)
sha256sum -c SHA256SUMS
gh attestation verify <downloaded-file> --repo AbdulazizShehri/MedScale

# Inspect any catalog entry offline with the native Rust CLI
medscale status --json
medscale packs card --model medscale/ner-anatomy-pubmed-v2-109m --json
```

<details>
<summary>首次启动的平台说明（Windows、macOS、Linux，无需付费签名证书）</summary>

- **Windows（`MedScale_0.1.0_x64-setup.exe`、便携 ZIP、CLI）：** 未签名发布（`SIGNING=unsigned`）。请先在下载页核对 SHA-256 哈希，然后在 SmartScreen 中选择 **More info -> Run anyway**（注意：在 SignPath OSS / Microsoft Store `#507` 接入完成之前，Windows 11 Smart App Control 会拦截未签名可执行文件）。
- **macOS（`MedScale_0.1.0_aarch64.dmg`、`MedScale_0.1.0_x64.dmg`）：** 临时签名且**未经公证**（`SIGNING=ad-hoc`；独立 macOS CLI 归档包**未经签名**）。将 `MedScale.app` 拖到 Applications，选择 **Done**，并在 **System Settings -> Privacy & Security -> Open Anyway** 中允许一次。
- **Linux（`.deb`、`.AppImage`、CLI x64 与 ARM64）：** 未签名（`SIGNING=unsigned`）。可通过 `sudo apt install ./MedScale_0.1.0_amd64.deb` 或 `chmod +x MedScale_0.1.0_amd64.AppImage` 安装。

</details>

### 2. 本地 REST API、Python 与 TypeScript 工具包

启动仅监听本机回环地址（仅 `127.0.0.1`）的本地 REST 服务，或运行开发者 SDK：

```sh
medscale serve --vault ./synthetic-workspace --port 8787
```

```python
# Zero-dependency Python clinical evidence toolkit (integrations/clinical-evidence-python)
from medscale_clinical.fhir import deidentify_bundle
cleaned = deidentify_bundle(synthetic_fhir_bundle)
```

```ts
// TypeScript SDK (integrations/sdk-typescript)
import { MedScaleClient } from "@medscale/sdk";
const client = new MedScaleClient({ baseUrl: "http://127.0.0.1:8787" });
const status = await client.status();
```

### 3. 从源码构建

**要求：** 与 [`rust-toolchain.toml`](rust-toolchain.toml) 匹配的 Rust 工具链；在 Windows 上本地编译内置 OpenSSL/SQLCipher 时，还需要 Strawberry Perl 与 NASM。

```sh
git clone https://github.com/AbdulazizShehri/MedScale.git
cd MedScale
cargo fmt --all -- --check
cargo run -p medscale-cli --locked -- --version
cargo run -p medscale-cli --locked -- doctor
```

桌面端开发说明见 [`apps/desktop-tauri/README.md`](apps/desktop-tauri/README.md)。

---

## 核心能力

- **免费、本地优先，默认保护隐私：** 无需强制账户或云端调用；对外操作均经明确授权，且默认拒绝。
- **SQLCipher 加密保险库：** 64 MiB Argon2id KDF、机密内存清零、崩溃转储加固、带密钥的 HMAC 密封对象、空闲 15 分钟自动锁定、经校验的备份与恢复、加密 AEAD 替代值保险库（`v22`），以及差分隐私预算账本（`v22`）。
- **隐私与去标识化：** `53` 个国际与临床标识符校验器、`25` 个可配置策略预设（含沙特 PDPL 与 HIPAA Safe Harbor）、级联路由、UTF-8 流式去标识化、阿拉伯-印度数字、回历 Umm al-Qura 与 Bikram Sambat 历法偏移、RTL `FSI`/`PDI` 隔离，以及 `k`/`l`/`t` 再识别风险评分。
- **确定性临床分析与单位安全：** LOINC 分段、否定/时态/体验者断言检测、处方 Sig 解析、用药核对、受防护的剂量建议、SDOH 抽取、AJCC TNM 分期、HGVS/PGx 变异解析、组合式 UCUM 解析与分析物换算、TIMEX3 规范化、CIRCE 队列编译、离线术语落地（拒绝未捆绑的受限术语体系），以及抽取式主张核验。
- **多模态、ECG 与 DICOM PS3.15：** PDF/OOXML/EPUB/HTML/Markdown/RTF/EML/CSV/JSONL/vCard/iCal/图像/WAV/MP3/EDF+/HL7 aECG XML/WFDB 头信息清理，以及洁净室实现的 DICOM Part 10 PS3.15 去标识化、内存中的 `StreamingTesseractEngine` OCR（`eng` + `ara`，主机存在 `tesseract` 时不写临时文件），以及本地 Whisper 语音转写。
- **医疗互操作：** FHIR R4 与 R5 `$de-identify`、US Core 完整性、Bulk FHIR NDJSON、SMART 最小权限范围审计、HL7v2、C-CDA XML、X12 837、OMOP CDM v5.4 投影、DHIS2（`<5` 抑制），以及 openEHR composition 清理。
- **统一的本地模型运行时与目录（`2,266` 条）：** 纯 Rust Candle（SafeTensors XLM-RoBERTa/BERT/Llama/Qwen/Gemma/GGUF 与 Whisper ASR 英语/阿拉伯语）、`tract-onnx`、GLiNER 零样本跨度，以及 T5 seq2seq，并严格区分已编目、已下载、已准入与已执行状态（`medscale/<slug>`）。
- **受治理的智能体、MCP、本地 API 与多语言 SDK：** `ActionGraph` DAG 与临床医师 `waiting-review` 工作流快照、一次性 `approval` 令牌、带 HMAC 同意回执和 SSRF DNS/IP 防护的 `16` 工具 MCP stdio 服务器、Bearer 认证的本地 `medscale serve`、零依赖标准库 Python 包（`integrations/clinical-evidence-python`）、TypeScript `@medscale/sdk`、Go SDK，以及 Web/跨平台套件。

---

## 架构

| 路径 | 用途 |
|---|---|
| [`crates/`](crates/) | 可信核心、SQLCipher 存储、契约、临床 NLP/隐私/评估、FHIR/互操作、本地模型运行时/多模态/DICOM 包，以及 CLI |
| [`apps/desktop-tauri/`](apps/desktop-tauri/) | 基于 Tauri 2 + React/TypeScript 的 Windows/macOS/Linux 桌面应用 |
| [`integrations/`](integrations/) | 零依赖标准库 Python 临床包、`@medscale/sdk`、Go SDK、Web/跨平台套件、技能包、企业部署模板 |
| [`web/`](web/) | [`https://medscale.si`](https://medscale.si) 的静态 Next.js 网站源码 |
| [`docs/`](docs/) | 架构、产品事实、法律声明、发布分发、资格记录与工程交接 |
| [`fixtures/`](fixtures/) · [`specs/`](specs/) · [`evidence/`](evidence/) | 合成夹具、技术规格，以及可复现的测试/基准证据 |
| [`third_party/`](third_party/) · [`vendor/`](vendor/) | 固定版本的第三方资源，以及原文许可证/声明 |

## 加入社区

请先阅读[合成 FHIR 演练](examples/synthetic-fhir-workspace/)。哪一步最难跟上？欢迎[在欢迎帖中告诉我们](https://github.com/AbdulazizShehri/MedScale/discussions/582)。英语和阿拉伯语均可。

- [提问](https://github.com/AbdulazizShehri/MedScale/discussions/categories/q-a) · [提出变更建议](https://github.com/AbdulazizShehri/MedScale/discussions/categories/ideas) · [分享可复现示例](https://github.com/AbdulazizShehri/MedScale/discussions/categories/show-and-tell)
- [查找适合入门的 issue](https://github.com/AbdulazizShehri/MedScale/issues?q=is%3Aissue%20is%3Aopen%20label%3A%22good%20first%20issue%22) · [审阅 pull request](https://github.com/AbdulazizShehri/MedScale/pulls)

- [开始贡献](CONTRIBUTING.md) · [社区治理](GOVERNANCE.md) · [获取帮助](SUPPORT.md)
- [浏览模型目录（`medscale.si/models`）](https://medscale.si/models/) · [私下报告安全漏洞](SECURITY.md)。请勿在任何 issue、截图或日志中上传真实患者记录。

## 安全、署名与许可证

MedScale 第一方代码采用 **[Apache License 2.0](LICENSE)** 许可。捆绑的第三方组件、模型目录元数据、字体（`Inter` / `JetBrains Mono` / `Noto Sans Arabic` OFL-1.1）以及数据集保留各自原有许可证与声明（见 [`THIRD_PARTY_NOTICES.md`](THIRD_PARTY_NOTICES.md)）。

## 维护者与贡献者指南

[贡献指南](CONTRIBUTING.md)、[工程指南](docs/engineering/CONTRIBUTING.md)、[公开资格证据](docs/qualification/) 以及 GitHub Issues 提供了参与贡献所需的共同背景。内部执行计划与编辑器专用智能体说明不属于公开项目 API。

## 参与 MedScale 开发

- 发布版 `v0.1.0` 资格、签名策略与回退说明：[`docs/release/RELEASE_CANDIDATE_0.1.0.md`](docs/release/RELEASE_CANDIDATE_0.1.0.md) · [`docs/release/FINAL_RELEASE_AND_DISTRIBUTION_HANDOFF.md`](docs/release/FINAL_RELEASE_AND_DISTRIBUTION_HANDOFF.md)
- 产品身份架构、能力矩阵、来源证明与基准：[`docs/identity/`](docs/identity/)
- 最终工程状态与已发布 `v0.1.0-beta.1` 核验：[`docs/handoff/MEDSCALE_FINAL_ENGINEERING_STATUS.md`](docs/handoff/MEDSCALE_FINAL_ENGINEERING_STATUS.md)
- 分发、零成本签名策略、SignPath 材料包与 Microsoft Store MSIX 指南：[`docs/release/ZERO_COST_DISTRIBUTION.md`](docs/release/ZERO_COST_DISTRIBUTION.md) · [`docs/release/CODE_SIGNING_POLICY.md`](docs/release/CODE_SIGNING_POLICY.md) · [`docs/release/SIGNPATH_APPLICATION_PACKET.md`](docs/release/SIGNPATH_APPLICATION_PACKET.md) · [`docs/release/MICROSOFT_STORE_SUBMISSION.md`](docs/release/MICROSOFT_STORE_SUBMISSION.md)
