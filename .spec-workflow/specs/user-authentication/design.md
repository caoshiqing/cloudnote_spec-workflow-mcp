# Design Document

## Overview

用户登录注册模块是 CloudNote 的身份认证基础设施，提供用户注册、登录、Token 管理和路由守卫功能。采用前后端分离架构，后端通过 RESTful API 提供认证服务，前端通过 React 页面实现交互。

## Steering Document Alignment

### Technical Standards (tech.md)
- 后端使用 Actix-web 框架，Diesel ORM 操作 PostgreSQL
- 密码使用 Argon2 哈希，认证使用 JWT Bearer Token
- 多环境 TOML 配置管理 JWT 密钥和过期时间
- 前后端通过 JSON 格式 RESTful API 通信

### Project Structure (structure.md)
- 后端遵循 Handler → Service → Repository 分层架构
- 前端页面放置在 `pages/` 目录，组件在 `components/` 目录
- 认证状态通过 Zustand store 管理
- API 请求通过 `services/` 目录封装

## Code Reuse Analysis

### Existing Components to Leverage
- **shadcn/ui Input, Button, Card, Checkbox, Select**: 表单 UI 组件
- **React Router**: 路由管理和导航守卫
- **TanStack Query**: API 请求和状态管理
- **Zustand**: 客户端认证状态存储

### Integration Points
- **PostgreSQL users 表**: 存储用户注册信息
- **JWT middleware**: 后续所有需要认证的 API 复用此中间件
- **前端路由守卫**: 后续所有需要登录的页面复用此逻辑

## Architecture

```mermaid
graph TD
    subgraph Frontend
        LP[Login Page] --> AS[Auth Service API]
        RP[Register Page] --> AS
        AS --> Store[Auth Store - Zustand]
        Store --> Guard[Route Guard]
        Guard --> Home[Home Page]
    end

    subgraph Backend
        AH[Auth Handler] --> ASvc[Auth Service]
        ASvc --> UR[User Repository]
        UR --> DB[(PostgreSQL)]
        MW[JWT Middleware] --> AH
    end

    AS -->|HTTP POST| AH
```

### Modular Design Principles
- **Single File Responsibility**: 每个 Handler/Service/Repository 文件只处理认证相关逻辑
- **Component Isolation**: 登录表单、注册表单、广告栏为独立组件
- **Service Layer Separation**: Handler 只做参数提取和响应构建，业务逻辑在 Service 层
- **Utility Modularity**: JWT 生成/验证、密码哈希为独立工具函数

## Components and Interfaces

### Backend Components

#### Auth Handler (`handlers/auth.rs`)
- **Purpose**: 处理注册和登录 HTTP 请求
- **Interfaces**:
  - `POST /api/auth/register` — 用户注册
  - `POST /api/auth/login` — 用户登录
- **Dependencies**: Auth Service

#### Auth Service (`services/auth.rs`)
- **Purpose**: 认证业务逻辑（密码验证、Token 生成）
- **Interfaces**:
  - `register(dto: RegisterDto) -> Result<User>`
  - `login(dto: LoginDto) -> Result<TokenResponse>`
- **Dependencies**: User Repository, JWT 工具, Argon2 工具

#### User Repository (`repositories/user.rs`)
- **Purpose**: 用户数据库操作
- **Interfaces**:
  - `create(new_user: NewUser) -> Result<User>`
  - `find_by_email(email: &str) -> Result<Option<User>>`
- **Dependencies**: Diesel, PostgreSQL 连接池

#### JWT Middleware (`middleware/auth.rs`)
- **Purpose**: 验证请求中的 JWT Token
- **Interfaces**: Actix-web middleware，从 Authorization header 提取并验证 Token
- **Dependencies**: jsonwebtoken crate, 配置文件

### Frontend Components

#### LoginPage (`pages/Login.tsx`)
- **Purpose**: 登录页面，两栏布局
- **Dependencies**: LoginForm, AdBanner, Auth Store

#### RegisterPage (`pages/Register.tsx`)
- **Purpose**: 注册页面，居中表单
- **Dependencies**: RegisterForm, Auth Store

#### LoginForm (`components/auth/LoginForm.tsx`)
- **Purpose**: 登录表单组件（邮箱、密码、记住登录、提交按钮）
- **Dependencies**: shadcn/ui (Input, Button, Checkbox, Card)

#### RegisterForm (`components/auth/RegisterForm.tsx`)
- **Purpose**: 注册表单组件（昵称、邮箱、密码、性别、提交按钮）
- **Dependencies**: shadcn/ui (Input, Button, Select, Card)

#### AdBanner (`components/auth/AdBanner.tsx`)
- **Purpose**: 登录页左栏广告宣传图片展示
- **Dependencies**: 静态图片资源

#### AuthGuard (`components/auth/AuthGuard.tsx`)
- **Purpose**: 路由守卫，未登录重定向到登录页
- **Dependencies**: Auth Store, React Router

#### Auth Store (`stores/authStore.ts`)
- **Purpose**: 管理认证状态（token, user info, login/logout actions）
- **Dependencies**: Zustand, localStorage

#### Auth API Service (`services/auth.ts`)
- **Purpose**: 封装认证相关 API 请求
- **Dependencies**: fetch/axios, Auth Store

## Data Models

### User (PostgreSQL)
```sql
CREATE TABLE users (
    id UUID PRIMARY KEY DEFAULT gen_random_uuid(),
    nickname VARCHAR(20) NOT NULL,
    email VARCHAR(255) NOT NULL UNIQUE,
    password_hash VARCHAR(255) NOT NULL,
    gender SMALLINT NOT NULL DEFAULT 0,  -- 0: 保密, 1: 男, 2: 女
    created_at TIMESTAMP NOT NULL DEFAULT NOW(),
    updated_at TIMESTAMP NOT NULL DEFAULT NOW()
);
```

### Rust Models
```rust
// models/user.rs
#[derive(Queryable, Serialize)]
pub struct User {
    pub id: Uuid,
    pub nickname: String,
    pub email: String,
    pub password_hash: String,
    pub gender: i16,
    pub created_at: NaiveDateTime,
    pub updated_at: NaiveDateTime,
}

#[derive(Insertable)]
#[diesel(table_name = users)]
pub struct NewUser {
    pub nickname: String,
    pub email: String,
    pub password_hash: String,
    pub gender: i16,
}
```

### API DTOs
```rust
// 注册请求
#[derive(Deserialize)]
pub struct RegisterDto {
    pub nickname: String,   // 2-20 字符
    pub email: String,      // 合法邮箱
    pub password: String,   // >= 8 字符
    pub gender: i16,        // 0/1/2
}

// 登录请求
#[derive(Deserialize)]
pub struct LoginDto {
    pub email: String,
    pub password: String,
    pub remember_me: bool,
}

// 登录响应
#[derive(Serialize)]
pub struct TokenResponse {
    pub token: String,
    pub user: UserInfo,
}

#[derive(Serialize)]
pub struct UserInfo {
    pub id: Uuid,
    pub nickname: String,
    pub email: String,
    pub gender: i16,
}
```

### Frontend Types
```typescript
// types/auth.ts
interface RegisterRequest {
  nickname: string;
  email: string;
  password: string;
  gender: number; // 0: 保密, 1: 男, 2: 女
}

interface LoginRequest {
  email: string;
  password: string;
  remember_me: boolean;
}

interface TokenResponse {
  token: string;
  user: UserInfo;
}

interface UserInfo {
  id: string;
  nickname: string;
  email: string;
  gender: number;
}
```

## Error Handling

### Error Scenarios

1. **邮箱已注册**
   - **Handling**: Repository 层捕获唯一约束冲突，Service 返回 409 Conflict
   - **User Impact**: 表单显示"该邮箱已被注册"

2. **登录凭证错误**
   - **Handling**: Service 层统一返回 401 Unauthorized，不区分邮箱不存在或密码错误
   - **User Impact**: 表单显示"邮箱或密码错误"

3. **表单验证失败**
   - **Handling**: 前端实时验证 + 后端参数校验双重保障，后端返回 422 Unprocessable Entity
   - **User Impact**: 对应字段下方显示具体错误信息

4. **Token 过期**
   - **Handling**: JWT middleware 返回 401，前端拦截器检测到后清除本地状态
   - **User Impact**: 自动跳转到登录页面

5. **网络错误**
   - **Handling**: 前端 catch 网络异常
   - **User Impact**: 显示"网络连接失败，请稍后重试"

## Testing Strategy

### Unit Testing
- 后端：密码哈希/验证函数、JWT 生成/解析函数、Service 层业务逻辑
- 前端：表单验证逻辑、Auth Store 状态管理

### Integration Testing
- 后端：注册 API 完整流程（请求 → 数据库写入 → 响应）
- 后端：登录 API 完整流程（请求 → 密码验证 → Token 生成）
- 前端：API Service 与 Mock Server 交互

### End-to-End Testing
- 完整注册流程：填写表单 → 提交 → 跳转登录页
- 完整登录流程：填写表单 → 提交 → 跳转主页
- 记住登录：勾选后关闭浏览器再打开，验证保持登录状态
- 路由守卫：未登录访问主页 → 重定向到登录页
