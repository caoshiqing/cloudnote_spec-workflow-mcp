# Requirements Document

## Introduction

用户登录注册功能是 CloudNote 云笔记应用的基础模块，提供用户身份认证能力。包括用户注册、登录、记住登录状态等功能，确保用户数据的安全隔离和便捷访问。

## Alignment with Product Vision

本功能直接支撑产品的"用户认证"核心特性（product.md Key Features #4），为后续所有需要身份验证的功能提供基础。符合"数据安全"产品原则，通过严格的认证机制保护用户数据隔离。

## Requirements

### Requirement 1: 用户注册

**User Story:** As a 新用户, I want 通过填写基本信息注册账号, so that 我可以使用 CloudNote 的笔记服务

#### Acceptance Criteria

1. WHEN 用户访问注册页面 THEN 系统 SHALL 显示居中的注册表单，包含昵称、邮箱、密码、性别字段
2. WHEN 用户提交注册表单 AND 所有字段验证通过 THEN 系统 SHALL 创建用户账号并跳转到登录页面
3. WHEN 用户提交注册表单 AND 邮箱已被注册 THEN 系统 SHALL 显示"该邮箱已被注册"错误提示
4. WHEN 用户提交注册表单 AND 必填字段为空 THEN 系统 SHALL 在对应字段下方显示验证错误信息
5. IF 邮箱格式不合法 THEN 系统 SHALL 显示"请输入有效的邮箱地址"提示
6. IF 密码长度少于 8 位 THEN 系统 SHALL 显示"密码至少需要 8 个字符"提示

#### 字段定义

| 字段 | 类型 | 必填 | 验证规则 |
|------|------|------|----------|
| 昵称 | 文本 | 是 | 2-20 个字符 |
| 邮箱 | 邮箱 | 是 | 合法邮箱格式，全局唯一 |
| 密码 | 密码 | 是 | 至少 8 个字符 |
| 性别 | 选择 | 是 | 男/女/保密 |

### Requirement 2: 用户登录

**User Story:** As a 已注册用户, I want 通过邮箱和密码登录系统, so that 我可以访问我的笔记数据

#### Acceptance Criteria

1. WHEN 用户访问登录页面 THEN 系统 SHALL 显示两栏居中布局：左栏为广告宣传图片，右栏为登录表单
2. WHEN 用户输入正确的邮箱和密码并提交 THEN 系统 SHALL 验证通过并跳转到主页面（空白页）
3. WHEN 用户输入错误的邮箱或密码 THEN 系统 SHALL 显示"邮箱或密码错误"提示
4. WHEN 用户勾选"记住登录"并登录成功 THEN 系统 SHALL 延长 Token 有效期（7 天），关闭浏览器后再次访问无需重新登录
5. WHEN 用户未勾选"记住登录"并登录成功 THEN 系统 SHALL 使用短期 Token（24 小时），关闭浏览器后 Token 仍在有效期内保持登录
6. IF 用户未注册 THEN 登录表单下方 SHALL 提供"去注册"链接跳转到注册页面

#### 字段定义

| 字段 | 类型 | 必填 | 说明 |
|------|------|------|------|
| 邮箱 | 邮箱 | 是 | 合法邮箱格式 |
| 密码 | 密码 | 是 | 用户密码 |
| 记住登录 | 复选框 | 否 | 默认不勾选 |

### Requirement 3: 登录页面布局

**User Story:** As a 用户, I want 在登录页面看到产品宣传信息, so that 我能了解产品特色并建立信任感

#### Acceptance Criteria

1. WHEN 用户访问登录页面 THEN 系统 SHALL 显示水平两栏居中布局
2. WHEN 页面渲染完成 THEN 左栏 SHALL 显示广告宣传图片，右栏 SHALL 显示登录表单
3. WHEN 页面宽度不足以显示两栏 THEN 系统 SHALL 隐藏左栏广告图片，仅显示登录表单

### Requirement 4: 注册页面布局

**User Story:** As a 用户, I want 在简洁的页面中完成注册, so that 注册流程快速无干扰

#### Acceptance Criteria

1. WHEN 用户访问注册页面 THEN 系统 SHALL 显示居中的注册表单卡片
2. WHEN 页面渲染完成 THEN 注册表单 SHALL 包含所有必填字段和提交按钮
3. WHEN 注册表单显示时 THEN 表单下方 SHALL 提供"已有账号？去登录"链接

### Requirement 5: 登录成功跳转

**User Story:** As a 已登录用户, I want 登录后进入主页面, so that 我可以开始使用笔记功能

#### Acceptance Criteria

1. WHEN 用户登录成功 THEN 系统 SHALL 跳转到主页面（空白页，作为未来用户操作主页面的占位）
2. WHEN 未登录用户访问主页面 THEN 系统 SHALL 重定向到登录页面
3. WHEN 已登录用户访问登录/注册页面 THEN 系统 SHALL 重定向到主页面

## Non-Functional Requirements

### Code Architecture and Modularity
- **Single Responsibility Principle**: 认证相关的 Handler、Service、Repository 各自独立
- **Modular Design**: 前端登录/注册页面为独立路由组件，认证状态通过 Zustand store 管理
- **Clear Interfaces**: 后端 API 遵循 RESTful 规范，前后端通过 JSON 通信

### Performance
- 登录/注册 API 响应时间 < 200ms
- 页面首次加载 < 1.5s

### Security
- 密码使用 Argon2 算法哈希存储，不可逆
- JWT Token 签名验证，防止伪造
- 登录失败不暴露具体原因（统一提示"邮箱或密码错误"）
- 防止暴力破解：同一 IP 登录失败超过 5 次后限流

### Reliability
- 注册邮箱唯一性通过数据库唯一约束保证
- Token 过期后自动引导用户重新登录

### Usability
- 表单实时验证，输入时即时反馈错误
- 登录/注册页面符合科技蓝主题风格
- 支持键盘 Enter 提交表单
