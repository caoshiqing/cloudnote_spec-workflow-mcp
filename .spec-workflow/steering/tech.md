# Technology Stack

## Project Type
Web 应用 — 在线云笔记服务，采用前后端分离架构。

## Core Technologies

### Primary Language(s)
- **后端**：Rust (stable)
- **前端**：TypeScript
- **数据库**：PostgreSQL

### Key Dependencies/Libraries

**后端 (Rust)**
- **Actix-web**：Web 框架，高性能，成熟稳定
- **Diesel**：ORM 框架，类型安全，编译时查询检查
- **Tokio**：异步运行时
- **Serde**：序列化/反序列化
- **config + toml**：多环境配置文件管理（dev/test/prod）
- **jsonwebtoken**：JWT 认证
- **argon2**：密码哈希
- **actix-cors**：CORS 中间件

**前端 (TypeScript)**
- **React 18**：UI 框架
- **shadcn/ui**：组件库（基于 Radix UI + Tailwind CSS）
- **Tailwind CSS**：样式方案
- **React Router**：路由管理
- **TanStack Query**：服务端状态管理和数据请求
- **Zustand**：客户端状态管理
- **Tiptap / MDXEditor**：富文本 Markdown 编辑器

### Application Architecture
前后端分离的单体架构：
- **后端**：RESTful API 服务，分层设计（Handler → Service → Repository）
- **前端**：SPA 单页应用，通过 HTTP API 与后端通信
- **认证**：JWT Token 无状态认证

### Data Storage
- **Primary storage**：PostgreSQL — 用户数据、笔记内容、元信息
- **Caching**：后期可引入 Redis 做会话缓存和热点数据缓存
- **Data formats**：JSON（API 通信）、Markdown（笔记内容存储）

### External Integrations
- **APIs**：暂无外部服务依赖
- **Protocols**：HTTP/REST
- **Authentication**：JWT Bearer Token

### Monitoring & Dashboard Technologies
- **Dashboard Framework**：React（管理后台复用前端技术栈）
- **State Management**：Zustand + TanStack Query

## Development Environment

### Build & Development Tools
- **后端 Build**：Cargo
- **前端 Build**：Vite
- **Package Management**：Cargo (Rust)、pnpm (前端)
- **Database Migrations**：Diesel CLI (diesel migration)
- **Configuration**：TOML 配置文件，按环境加载（config/dev.toml, config/prod.toml）
- **Development workflow**：前端 Vite HMR 热重载，后端 cargo-watch 自动重编译

### Code Quality Tools
- **Static Analysis**：Clippy (Rust)、ESLint (前端)
- **Formatting**：rustfmt (Rust)、Prettier (前端)
- **Testing Framework**：Rust 内置测试 + tokio-test（后端）、Vitest（前端）
- **Documentation**：rustdoc（后端 API 文档）

### Version Control & Collaboration
- **VCS**：Git
- **Branching Strategy**：GitHub Flow（main + feature branches）

## Deployment & Distribution
- **Target Platform(s)**：Linux 服务器（Docker 容器化部署）
- **Distribution Method**：Docker Compose 一键部署
- **Installation Requirements**：Docker、PostgreSQL
- **Update Mechanism**：容器镜像更新，滚动部署

## Technical Requirements & Constraints

### Performance Requirements
- API 平均响应时间 < 100ms
- 编辑器首次加载 < 1.5s
- 支持单实例 1000+ 并发连接

### Compatibility Requirements
- **Browser Support**：Chrome、Firefox、Safari、Edge 最新两个版本
- **Rust Edition**：2021
- **Node.js**：>= 18

### Security & Compliance
- **Security Requirements**：密码 Argon2 哈希、JWT 签名验证、SQL 参数化查询、CORS 白名单
- **Data Protection**：用户数据隔离，API 鉴权保护所有私有端点

### Scalability & Reliability
- **Expected Load**：初期支持数百用户，单实例部署
- **Availability Requirements**：99.9% 可用率
- **Growth Projections**：后期可水平扩展 API 层，数据库读写分离

## Technical Decisions & Rationale

### Decision Log
1. **Rust + Actix-web**：高性能、内存安全，actix-web 是 Rust 生态中最成熟的 Web 框架之一
2. **PostgreSQL**：成熟稳定的关系型数据库，支持全文搜索，适合结构化笔记数据
3. **Diesel ORM**：类型安全的 ORM，编译时检查 SQL，自带 migration 管理
4. **React + shadcn/ui**：组件可定制性强，Tailwind CSS 开发效率高，社区生态丰富
5. **TOML 多环境配置**：Rust 生态原生支持，清晰易读，支持 dev/test/prod 环境切换
6. **JWT 无状态认证**：简化后端架构，无需 Session 存储，适合单体 API 服务

## Known Limitations

- **无实时协作**：初版不支持多人实时编辑，后续可通过 WebSocket + CRDT 扩展
- **无离线支持**：纯 Web 应用，依赖网络连接
- **单实例部署**：初期不考虑分布式架构，后续按需扩展
