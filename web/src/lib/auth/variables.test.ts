// migracion-auth-roles, R35: al navegador solo llega VITE_CLERK_PUBLISHABLE_KEY.
import { mkdtemp, readdir, readFile, rm } from "node:fs/promises";
import { tmpdir } from "node:os";
import { join, relative } from "node:path";
import { fileURLToPath } from "node:url";

import { build } from "vite";
import { afterAll, describe, expect, it } from "vitest";

const WEB = fileURLToPath(new URL("../../../", import.meta.url));
const SRC = join(WEB, "src");

// Los prefijos se arman al correr: ni este archivo ni el historial llevan
// algo con forma de clave (gitleaks).
const prefijo = (...partes: string[]) => partes.join("_") + "_";
const MARCADOR_PUBLICABLE = "marcadorpublicable" + "a1b2c3";
const MARCADOR_SECRETO = "marcadorsecreto" + "d4e5f6";
const MARCADOR_OTRA = "marcadorotra" + "g7h8i9";

async function archivos(carpeta: string): Promise<string[]> {
  const entradas = await readdir(carpeta, { recursive: true, withFileTypes: true });
  return entradas.filter((e) => e.isFile()).map((e) => join(e.parentPath, e.name));
}

const temporales: string[] = [];
afterAll(async () => {
  await Promise.all(temporales.map((t) => rm(t, { recursive: true, force: true })));
});

describe("R35: variables de entorno en la web", () => {
  it("R35: la salida del build lleva la clave publicable y nada de la secreta", async () => {
    const salida = await mkdtemp(join(tmpdir(), "tracker-web-r35-"));
    temporales.push(salida);
    const antes = { ...process.env };
    process.env["VITE_CLERK_PUBLISHABLE_KEY"] = prefijo("pk", "test") + MARCADOR_PUBLICABLE;
    process.env["CLERK_SECRET_KEY"] = prefijo("sk", "test") + MARCADOR_SECRETO;
    process.env["VITE_OTRA_VARIABLE"] = MARCADOR_OTRA;
    process.env["NODE_ENV"] = "production";
    try {
      await build({
        root: WEB,
        mode: "production",
        configFile: join(WEB, "vite.config.ts"),
        logLevel: "silent",
        build: { outDir: salida, emptyOutDir: true },
      });
    } finally {
      process.env = antes;
    }

    let todo = "";
    for (const archivo of await archivos(salida)) {
      todo += await readFile(archivo, "utf8");
    }
    expect(todo).toContain(MARCADOR_PUBLICABLE);
    for (const prohibido of [
      MARCADOR_SECRETO,
      MARCADOR_OTRA,
      prefijo("sk", "test"),
      prefijo("sk", "live"),
      ["CLERK", "SECRET", "KEY"].join("_"),
    ]) {
      expect(todo, `la salida contiene ${prohibido}`).not.toContain(prohibido);
    }
  }, 120_000);

  it("R35: ningún archivo de web/src lee otra variable del entorno de Vite", async () => {
    const permitidas = ["VITE_CLERK_PUBLISHABLE_KEY", "MODE", "DEV", "PROD", "BASE_URL", "SSR"];
    // Armado al correr para que este archivo no se encuentre a sí mismo.
    const lectura = new RegExp(
      ["import", "meta", "env"].join("\\s*\\.\\s*") + "(\\s*\\.\\s*\\w+)?",
      "g",
    );
    const indebidas: string[] = [];
    for (const archivo of await archivos(SRC)) {
      const texto = await readFile(archivo, "utf8");
      for (const lecturaEncontrada of texto.matchAll(lectura)) {
        const nombre = lecturaEncontrada[1]?.replace(/[\s.]/g, "");
        if (nombre === undefined || !permitidas.includes(nombre)) {
          indebidas.push(`${relative(WEB, archivo)}: ${lecturaEncontrada[0]}`);
        }
      }
    }
    expect(indebidas).toEqual([]);
  });
});
