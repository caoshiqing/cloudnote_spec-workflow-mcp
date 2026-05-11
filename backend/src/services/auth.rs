use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use argon2::password_hash::SaltString;
use chrono::Utc;
use diesel::prelude::*;
use diesel::result::Error as DieselError;
use jsonwebtoken::{encode, EncodingKey, Header};
use serde::{Deserialize, Serialize};
use uuid::Uuid;

use crate::config::JwtConfig;
use crate::models::user::NewUser;
use crate::repositories::user::UserRepository;

#[derive(Debug, Deserialize)]
pub struct RegisterDto {
    pub nickname: String,
    pub email: String,
    pub password: String,
    pub gender: i16,
}

#[derive(Debug, Deserialize)]
pub struct LoginDto {
    pub email: String,
    pub password: String,
    pub remember_me: bool,
}

#[derive(Debug, Serialize)]
pub struct TokenResponse {
    pub token: String,
    pub user: UserInfo,
}

#[derive(Debug, Serialize, Clone)]
pub struct UserInfo {
    pub id: Uuid,
    pub nickname: String,
    pub email: String,
    pub gender: i16,
}

#[derive(Debug, Serialize, Deserialize)]
pub struct Claims {
    pub sub: String,
    pub exp: i64,
}

#[derive(Debug)]
pub enum AuthError {
    InvalidInput(String),
    Conflict(String),
    Unauthorized(String),
    Internal(String),
}

pub struct AuthService;

impl AuthService {
    pub fn register(conn: &mut PgConnection, dto: RegisterDto, _jwt_config: &JwtConfig) -> Result<UserInfo, AuthError> {
        if dto.nickname.len() < 2 || dto.nickname.len() > 20 {
            return Err(AuthError::InvalidInput("昵称长度需要在2-20个字符之间".into()));
        }
        if !dto.email.contains('@') {
            return Err(AuthError::InvalidInput("请输入有效的邮箱地址".into()));
        }
        if dto.password.len() < 8 {
            return Err(AuthError::InvalidInput("密码至少需要8个字符".into()));
        }
        if dto.gender < 0 || dto.gender > 2 {
            return Err(AuthError::InvalidInput("性别值无效".into()));
        }

        let password_hash = Self::hash_password(&dto.password)
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        let new_user = NewUser {
            nickname: dto.nickname,
            email: dto.email,
            password_hash,
            gender: dto.gender,
        };

        let user = UserRepository::create(conn, new_user).map_err(|e| {
            match e {
                DieselError::DatabaseError(diesel::result::DatabaseErrorKind::UniqueViolation, _) => {
                    AuthError::Conflict("该邮箱已被注册".into())
                }
                _ => AuthError::Internal(e.to_string()),
            }
        })?;

        Ok(UserInfo {
            id: user.id,
            nickname: user.nickname,
            email: user.email,
            gender: user.gender,
        })
    }

    pub fn login(conn: &mut PgConnection, dto: LoginDto, jwt_config: &JwtConfig) -> Result<TokenResponse, AuthError> {
        let user = UserRepository::find_by_email(conn, &dto.email)
            .map_err(|e| AuthError::Internal(e.to_string()))?
            .ok_or_else(|| AuthError::Unauthorized("邮箱或密码错误".into()))?;

        if !Self::verify_password(&dto.password, &user.password_hash) {
            return Err(AuthError::Unauthorized("邮箱或密码错误".into()));
        }

        let expiration_hours = if dto.remember_me {
            jwt_config.remember_expiration_hours
        } else {
            jwt_config.expiration_hours
        };

        let token = Self::generate_token(&user.id.to_string(), jwt_config, expiration_hours)
            .map_err(|e| AuthError::Internal(e.to_string()))?;

        Ok(TokenResponse {
            token,
            user: UserInfo {
                id: user.id,
                nickname: user.nickname,
                email: user.email,
                gender: user.gender,
            },
        })
    }

    fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
        let salt = SaltString::generate(&mut argon2::password_hash::rand_core::OsRng);
        let argon2 = Argon2::default();
        let hash = argon2.hash_password(password.as_bytes(), &salt)?;
        Ok(hash.to_string())
    }

    fn verify_password(password: &str, hash: &str) -> bool {
        let parsed_hash = match PasswordHash::new(hash) {
            Ok(h) => h,
            Err(_) => return false,
        };
        Argon2::default().verify_password(password.as_bytes(), &parsed_hash).is_ok()
    }

    fn generate_token(user_id: &str, jwt_config: &JwtConfig, expiration_hours: i64) -> Result<String, jsonwebtoken::errors::Error> {
        let exp = Utc::now().timestamp() + expiration_hours * 3600;
        let claims = Claims {
            sub: user_id.to_string(),
            exp,
        };
        encode(&Header::default(), &claims, &EncodingKey::from_secret(jwt_config.secret.as_bytes()))
    }
}
