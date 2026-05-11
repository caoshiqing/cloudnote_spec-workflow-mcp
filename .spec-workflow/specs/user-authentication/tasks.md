# Tasks Document

- [ ] 1. 创建数据库迁移和用户模型
  - Files: `backend/migrations/*/up.sql`, `backend/migrations/*/down.sql`, `backend/src/schema.rs`, `backend/src/models/user.rs`
  - 创建 users 表迁移文件，定义 User 和 NewUser 结构体，配置 Diesel schema
  - Purpose: 建立用户数据存储基础
  - _Leverage: Diesel CLI migration, backend/diesel.toml_
  - _Requirements: 1, 2_
  - _Prompt: Implement the task for spec user-authentication, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Rust Backend Developer specializing in Diesel ORM and PostgreSQL | Task: Create database migration for users table with fields (id UUID, nickname VARCHAR(20), email VARCHAR(255) UNIQUE, password_hash VARCHAR(255), gender SMALLINT, created_at TIMESTAMP, updated_at TIMESTAMP). Define User (Queryable) and NewUser (Insertable) structs in models/user.rs. Run diesel migration to generate schema.rs. Reference design.md Data Models section. | Restrictions: Do not modify any existing migrations, use UUID as primary key with gen_random_uuid(), ensure email has UNIQUE constraint, gender defaults to 0 | Success: Migration runs successfully, schema.rs is generated, User and NewUser structs compile without errors | Instructions: Mark this task as [-] in tasks.md before starting. After completion, log implementation with log-implementation tool, then mark as [x] in tasks.md._

- [ ] 2. 创建后端配置和数据库连接
  - Files: `backend/src/config.rs`, `backend/src/db.rs`, `backend/config/default.toml`, `backend/config/dev.toml`
  - 实现 TOML 多环境配置加载，建立 PostgreSQL 连接池
  - Purpose: 提供应用配置和数据库连接基础设施
  - _Leverage: config crate, diesel r2d2 连接池_
  - _Requirements: 1, 2_
  - _Prompt: Implement the task for spec user-authentication, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Rust Backend Developer specializing in application configuration and database connectivity | Task: Create config.rs to load TOML configuration files using the `config` crate with environment-based overrides (default.toml + dev.toml/prod.toml). Create db.rs to establish a Diesel r2d2 PostgreSQL connection pool. Config should include: server (host, port), database (url), jwt (secret, expiration_hours, remember_expiration_hours) sections. | Restrictions: Do not hardcode secrets, use environment variable overrides for sensitive values, connection pool size should be configurable | Success: Config loads correctly from TOML files, database pool connects to PostgreSQL, configuration is accessible throughout the application | Instructions: Mark this task as [-] in tasks.md before starting. After completion, log implementation with log-implementation tool, then mark as [x] in tasks.md._

- [ ] 3. 实现用户 Repository 层
  - Files: `backend/src/repositories/mod.rs`, `backend/src/repositories/user.rs`
  - 实现 UserRepository：create、find_by_email 方法
  - Purpose: 提供用户数据访问抽象
  - _Leverage: backend/src/models/user.rs, backend/src/db.rs_
  - _Requirements: 1, 2_
  - _Prompt: Implement the task for spec user-authentication, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Rust Backend Developer specializing in data access patterns and Diesel ORM | Task: Create UserRepository with methods: `create(conn, new_user: NewUser) -> Result<User>` and `find_by_email(conn, email: &str) -> Result<Option<User>>`. Use Diesel query DSL for type-safe database operations. Handle unique constraint violations for duplicate emails. | Restrictions: Do not include business logic in repository, return proper error types, use connection from pool (not owned connection) | Success: Both methods work correctly, duplicate email returns appropriate error, queries are type-safe and compile without warnings | Instructions: Mark this task as [-] in tasks.md before starting. After completion, log implementation with log-implementation tool, then mark as [x] in tasks.md._

- [ ] 4. 实现认证 Service 层
  - Files: `backend/src/services/mod.rs`, `backend/src/services/auth.rs`
  - 实现 register 和 login 业务逻辑，包含密码哈希、JWT 生成
  - Purpose: 封装认证核心业务逻辑
  - _Leverage: backend/src/repositories/user.rs, argon2 crate, jsonwebtoken crate_
  - _Requirements: 1, 2_
  - _Prompt: Implement the task for spec user-authentication, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Rust Backend Developer specializing in authentication and security | Task: Create AuthService with: `register(dto: RegisterDto) -> Result<User>` that validates input, hashes password with Argon2, calls UserRepository::create; `login(dto: LoginDto) -> Result<TokenResponse>` that finds user by email, verifies password with Argon2, generates JWT token. Token expiration: 24h default, 7 days if remember_me is true. JWT payload should include user id and expiration. Define RegisterDto, LoginDto, TokenResponse, UserInfo structs. | Restrictions: Never store plain text passwords, do not reveal whether email exists in login error messages (use generic "邮箱或密码错误"), validate all input fields in service layer | Success: Registration creates user with hashed password, login returns valid JWT, remember_me extends token expiration, invalid credentials return proper error | Instructions: Mark this task as [-] in tasks.md before starting. After completion, log implementation with log-implementation tool, then mark as [x] in tasks.md._

- [ ] 5. 实现 JWT 中间件和错误处理
  - Files: `backend/src/middleware/mod.rs`, `backend/src/middleware/auth.rs`, `backend/src/errors.rs`
  - 实现 JWT 验证中间件，统一错误响应格式
  - Purpose: 提供请求认证和统一错误处理
  - _Leverage: actix-web middleware, jsonwebtoken crate, backend/src/config.rs_
  - _Requirements: 2, 5_
  - _Prompt: Implement the task for spec user-authentication, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Rust Backend Developer specializing in middleware and error handling | Task: Create JWT authentication middleware for Actix-web that extracts Bearer token from Authorization header, validates it using jsonwebtoken crate, and injects user claims into request extensions. Create unified error handling with AppError enum (Unauthorized, BadRequest, Conflict, InternalError) implementing ResponseError trait with proper HTTP status codes and JSON error body format: `{ "error": "message" }`. | Restrictions: Do not panic on invalid tokens (return 401), do not expose internal error details to client, middleware should be optional (not applied to auth routes) | Success: Valid tokens pass through middleware with user claims available, invalid/expired tokens return 401, errors return consistent JSON format | Instructions: Mark this task as [-] in tasks.md before starting. After completion, log implementation with log-implementation tool, then mark as [x] in tasks.md._

- [ ] 6. 实现认证 Handler 和路由
  - Files: `backend/src/handlers/mod.rs`, `backend/src/handlers/auth.rs`, `backend/src/main.rs`
  - 实现 POST /api/auth/register 和 POST /api/auth/login 端点，配置 Actix-web 服务启动
  - Purpose: 暴露认证 API 端点，启动后端服务
  - _Leverage: backend/src/services/auth.rs, backend/src/middleware/auth.rs, backend/src/config.rs, backend/src/db.rs_
  - _Requirements: 1, 2, 5_
  - _Prompt: Implement the task for spec user-authentication, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Rust Backend Developer specializing in Actix-web API development | Task: Create auth handler with register and login functions. register: extract JSON body as RegisterDto, call AuthService::register, return 201 with user info. login: extract JSON body as LoginDto, call AuthService::login, return 200 with TokenResponse. Configure main.rs with Actix-web server: load config, create DB pool, set up CORS (allow frontend origin), register routes under /api/auth/*. | Restrictions: Do not apply JWT middleware to auth routes, validate Content-Type is application/json, configure CORS to allow credentials | Success: POST /api/auth/register creates user and returns 201, POST /api/auth/login returns JWT token, server starts and accepts requests, CORS allows frontend access | Instructions: Mark this task as [-] in tasks.md before starting. After completion, log implementation with log-implementation tool, then mark as [x] in tasks.md._

- [ ] 7. 初始化前端项目和基础配置
  - Files: `frontend/package.json`, `frontend/vite.config.ts`, `frontend/tailwind.config.ts`, `frontend/tsconfig.json`, `frontend/src/main.tsx`, `frontend/src/App.tsx`, `frontend/index.html`
  - 初始化 React + Vite + Tailwind + shadcn/ui 项目，配置科技蓝主题色
  - Purpose: 建立前端项目基础架构
  - _Leverage: Vite, React 18, Tailwind CSS, shadcn/ui_
  - _Requirements: 3, 4_
  - _Prompt: Implement the task for spec user-authentication, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Frontend Developer specializing in React project setup and design systems | Task: Initialize React 18 + TypeScript project with Vite. Install and configure Tailwind CSS and shadcn/ui. Set up path alias (@/ -> src/). Configure tech-blue theme in tailwind.config.ts: primary color as tech-blue (#1E88E5 or similar blue palette), extend shadcn/ui CSS variables accordingly. Create basic App.tsx with React Router setup (routes: /login, /register, /home). Set up Vite proxy to backend API. | Restrictions: Use pnpm as package manager, do not install unnecessary dependencies, ensure TypeScript strict mode | Success: Project builds without errors, Tailwind classes work, shadcn/ui components render with tech-blue theme, routing works between pages | Instructions: Mark this task as [-] in tasks.md before starting. After completion, log implementation with log-implementation tool, then mark as [x] in tasks.md._

- [ ] 8. 创建前端类型定义和 API Service
  - Files: `frontend/src/types/auth.ts`, `frontend/src/services/auth.ts`
  - 定义认证相关 TypeScript 类型，封装注册和登录 API 请求
  - Purpose: 提供类型安全的 API 调用层
  - _Leverage: frontend/src/types/, TanStack Query_
  - _Requirements: 1, 2_
  - _Prompt: Implement the task for spec user-authentication, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Frontend Developer specializing in TypeScript and API integration | Task: Create auth.ts types: RegisterRequest (nickname, email, password, gender), LoginRequest (email, password, remember_me), TokenResponse (token, user: UserInfo), UserInfo (id, nickname, email, gender). Create auth service with functions: `register(data: RegisterRequest) -> Promise<UserInfo>` calling POST /api/auth/register, `login(data: LoginRequest) -> Promise<TokenResponse>` calling POST /api/auth/login. Use fetch with proper headers and error handling. | Restrictions: Do not use axios (use native fetch), handle HTTP errors and parse error response body, do not store token in service layer | Success: Types are correctly defined, API calls work with proper request/response typing, errors are properly thrown with server message | Instructions: Mark this task as [-] in tasks.md before starting. After completion, log implementation with log-implementation tool, then mark as [x] in tasks.md._

- [ ] 9. 创建 Auth Store（Zustand）
  - Files: `frontend/src/stores/authStore.ts`
  - 实现认证状态管理：token 存储、登录/登出 actions、持久化
  - Purpose: 管理全局认证状态
  - _Leverage: Zustand, localStorage_
  - _Requirements: 2, 5_
  - _Prompt: Implement the task for spec user-authentication, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Frontend Developer specializing in state management | Task: Create Zustand auth store with state: token (string|null), user (UserInfo|null), isAuthenticated (boolean). Actions: setAuth(token, user) saves to localStorage and updates state, logout() clears localStorage and resets state, initialize() reads token from localStorage on app start. Token storage key: "cloudnote_token", user storage key: "cloudnote_user". | Restrictions: Do not store sensitive data beyond token and basic user info, handle localStorage unavailability gracefully, keep store minimal | Success: Login persists token to localStorage, page refresh restores auth state, logout clears all auth data, isAuthenticated correctly reflects state | Instructions: Mark this task as [-] in tasks.md before starting. After completion, log implementation with log-implementation tool, then mark as [x] in tasks.md._

- [ ] 10. 实现登录页面（两栏布局）
  - Files: `frontend/src/pages/Login.tsx`, `frontend/src/components/auth/LoginForm.tsx`, `frontend/src/components/auth/AdBanner.tsx`
  - 实现登录页面两栏居中布局：左栏广告图片，右栏登录表单
  - Purpose: 提供用户登录界面
  - _Leverage: shadcn/ui (Input, Button, Checkbox, Card), frontend/src/stores/authStore.ts, frontend/src/services/auth.ts_
  - _Requirements: 2, 3_
  - _Prompt: Implement the task for spec user-authentication, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Frontend Developer specializing in React UI and responsive layout | Task: Create Login page with horizontal two-column centered layout. Left column: AdBanner component displaying a promotional image (use placeholder image or gradient with product tagline). Right column: LoginForm component with email input, password input, "记住登录" checkbox, submit button, and "去注册" link. Apply tech-blue theme styling. On submit: call login API, store token via authStore, navigate to /home. Show error message on failure. Responsive: hide left column on small screens (below md breakpoint). | Restrictions: Do not implement actual ad rotation, use shadcn/ui components (Input, Button, Checkbox, Card), support Enter key submission | Success: Two-column layout renders correctly, login submits and navigates to /home on success, error displays on failure, responsive hides ad on mobile, tech-blue theme applied | Instructions: Mark this task as [-] in tasks.md before starting. After completion, log implementation with log-implementation tool, then mark as [x] in tasks.md._

- [ ] 11. 实现注册页面（居中表单）
  - Files: `frontend/src/pages/Register.tsx`, `frontend/src/components/auth/RegisterForm.tsx`
  - 实现注册页面居中表单布局，包含昵称、邮箱、密码、性别字段
  - Purpose: 提供用户注册界面
  - _Leverage: shadcn/ui (Input, Button, Select, Card), frontend/src/services/auth.ts_
  - _Requirements: 1, 4_
  - _Prompt: Implement the task for spec user-authentication, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Frontend Developer specializing in React forms and validation | Task: Create Register page with centered form card. RegisterForm component with: nickname input (2-20 chars), email input (email format validation), password input (min 8 chars), gender select (男/女/保密), submit button, "已有账号？去登录" link. Apply tech-blue theme. Real-time validation: show error below field on blur/change. On submit: call register API, navigate to /login on success, show error on failure (e.g., email already registered). | Restrictions: Use shadcn/ui components (Input, Button, Select, Card), validate on frontend before submitting, do not auto-login after registration | Success: Form renders with all fields, validation shows errors in real-time, successful registration navigates to login page, duplicate email shows proper error, tech-blue theme applied | Instructions: Mark this task as [-] in tasks.md before starting. After completion, log implementation with log-implementation tool, then mark as [x] in tasks.md._

- [ ] 12. 实现路由守卫和主页面
  - Files: `frontend/src/components/auth/AuthGuard.tsx`, `frontend/src/pages/Home.tsx`
  - 实现路由守卫组件和空白主页面占位
  - Purpose: 保护需要认证的路由，提供登录后落地页
  - _Leverage: React Router, frontend/src/stores/authStore.ts_
  - _Requirements: 5_
  - _Prompt: Implement the task for spec user-authentication, first run spec-workflow-guide to get the workflow guide then implement the task: Role: Frontend Developer specializing in React Router and authentication flows | Task: Create AuthGuard component that wraps protected routes: if not authenticated (check authStore), redirect to /login; if authenticated, render children. Create Home page as a simple blank page with minimal content (e.g., "欢迎使用 CloudNote" centered text) as placeholder for future main page. Update App.tsx routing: /login and /register are public, /home is wrapped with AuthGuard. Add redirect logic: authenticated users visiting /login or /register get redirected to /home. | Restrictions: Do not add complex logic to Home page (it's a placeholder), AuthGuard should check token existence in store, handle initial loading state | Success: Unauthenticated users are redirected to /login when accessing /home, authenticated users are redirected to /home when accessing /login or /register, Home page renders blank placeholder | Instructions: Mark this task as [-] in tasks.md before starting. After completion, log implementation with log-implementation tool, then mark as [x] in tasks.md._
