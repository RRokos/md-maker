[English](README.md)

# md-maker

一个轻量级的桌面 Markdown 文件创建工具，基于 Tauri 2 + Svelte 5 + Milkdown 构建。

---

## 功能

- **Markdown 编辑器** -- 基于 Milkdown 的富文本编辑（CommonMark 标准）
- **快速创建** -- 一键或 `Ctrl+Enter` 将 `.md` 文件保存到任意文件夹
- **中英文切换** -- 一键切换界面语言，自动记住选择
- **安全性** -- 路径穿越防护、同名文件拦截、文件名净化、10MB 内容限制、严格 CSP 策略

---

## 技术栈

| 层 | 技术 |
|---|---|
| 前端 | Svelte 5 |
| 构建 | Vite 6 |
| 桌面 | Tauri 2.0 |
| 编辑器 | Milkdown (CommonMark) |
| 后端 | Rust |

---

## 项目结构

```
md-maker/
├── index.html                 # 入口 HTML
├── package.json               # 前端依赖
├── vite.config.js             # Vite 配置
├── svelte.config.js           # Svelte 配置
├── src/
│   ├── main.js                # Svelte 入口
│   └── App.svelte             # 主界面组件
├── src-tauri/
│   ├── Cargo.toml             # Rust 依赖
│   ├── build.rs               # Tauri 构建脚本
│   ├── tauri.conf.json        # Tauri 配置
│   ├── capabilities/
│   │   └── default.json       # 权限配置
│   ├── src/
│   │   ├── main.rs            # Rust 入口
│   │   └── lib.rs             # Tauri 命令
│   └── icons/                 # 应用图标
└── dist/                      # 构建产物
```

---

## 快速开始

### 前置要求

- [Node.js](https://nodejs.org/) >= 18
- [Rust](https://rustup.rs/) >= 1.70
- [Tauri 环境准备](https://v2.tauri.app/start/prerequisites/) -- 平台特定依赖（WebView2 等）

### 安装与运行

```bash
# 安装依赖
npm install

# 开发模式
npm run tauri dev

# 生产构建
npm run tauri build
```

---

## 使用方法

1. 在输入框中填写文件标题
2. 点击"选择文件夹"选择保存位置
3. 在编辑器中编写 Markdown 内容
4. 点击"创建 .md 文件"或按 `Ctrl+Enter`

---

## 快捷键

| 快捷键 | 操作 |
|---|---|
| `Ctrl+Enter` | 创建文件 |

---

## 安全特性

- **路径穿越防护** -- 目录路径经 canonicalize 解析，join 后检查文件是否仍在目标目录内
- **文件名净化** -- 过滤非法字符（`/\:*?"<>|`）、控制字符、Unicode BiDi 覆盖符、零宽字符和全角相似字符
- **原子文件创建** -- 使用 `create_new(true)` 原子性防覆盖（无 TOCTOU 竞态）
- **内容大小限制** -- 文件内容上限 10MB（字节）
- **最小权限** -- 前端仅授予 `core:default` 和 `dialog:allow-open`
- **内容安全策略** -- 严格 CSP 阻止外部脚本、连接、图片、字体、对象和内联脚本

---

## 许可

MIT
