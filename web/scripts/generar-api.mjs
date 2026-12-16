// R27. Producir primero las dos cadenas evita truncar el contrato si falla
// la compilación, la serialización de la CLI o la generación de los tipos.
import { execFileSync } from "node:child_process";
import { writeFile } from "node:fs/promises";
import openapiTS, { COMMENT_HEADER, astToString } from "openapi-typescript";

const contrato = execFileSync("cargo", ["run", "--quiet", "--locked", "--", "openapi"], {
  cwd: new URL("../../api/", import.meta.url),
  encoding: "utf8",
  stdio: ["ignore", "pipe", "inherit"],
});
const tipos = COMMENT_HEADER + astToString(await openapiTS(JSON.parse(contrato)));
const destino = new URL("../src/lib/api/", import.meta.url);
await writeFile(new URL("openapi.json", destino), contrato);
await writeFile(new URL("tipos.ts", destino), tipos);
