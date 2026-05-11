# Project Structure

## Directory Organization

```
cloudnote/
├── backend/                    # Rust 后端服务
│   ├── src/
│   │   ├── main.rs            # 入口，服务启动
│   │   ├── config.rs          # 配置加载
│   │   ├── db.rs              # 数据库连接池
│   │   ├── schema.rs          # Diesel schema（自动生成）
│   │   ├── models/            # 数据模型
│   │   │   ├── mod.rs
│   │   │   ├── user.rs
│   │   │   └── note.rs
│   │   ├── handlers/          # 请求处理器（Controller 层）
│   │   │   ├── mod.rs
│   │   │   ├── auth.rs
│   │   │   └── note.rs
│   │   ├── services/          # 业务逻辑层
│   │   │   ├── mod.rs
│   │   │   ├── auth.rs
│   │   │   └── note.rs
│   │   ├── repositories/      # 数据访问层
│   │   │   ├── mod.rs
│   │   │   ├── user.rs
│   │   │   └── note.rs
│   │   ├── middleware/        # 中间件（认证、日志）
│   │   │   ├── mod.rs
│   │   │   └── auth.rs
│   │   └── errors.rs         # 统一错误处理
│   ├── migrations/            # Diesel 数据库迁移
│   ├── config/                # 多环境配置文件
│   │   ├── default.toml       # 默认配置
│   │   ├── dev.toml           # 开发环境
│   │   ├── test.toml          # 测试环境
│   │   └── prod.toml          # 生产环境
│   ├── Cargo.toml
│   └── diesel.toml
├── frontend/                   # React 前端应用
│   ├── src/
│   │   ├── main.tsx           # 入口
│   │   ├── App.tsx            # 根组件
│   │   ├── components/        # 通用组件
│   │   │   ├── ui/            # shadcn/ui 组件
│   │   │   ├── layout/        # 布局组件
│   │   │   └── editor/        # 编辑器组件
│   │   ├── pages/             # 页面组件
│   │   │   ├── Login.tsx
│   │   │   ├── Register.tsx
│   │   │   ├── Dashboard.tsx
│   │   │   └── Editor.tsx
│   │   ├── hooks/             # 自定义 Hooks
│   │   ├── stores/            # Zustand 状态管理
│   │   ├── services/          # API 请求封装
│   │   ├── types/             # TypeScript 类型定义
│   │   └── lib/               # 工具函数
│   ├── public/                # 静态资源
│   ├── index.html
│   ├── vite.config.ts
│   ├── tailwind.config.ts
│   ├── tsconfig.json
│   └── package.json
├── docker-compose.yml          # 容器编排
├── Dockerfile.backend
├── Dockerfile.frontend
└── README.md
```

## Naming Conventions

### Files
- **Rust 模块**：`snake_case.rs`（如 `user_service.rs`）
- **React 组件**：`PascalCase.tsx`（如 `NoteEditor.tsx`）
- **Hooks**：`camelCase.ts`，以 `use` 前缀（如 `useAuth.ts`）
- **工具函数**：`camelCase.ts`（如 `formatDate.ts`）
- **测试文件**：Rust 内置 `#[cfg(test)]` 模块；前端 `*.test.ts(x)`

### Code
- **Rust structs/enums**：`PascalCase`
- **Rust functions/variables**：`snake_case`
- **Rust constants**：`UPPER_SNAKE_CASE`
- **TypeScript interfaces/types**：`PascalCase`
- **TypeScript functions/variables**：`camelCase`
- **TypeScript constants**：`UPPER_SNAKE_CASE`
- **CSS classes**：Tailwind utility classes，自定义类用 `kebab-case`

## Import Patterns

### Rust Import Order
1. 标准库（`std::*`）
2. 外部 crate（`actix_web::*`, `diesel::*`）
3. 项目内部模块（`crate::*`）

### TypeScript Import Order
1. React 及外部依赖（`react`, `react-router-dom`）
2. UI 组件库（`@/components/ui/*`）
3. 内部组件（`@/components/*`）
4. Hooks 和 Stores（`@/hooks/*`, `@/stores/*`）
5. 工具和类型（`@/lib/*`, `@/types/*`）
6. 样式文件

### Module Organization
- 前端使用 `@/` 路径别名指向 `src/`
- Rust 使用 `crate::` 引用项目内模块

## Code Structure Patterns

### 后端分层架构
```
Handler（接收请求、参数校验）
    ↓
Service（业务逻辑、权限检查）
    ↓
Repository（数据库操作、Diesel 查询）
    ↓
Model（数据结构定义）
```

### Handler 组织模式
```rust
// 1. 路由注册
// 2. 请求参数结构体
// 3. Handler 函数（提取参数 → 调用 Service → 返回响应）
```

### React 组件组织模式
```typescript
// 1. Imports
// 2. Types/Interfaces
// 3. Component function
// 4. Hooks 调用
// 5. Event handlers
// 6. Render
```

## Code Organization Principles

1. **Single Responsibility**：每个文件/模块只负责一个明确的功能
2. **Modularity**：后端按 Handler/Service/Repository 分层，前端按功能模块组织
3. **Testability**：Service 层通过 trait 抽象依赖，便于单元测试
4. **Consistency**：全项目遵循统一的命名和组织规范

## Module Boundaries

- **Handler ↔ Service**：Handler 只做请求解析和响应构建，业务逻辑在 Service
- **Service ↔ Repository**：Service 不直接操作数据库，通过 Repository 抽象
- **前端 Pages ↔ Components**：Pages 负责数据获取和布局，Components 负责 UI 渲染
- **前端 Services ↔ Stores**：Services 封装 API 调用，Stores 管理客户端状态

## Code Size Guidelines

- **文件大小**：单文件不超过 300 行，超过则拆分
- **函数大小**：单函数不超过 50 行
- **嵌套深度**：最多 3 层嵌套
- **组件大小**：React 组件不超过 200 行，复杂组件拆分为子组件

## Documentation Standards
- Rust 公开 API 使用 `///` 文档注释
- 前端组件 Props 使用 TypeScript 类型自文档化
- 复杂业务逻辑添加简短注释说明意图
