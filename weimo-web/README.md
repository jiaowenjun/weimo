# Weimo | 维摩笔记

一个现代化的个人笔记应用，支持 Markdown 编辑、标签管理和统计分析。

![Vue.js](https://img.shields.io/badge/Vue.js-4FC08D?style=flat-square&logo=vue.js&logoColor=white)
![TypeScript](https://img.shields.io/badge/TypeScript-3178C6?style=flat-square&logo=typescript&logoColor=white)
![Vite](https://img.shields.io/badge/Vite-646CFF?style=flat-square&logo=vite&logoColor=white)
![Pinia](https://img.shields.io/badge/Pinia-FFD859?style=flat-square&logo=pinia&logoColor=black)

## ✨ 特性

- 📝 **Markdown 编辑**: 支持实时预览的 Markdown 编辑器，内置 KaTeX 数学公式支持
- 🏷️ **标签管理**: 智能标签系统，支持层级标签和标签树可视化
- 📊 **数据统计**: 笔记创建统计和热力图可视化
- 🔍 **智能分页**: 无限滚动加载，优化大量数据展示性能
- 🌙 **深色模式**: 支持明暗主题切换
- 📱 **响应式设计**: 适配各种屏幕尺寸
- ⚡ **现代化架构**: 基于 Vue 3 Composition API 和 TypeScript

## 🚀 快速开始

### 环境要求

- Node.js >= 20.19.0 或 >= 22.12.0
- pnpm（推荐）或 npm

### 安装依赖

```bash
# 使用 pnpm (推荐)
pnpm install

# 或使用 npm
npm install
```

### 开发模式

```bash
# 启动开发服务器
pnpm dev

# 或
npm run dev
```

应用将在 `http://localhost:5173` 启动。

### 构建生产版本

```bash
# 类型检查 + 构建
pnpm build

# 或
npm run build
```

### 预览生产版本

```bash
pnpm preview
# 或
npm run preview
```

## 🛠️ 开发

### 项目结构

```
src/
├── components/          # Vue 组件
│   ├── memo/           # 笔记相关组件
│   ├── md/             # Markdown 编辑器组件
│   ├── stats/          # 统计图表组件
│   └── tagtree/        # 标签树组件
├── composables/        # 组合式函数
├── router/             # 路由配置
├── service/            # API 服务
├── stores/             # Pinia 状态管理
├── types/              # TypeScript 类型定义
├── utils/              # 工具函数
└── views/              # 页面组件
```

### 主要功能模块

#### 📝 笔记管理
- **MemoList**: 笔记列表展示，支持分页加载
- **MemoView**: 单个笔记展示和编辑
- **MemoCreator**: 新建笔记编辑器

#### 🏷️ 标签系统
- **TagTree**: 层级标签树可视化
- **TreeNode**: 标签树节点组件
- 支持标签过滤和快速导航

#### 📊 统计分析
- **StatsDash**: 数据统计面板
- **HeatMap**: 笔记创建热力图
- **UserStats**: 用户统计信息

#### ✏️ Markdown 编辑
- **MdEditor**: 基于 CodeMirror 6 的 Markdown 编辑器
- **MdPreview**: Markdown 实时预览
- 支持 KaTeX 数学公式渲染

### 代码质量

```bash
# 运行测试
pnpm test:unit

# ESLint 检查和修复
pnpm lint

# 代码格式化
pnpm format

# 类型检查
pnpm type-check
```

## 📋 技术栈

### 核心框架
- **Vue 3**: 渐进式 JavaScript 框架
- **TypeScript**: 类型安全的 JavaScript 超集
- **Vite**: 现代化构建工具

### 状态管理
- **Pinia**: Vue 的状态管理库
- **VueUse**: Vue 组合式工具库

### UI/UX
- **Lucide Vue**: 现代化图标库
- **Floating Vue**: 浮动元素（tooltip、dropdown 等）
- **自定义 CSS**: 基于 CSS 变量的主题系统

### 编辑器
- **CodeMirror 6**: 现代化代码编辑器
- **Markdown-it**: Markdown 解析器
- **KaTeX**: 数学公式渲染

### 工具链
- **ESLint**: 代码检查
- **Prettier**: 代码格式化
- **Vitest**: 单元测试框架
- **Sass**: CSS 预处理器

## 🤝 贡献

欢迎提交 Issue 和 Pull Request！

### 开发流程

1. Fork 本仓库
2. 创建特性分支: `git checkout -b feature/amazing-feature`
3. 提交更改: `git commit -m 'Add amazing feature'`
4. 推送到分支: `git push origin feature/amazing-feature`
5. 提交 Pull Request

### 代码规范

- 使用 TypeScript 编写所有新代码
- 遵循 ESLint 和 Prettier 配置
- 为新功能添加适当的测试
- 确保所有测试通过

## 📄 许可证

本项目采用 [MIT 许可证](LICENSE)。

## 🔗 相关链接

- [Vue.js 文档](https://vuejs.org/)
- [Vite 文档](https://vitejs.dev/)
- [Pinia 文档](https://pinia.vuejs.org/)
- [CodeMirror 6 文档](https://codemirror.net/)

---

如果这个项目对你有帮助，请给一个 ⭐️！
