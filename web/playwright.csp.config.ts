import { defineConfig } from "@playwright/test";

// Configuración separada para la suite CSP de `migracion-convivencia-lectura`
// (R10): corre solo `e2e/csp.spec.ts`, sin tocar la suite normal de
// pantalla-inicio (`pnpm test:e2e` la ignora con testIgnore). Uso:
//   pnpm exec playwright test --config playwright.csp.config.ts
// Sirve la web compilada con la configuración de pruebas de la 7 (alias de
// Clerk falso, sin .env) desde el binario Rust real en modo servidor: el
// `WEB_DIR` es una carpeta temporal de este build, separada de `web/dist`.
export default defineConfig({
  outputDir: "test-results/csp",
  testDir: "./e2e",
  testMatch: "csp.spec.ts",
  timeout: 90_000,
  expect: { timeout: 10_000 },
  fullyParallel: false,
  workers: 1,
  reporter: "list",
  use: {
    baseURL: "http://127.0.0.1:4180",
    trace: "retain-on-failure",
  },
  projects: [
    { name: "escritorio", use: { viewport: { width: 1440, height: 900 } } },
    { name: "movil", use: { viewport: { width: 390, height: 844 } } },
  ],
  webServer: {
    command:
      'pnpm vite build --config e2e/vite.e2e.config.ts --outDir node_modules/.dist-csp && WEB_DIR="$PWD/node_modules/.dist-csp" ../api/target/debug/tracker-api',
    url: "http://127.0.0.1:4180/",
    reuseExistingServer: false,
    timeout: 300_000,
    env: {
      // Valores sintéticos de prueba, sin secretos ni .env: la API va
      // interceptada por Playwright y la base no se toca (pool perezoso).
      API_ADDR: "127.0.0.1:4180",
      DATABASE_URL: "postgres://sintetica@127.0.0.1:9/sintetica",
      CLERK_ISSUER: "https://clerk.e2e.invalid",
      CLERK_AUTHORIZED_PARTIES: "http://127.0.0.1:4180",
      VITE_CLERK_PUBLISHABLE_KEY: "pk_test_e2e_sintetica",
    },
  },
});
