import { Routes, Route, Navigate } from "react-router-dom";

function Login() {
  return <div>Login Page</div>;
}

function Register() {
  return <div>Register Page</div>;
}

function Home() {
  return <div>Home Page</div>;
}

export default function App() {
  return (
    <Routes>
      <Route path="/login" element={<Login />} />
      <Route path="/register" element={<Register />} />
      <Route path="/home" element={<Home />} />
      <Route path="*" element={<Navigate to="/login" replace />} />
    </Routes>
  );
}
