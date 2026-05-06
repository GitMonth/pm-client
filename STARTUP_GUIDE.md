# 📋 PM Client 启动指南

## 项目架构概览

```
pm-client/
├── Cargo.toml              ← Rust 后端依赖配置
├── tauri.conf.json         ← Tauri 应用总配置
├── build.rs                ← Tauri 构建脚本
├── capabilities/
│   └── default.json        ← Tauri 2 权限声明
├── icons/                  ← 应用图标
├── src/                    ← Rust 后端源码
│   ├── main.rs             ← 入口：注册命令、启动应用
│   ├── models.rs           ← 数据模型（Project, Task, Member, Sprint）
│   ├── database.rs         ← SQLite 数据库 CRUD
│   └── commands.rs         ← Tauri IPC 命令（前端调用入口）
└── src-tauri/              ← Vue 3 前端
    ├── package.json        ← 前端依赖
    ├── vite.config.ts      ← Vite 构建配置
    ├── tailwind.config.js  ← Tailwind CSS 配置
    ├── postcss.config.js   ← PostCSS 配置
    ├── index.html          ← HTML 入口
    └── src/
        ├── main.ts         ← Vue 入口（挂载 App、注册 Pinia/Router）
        ├── App.vue         ← 根组件（侧边栏 + RouterView）
        ├── style.css       ← 全局样式 + Tailwind
        ├── router/
        │   └── index.ts    ← 路由配置（Hash 模式）
        ├── stores/         ← Pinia 状态管理
        │   ├── project.ts  ← 项目状态
        │   ├── task.ts     ← 任务状态
        │   ├── member.ts   ← 成员状态
        │   └── sprint.ts   ← Sprint 状态
        └── views/          ← 页面组件
            ├── OverviewView.vue  ← 概览
            ├── KanbanView.vue    ← 看板（拖拽）
            ├── MembersView.vue   ← 成员管理
            ├── SprintsView.vue   ← Sprint 管理
            ├── StatsView.vue     ← 数据统计
            └── SettingsView.vue  ← 设置/导入导出
```

---

## 环境要求（你的电脑已全部就绪 ✅）

| 依赖 | 要求 | 你的版本 | 状态 |
|------|------|----------|------|
| Node.js | ≥ 18 | v24.13.0 | ✅ |
| npm | ≥ 9 | 随 Node 安装 | ✅ |
| Rust | stable | 1.95.0 | ✅ |
| Cargo | ≥ 1.70 | 1.95.0 | ✅ |
| WebView2 | 任意 | 147.0.3912.86 | ✅ |

---

## 启动方式

### 方式一：开发模式（推荐，支持热更新）

只需 **一条命令**，Tauri 会自动先启动前端 Vite 服务器，再编译并启动 Rust 后端：

```powershell
# 1. 进入前端目录
cd f:\workBuddyTest\pm-client\src-tauri

# 2. 确保前端依赖已安装（只需执行一次）
npm install

# 3. 一键启动开发模式
npm run tauri dev
```

**启动过程详解：**

```
npm run tauri dev
│
├── 步骤1：执行 beforeDevCommand → "npm run dev"
│   └── 启动 Vite 开发服务器 → http://localhost:5173
│       ├── 编译 Vue 3 + TypeScript
│       ├── 处理 Tailwind CSS
│       └── 启用 HMR（热模块替换）
│
├── 步骤2：编译 Rust 后端
│   ├── 下载并编译 Cargo 依赖（首次约 3-8 分钟）
│   │   ├── tauri 2.x 框架
│   │   ├── rusqlite（SQLite 绑定）
│   │   ├── serde / serde_json（序列化）
│   │   ├── chrono（时间处理）
│   │   └── uuid（ID 生成）
│   ├── 编译 src/*.rs → 生成二进制文件
│   └── 嵌入 WebView 窗口
│
└── 步骤3：弹出桌面窗口
    ├── 加载 http://localhost:5173 到 WebView
    ├── 前端通过 @tauri-apps/api 调用 Rust 命令
    └── 前端修改 → 自动热更新 / Rust 修改 → 自动重新编译
```

> ⏱ **首次运行** Rust 编译依赖较慢（3-8 分钟），后续增量编译只需几秒。

---

### 方式二：仅预览前端（无需 Rust，不能调用后端）

```powershell
cd f:\workBuddyTest\pm-client\src-tauri
npm run dev
```

然后在浏览器打开 http://localhost:5173

> ⚠️ 此时前端可以渲染 UI，但所有 `invoke()` 调用（增删改查）会报错，因为没有 Tauri 后端。

---

### 方式三：构建生产版本

```powershell
cd f:\workBuddyTest\pm-client\src-tauri
npm run tauri build
```

**构建过程：**

```
npm run tauri build
│
├── 步骤1：执行 beforeBuildCommand → "npm run build"
│   ├── vue-tsc 类型检查
│   └── vite build → 输出到 src-tauri/../dist/
│
├── 步骤2：Cargo release 编译
│   ├── 启用 LTO 优化
│   ├── strip 调试符号
│   └── 生成优化后的二进制文件
│
└── 步骤3：打包安装程序
    ├── target/release/bundle/msi/  → Windows 安装包
    └── target/release/bundle/nsis/ → NSIS 安装包
```

产出物位于：`f:\workBuddyTest\pm-client\target\release\bundle\`

---

## 开发模式下的工作流

### 前端修改（实时生效）
1. 编辑 `src-tauri/src/views/*.vue` 或 `stores/*.ts`
2. 保存 → Vite HMR 自动更新页面，无需刷新

### Rust 后端修改（自动重编译）
1. 编辑 `src/*.rs`（models / database / commands）
2. 保存 → Cargo 自动检测变更并增量重编译
3. 编译完成后窗口自动刷新

### 数据流示意

```
用户操作（点击/输入）
    ↓
Vue 组件（views/*.vue）
    ↓ 调用 Pinia store 方法
Pinia Store（stores/*.ts）
    ↓ invoke('command_name', { params })
Tauri IPC 桥接
    ↓
Rust Command（commands.rs）
    ↓ 调用 database.rs
SQLite 数据库（本地文件 pm_client.db）
```

---

## 常见问题排查

### 1. `npm run tauri dev` 报错 "cargo not found"

Rust 安装后需要重启终端才能刷新 PATH。解决：

```powershell
# 临时方案：手动添加 PATH
$env:PATH = "C:\Users\寻鹤\.cargo\bin;" + $env:PATH
npm run tauri dev
```

### 2. Rust 编译报错 "linker not found"

需要安装 Visual Studio Build Tools：
- 下载地址：https://visualstudio.microsoft.com/visual-cpp-build-tools/
- 勾选 "C++ 桌面开发" 工作负载

### 3. 前端页面空白

检查 Vite 开发服务器是否在运行：
```powershell
curl http://localhost:5173
```
如果无响应，单独启动：`npm run dev`

### 4. invoke 调用报错

确认 Tauri 后端已启动（非纯前端模式），检查：
- `commands.rs` 中的命令名与前端 `invoke()` 的名字一致
- `main.rs` 中已通过 `.invoke_handler()` 注册了该命令

### 5. Rust 依赖下载超时

配置国内镜像，创建 `C:\Users\寻鹤\.cargo\config.toml`：

```toml
[source.crates-io]
replace-with = 'tuna'

[source.tuna]
registry = "https://mirrors.tuna.tsinghua.edu.cn/git/crates.io-index.git"
```

---

## 技术栈速查

| 层级 | 技术 | 用途 |
|------|------|------|
| 桌面框架 | Tauri 2.x | 打包成桌面应用，提供 IPC |
| 前端框架 | Vue 3 + TypeScript | 响应式 UI |
| 构建工具 | Vite 5 | 快速开发服务器 + HMR |
| 样式 | Tailwind CSS 3 | 原子化 CSS |
| 状态管理 | Pinia | 集中管理应用状态 |
| 路由 | Vue Router 4 (Hash) | SPA 页面导航 |
| 图表 | ECharts 5 + vue-echarts | 数据可视化 |
| 拖拽 | vuedraggable | 看板拖拽排序 |
| 后端 | Rust | 高性能本地后端 |
| 数据库 | SQLite (rusqlite) | 本地数据持久化 |
| 序列化 | serde + serde_json | Rust ↔ JSON 互转 |
