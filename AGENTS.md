# upctl-compose

UpCtl Compose 编排。

项目布局真源是 [`.agent/`](.agent/)：规则 `.agent/rules/`，记忆 `.agent/memory/`，技能 `.agent/skills/`。会话开始读本文件、`.agent/rules/`、`.agent/memory/project.md`、`.agent/memory/decisions.md`。`progress.md` / `failures.md` / `discoveries.md` 按需读。根 [`PROJECT_MEMORY.md`](PROJECT_MEMORY.md) 只指向决策记忆。

## 入口

```bash
docker compose up -d
```

- 说明：[`README.md`](README.md)
- 架构：[`ARCHITECTURE.md`](ARCHITECTURE.md)

## Agent 行为

1. 与用户交互使用中文。
2. 决策只写 `.agent/memory/decisions.md`。
3. 投影文件不要手改。
