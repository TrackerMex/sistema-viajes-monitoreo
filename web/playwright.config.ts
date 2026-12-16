import { defineConfig } from "@playwright/test";

// Infraestructura de pruebas de navegador (pantalla-inicio, R20): se estrena
// aquí y la reusan las pantallas siguientes. Cuatro anchuras (visual-direction
// §4: referencia 1440 y 390; se revisan también 1024 y 768). Sin red real: la
// web corre con los stubs de Clerk de e2e/ y la API se simula con page.route
// (ver api-sintetica.ts); solo datos sintéticos, sin secretos ni .env.
export default defineConfig({
  testDir: "./e2e",
  testIgnore: "**/csp.spec.ts",
  timeout: 60_000,
  expect: { timeout: 10_000 },
  fullyParallel: false,
  workers: 1,
  reporter: "list",
  use: {
    baseURL: "http://127.0.0.1:4173",
    trace: "retain-on-failure",
  },
  projects: [
    { name: "1440", use: { viewport: { width: 1440, height: 900 } } },
    { name: "1024", use: { viewport: { width: 1024, height: 768 } } },
    { name: "768", use: { viewport: { width: 768, height: 1024 } } },
    { name: "390", use: { viewport: { width: 390, height: 844 } } },
  ],
  webServer: {
    // Vite con la configuración de e2e (alias de Clerk a los stubs).
    command: "pnpm vite --config e2e/vite.e2e.config.ts",
    url: "http://127.0.0.1:4173",
    reuseExistingServer: false,
    timeout: 120_000,
    env: {
      // Clave pública falsa de pruebas: con el stub de Clerk no sale a la red.
      VITE_CLERK_PUBLISHABLE_KEY: "pk_test_e2e_sintetica",
    },
  },
});
