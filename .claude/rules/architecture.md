<!-- generated-from: .agent/rules/architecture.md -->

# 架构规则

- Docker Compose 编排 UpCtl 联调栈。
- `authcore` 与 `authcoreadmin` 是认证基础设施，禁止写入教师、学生、课程等业务概念。
- 业务功能放在独立项目（如 upctl-svc）。authcore 不反向调用业务 API。
- 项目 rules / memory / skills 真源是 `.agent/`。

