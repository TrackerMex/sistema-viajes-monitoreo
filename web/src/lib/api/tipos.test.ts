import { readFile } from "node:fs/promises";
import openapiTS, { COMMENT_HEADER, astToString } from "openapi-typescript";
import { expect, it } from "vitest";

it("R27: tipos.ts coincide byte a byte con el contrato de la API", async () => {
  const contrato = new URL("./openapi.json", import.meta.url);
  const tipos = await readFile(new URL("./tipos.ts", import.meta.url), "utf8");
  const generado = COMMENT_HEADER + astToString(await openapiTS(contrato));
  expect(tipos, "ejecuta pnpm generar:api en web/").toBe(generado);
});
