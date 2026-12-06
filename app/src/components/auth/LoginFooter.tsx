import Link from "next/link";

export function LoginFooter() {
  return (
    <>
      <p className="auth-footer">
        ¿No tienes cuenta? <Link href="/registro/">Regístrate</Link>
      </p>
      <p className="auth-note">
        Si el servidor no está disponible, tus datos financieros locales
        seguirán funcionando.
      </p>
    </>
  );
}