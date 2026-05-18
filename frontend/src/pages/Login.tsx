import AdBanner from "@/components/auth/AdBanner";
import LoginForm from "@/components/auth/LoginForm";

export default function Login() {
  return (
    <div className="min-h-screen flex items-center justify-center bg-gray-50 p-4">
      <div className="flex bg-white rounded-2xl shadow-lg overflow-hidden max-w-4xl w-full">
        <AdBanner />
        <div className="flex-1 flex items-center justify-center">
          <LoginForm />
        </div>
      </div>
    </div>
  );
}
