# AGENTS.md

## weimo-react 运行环境

- `weimo-react` 相关命令必须在 Node.js 22 环境下执行，不要直接使用系统默认的 Node.js 18。
- 仓库已在 [`weimo-react/.nvmrc`](/Users/jwj/workspace/weimo/weimo-react/.nvmrc) 中固定版本为 `22.16.0`。
- 在执行 `pnpm install`、`pnpm dev`、`pnpm build`、`pnpm lint`、`pnpm test` 等命令前，先切换到 Node 22。

```bash
cd /Users/jwj/workspace/weimo/weimo-react
source ~/.nvm/nvm.sh
nvm use
node -v
```

- `node -v` 应返回 `v22.16.0`（或其他 Node 22.x 版本），然后再运行 `pnpm` / `next` 相关命令。
- 虽然 [`weimo-react/package.json`](/Users/jwj/workspace/weimo/weimo-react/package.json) 的 `engines.node` 允许 `^20.19.0 || >=22.12.0`，但当前本仓库对 `weimo-react` 的默认开发与验证环境统一按 Node 22 执行，以避免和系统默认 Node 18 混用造成差异。
