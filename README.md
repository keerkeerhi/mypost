# Mypost

一款仿 Postman 的本地桌面 API 调试工具。前端使用 Vue 3、TypeScript 和 Vite，桌面层使用 Tauri 2 与 Rust，数据存储使用 SQLite（sqlx）。集合、环境变量和请求历史均保存在当前设备，不包含登录、VIP、云同步等服务端功能。

## 已实现功能

- GET、POST、PUT、PATCH、DELETE、HEAD、OPTIONS 请求
- 查询参数、请求头、Bearer Token、Basic Auth
- JSON、Text、XML、Raw、x-www-form-urlencoded、multipart/form-data 文本字段
- 多请求标签、请求保存、集合管理、历史记录回放
- 多环境变量管理与 `{{变量名}}` 替换
- 响应状态、耗时、大小、响应头、Cookies、JSON 美化、复制及文件下载
- 图片响应预览、自定义超时、SSL 证书验证开关
- GitHub Release 自动更新检查

## 本地开发

要求 Node.js 20+、Rust stable 和 Tauri 2 系统依赖。

```bash
npm ci
npm run dev          # 浏览器 UI 预览；接口发送受浏览器 CORS 限制
npm run tauri dev    # 完整桌面应用，Rust 发请求，无 CORS 限制
```

浏览器预览使用 localStorage 模拟本地数据层。桌面端数据保存在 Tauri 应用数据目录的 `mypost.db`。

```bash
npm run build
cargo check --manifest-path src-tauri/Cargo.toml
cargo test --manifest-path src-tauri/Cargo.toml
```

## 快捷发版

与参考项目一致，直接对 TRAE 说“帮我打包”即可执行 `.trae/skills/release-tag` 指令：自动计算下一个 patch 版本、提交版本文件、创建并推送标签，再触发 GitHub Actions 出包。

脚本会检查工作区是否干净，更新 `package.json`、`package-lock.json`、Tauri 配置和 Cargo 版本，运行前端构建与 Rust 检查，创建 release 提交和标签，然后推送当前分支与标签。

```bash
# macOS / Linux：递增修订号并推送，例如 v0.1.0 -> v0.1.1
npm run release -- patch

# 递增次版本、主版本，或指定版本
npm run release -- minor
npm run release -- major
npm run release -- 1.2.0

# 只创建提交和标签，不推送
npm run release -- patch --no-push

# Windows PowerShell
npm run release:win -- patch
```

标签推送后，`.github/workflows/release.yml` 自动构建：

- Windows x64 NSIS 安装包
- macOS Apple Silicon DMG
- macOS Intel DMG
- 更新签名及 `latest.json`

也可以在 GitHub Actions 的 **Release Mypost desktop installers** 工作流中手动输入一个已存在的标签重新发布。

## GitHub 配置

在仓库 `Settings → Secrets and variables → Actions` 中配置：

| Secret | 用途 |
| --- | --- |
| `TAURI_SIGNING_PRIVATE_KEY` | Tauri updater 私钥 |
| `TAURI_SIGNING_PRIVATE_KEY_PASSWORD` | updater 私钥密码；无密码时保留为空 |

工作流使用 GitHub 自动提供的 `GITHUB_TOKEN` 创建 Release，无需单独创建 Token。当前 updater 公钥沿用参考项目；请配置与该公钥匹配的私钥。若要使用新的密钥，可执行 `npm run tauri -- signer generate`，再同步替换 `src-tauri/tauri.conf.json` 中的 `plugins.updater.pubkey`。

macOS 和 Windows 安装包默认未做平台商业代码签名或公证，系统可能显示未知开发者提示。

## 目录结构

```text
src/
  components/       # 请求、响应、集合、环境等独立组件
  App.vue           # 工作区状态与操作编排
  data.ts           # SQLite 命令封装与浏览器预览适配
  http.ts           # 变量替换与 HTTP 调用
  types.ts          # 共享类型
src-tauri/
  src/lib.rs        # HTTP 引擎与 SQLite 命令
  migrations/       # 数据库迁移
.github/workflows/  # GitHub 发布流水线
scripts/            # 版本同步和快捷发版脚本
```
