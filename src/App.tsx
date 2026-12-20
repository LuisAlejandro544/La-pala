/**
 * Punto de entrada web mínimo ("Hello World") requerido únicamente para
 * mantener activo el entorno de previsualización mientras el juego 3D real
 * se construye en Rust + Vulkan 1.1 + Lua 5.5.1 + SVG 2 para Android (APK 64 bits).
 */
export default function App() {
  return (
    <main className="flex min-h-screen items-center justify-center bg-white text-neutral-900">
      <h1 className="text-4xl font-semibold tracking-tight">Hello World</h1>
    </main>
  );
}
