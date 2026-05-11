import type { RegisterRequest, LoginRequest, TokenResponse, UserInfo, ApiError } from "@/types/auth";

class AuthApiError extends Error {
  constructor(public message: string, public status: number) {
    super(message);
  }
}

async function handleResponse<T>(response: Response): Promise<T> {
  if (!response.ok) {
    const body: ApiError = await response.json().catch(() => ({ error: "网络连接失败，请稍后重试" }));
    throw new AuthApiError(body.error, response.status);
  }
  return response.json();
}

export async function register(data: RegisterRequest): Promise<UserInfo> {
  const response = await fetch("/api/auth/register", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(data),
  });
  return handleResponse<UserInfo>(response);
}

export async function login(data: LoginRequest): Promise<TokenResponse> {
  const response = await fetch("/api/auth/login", {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify(data),
  });
  return handleResponse<TokenResponse>(response);
}

export { AuthApiError };
