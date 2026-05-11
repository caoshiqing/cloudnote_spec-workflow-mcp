import { useAuthStore } from "@/stores/authStore";

export default function Home() {
  const user = useAuthStore((s) => s.user);

  return (
    <div className="min-h-screen flex items-center justify-center bg-gray-50">
      <div className="text-center">
        <h1 className="text-3xl font-bold text-gray-900 mb-2">
          欢迎使用 CloudNote
        </h1>
        {user && (
          <p className="text-gray-600">你好，{user.nickname}</p>
        )}
      </div>
    </div>
  );
}
