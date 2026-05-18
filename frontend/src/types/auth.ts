export interface RegisterRequest {
  nickname: string;
  email: string;
  password: string;
  gender: number;
}

export interface LoginRequest {
  email: string;
  password: string;
  remember_me: boolean;
}

export interface TokenResponse {
  token: string;
  user: UserInfo;
}

export interface UserInfo {
  id: string;
  nickname: string;
  email: string;
  gender: number;
}

export interface ApiError {
  error: string;
}
