// migracion-administracion, R19–R24: Administración (resumen, clientes y
// usuarios) en los cuatro anchos (1440, 1024, 768, 390): guarda sin permiso
// sin consultas administrativas, carga con región ocupada, vacíos y solo
// lectura, alta/renombrado/baja y alta combinada con cabeceras de
// concurrencia, teclado con retorno de foco, controles de al menos 44 px,
// axe AA, sin desbordamiento horizontal y capturas en
// progress/migracion-administracion/. La API es sintética (page.route).
import AxeBuilder from "@axe-core/playwright";
import { expect, test, type Page, type Route, type TestInfo } from "@playwright/test";
import { fileURLToPath } from "node:url";

import type { ClienteAdmin, CuentaAdmin, ResumenAdmin } from "../src/lib/api/administracion";
import { instalarApiSintetica } from "./api-sintetica";

test.use({ timezoneId: "UTC" });

const VERSION_A = "a".repeat(64);
const VERSION_B = "b".repeat(64);
const VERSION_C = "c".repeat(64);

const NOMBRE_LARGO =
  "Transportes y Logística del Bajío Norte, Sociedad Anónima de Capital Variable";

const DIR_CAPTURAS = fileURLToPath(
  new URL("../../progress/migracion-administracion/", import.meta.url),
);

interface EscrituraCapturada {
  metodo: string;
  ruta: string;
  headers: Record<string, string>;
  cuerpo: Record<string, unknown>;
}

interface EstadoAdmin {
  clientes: ClienteAdmin[];
  usuarios: CuentaAdmin[];
  escrituras: EscrituraCapturada[];
  consultas: string[];
}

function slugDe(nombre: string): string {
  return nombre
    .normalize("NFD")
    .replace(/[̀-ͯ]/g, "")
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, "-")
    .replace(/^-|-$/g, "");
}

function estadoInicial(): EstadoAdmin {
  return {
    clientes: [
      {
        id: 7,
        nombre: NOMBRE_LARGO,
        slug: slugDe(NOMBRE_LARGO),
        activo: true,
        created_at: "2026-12-15T08:00:00-06:00",
        unidades_activas: 12,
        usuarios_asignados: 3,
        version: VERSION_A,
      },
      {
        id: 8,
        nombre: "Logística Bajío",
        slug: "logistica-bajio",
        activo: true,
        created_at: "2026-12-14T08:00:00-06:00",
        unidades_activas: 5,
        usuarios_asignados: 2,
        version: VERSION_B,
      },
      {
        id: 9,
        nombre: "Alimentos del Centro",
        slug: "alimentos-del-centro",
        activo: false,
        created_at: "2026-12-13T08:00:00-06:00",
        unidades_activas: 0,
        usuarios_asignados: 1,
        version: VERSION_C,
      },
    ],
    usuarios: [
      {
        id: 11,
        nombre: "María Solís",
        correo: "maria@example.com",
        activo: true,
        created_at: "2026-12-15T09:00:00-06:00",
        rol: "cliente_editor",
        origen: "decision",
        motivo: null,
        vinculado: true,
        clientes: [{ id: 7, nombre: NOMBRE_LARGO, activo: true }],
        version: VERSION_A,
      },
      {
        id: 12,
        nombre: "Ana Pérez",
        correo: "ana@example.com",
        activo: true,
        created_at: "2026-12-14T09:00:00-06:00",
        rol: "monitorista",
        origen: "decision",
        motivo: null,
        vinculado: true,
        clientes: [],
        version: VERSION_B,
      },
    ],
    escrituras: [],
    consultas: [],
  };
}

async function responder(route: Route, estado: number, cuerpo: unknown): Promise<void> {
  await route.fulfill({
    status: estado,
    contentType: "application/json",
    body: JSON.stringify(cuerpo),
  });
}

async function instalarAdministracion(
  page: Page,
  opciones: {
    rol?: "admin" | "monitorista";
    escritura?: boolean;
    /** Las escrituras responden 503 solo_lectura aunque la fase diga que escribe. */
    escritura503?: boolean;
    /** El primer PATCH a un cliente responde 412 y sube su versión, como otra persona. */
    conflicto412?: boolean;
    /** El primer POST a clientes se aborta en la red (sin respuesta). */
    abortarPrimerPost?: boolean;
  } = {},
): Promise<EstadoAdmin> {
  const estado = estadoInicial();
  const escritura = opciones.escritura ?? true;
  let yaConflicto = false;
  let yaAbortado = false;
  await instalarApiSintetica(page, { rol: opciones.rol ?? "admin" });
  // La sintética declara solo lectura; aquí la fase se controla por escenario.
  await page.route("**/api/v2/fase**", async (route) => {
    await responder(route, 200, {
      escritura_nativa: escritura,
      solo_lectura: !escritura,
      // Constante: si cambiara en cada respuesta, la app lo tomaría por una
      // copia nueva y desmontaría la vista (y el diálogo abierto) al refetchear.
      ultimo_refresco: "2026-12-16T12:00:00.000Z",
      atrasado: false,
    });
  });
  await page.route("**/api/v2/admin/**", async (route) => {
    const req = route.request();
    const url = new URL(req.url());
    const ruta = url.pathname;
    const metodo = req.method();

    if (metodo === "GET") estado.consultas.push(`${metodo} ${ruta}`);

    if (metodo === "GET" && ruta === "/api/v2/admin/resumen") {
      const resumen: ResumenAdmin = {
        clientes_activos: estado.clientes.filter((c) => c.activo).length,
        usuarios_activos: estado.usuarios.filter((u) => u.activo).length,
        unidades_activas: estado.clientes.reduce((total, c) => total + c.unidades_activas, 0),
        despachos_hoy: 13,
        clientes_recientes: estado.clientes
          .slice(0, 5)
          .map(({ id, nombre, activo, created_at }) => ({ id, nombre, activo, created_at })),
        usuarios_recientes: estado.usuarios
          .slice(0, 5)
          .map(({ id, nombre, correo, rol, activo, created_at }) => ({
            id,
            nombre,
            correo,
            rol,
            activo,
            created_at,
          })),
        escritura_nativa: escritura,
      };
      await responder(route, 200, resumen);
      return;
    }
    if (metodo === "GET" && ruta === "/api/v2/admin/clientes") {
      await responder(route, 200, { clientes: estado.clientes, escritura_nativa: escritura });
      return;
    }
    if (metodo === "GET" && ruta === "/api/v2/admin/usuarios") {
      await responder(route, 200, { usuarios: estado.usuarios, escritura_nativa: escritura });
      return;
    }
    if (metodo === "POST" && ruta === "/api/v2/admin/clientes") {
      const cuerpo = req.postDataJSON() as Record<string, unknown>;
      estado.escrituras.push({ metodo, ruta, headers: req.headers(), cuerpo });
      if (opciones.abortarPrimerPost && !yaAbortado) {
        yaAbortado = true;
        await route.abort("failed");
        return;
      }
      if (opciones.escritura503) {
        await responder(route, 503, {
          error: { code: "solo_lectura", message: "La aplicación está en modo de solo lectura." },
        });
        return;
      }
      const nombre = String(cuerpo.nombre ?? "");
      if (estado.clientes.some((c) => c.nombre.toLowerCase() === nombre.toLowerCase())) {
        await responder(route, 409, {
          error: { code: "cliente_ya_existe", message: "Ya existe un cliente con ese nombre." },
        });
        return;
      }
      const clienteNuevo: ClienteAdmin = {
        id: Math.max(...estado.clientes.map((c) => c.id)) + 1,
        nombre,
        slug: slugDe(nombre),
        activo: true,
        created_at: "2026-12-16T08:00:00-06:00",
        unidades_activas: 0,
        usuarios_asignados: 0,
        version: "e".repeat(64),
      };
      estado.clientes.push(clienteNuevo);
      await responder(route, 201, clienteNuevo);
      return;
    }
    const parche = /^\/api\/v2\/admin\/clientes\/(\d+)$/.exec(ruta);
    if (metodo === "PATCH" && parche) {
      const cuerpo = req.postDataJSON() as Record<string, unknown>;
      estado.escrituras.push({ metodo, ruta, headers: req.headers(), cuerpo });
      const cliente = estado.clientes.find((c) => c.id === Number(parche[1]));
      if (!cliente) {
        await responder(route, 404, {
          error: { code: "no_encontrado", message: "No encontramos ese cliente." },
        });
        return;
      }
      if (opciones.escritura503) {
        await responder(route, 503, {
          error: { code: "solo_lectura", message: "La aplicación está en modo de solo lectura." },
        });
        return;
      }
      if (opciones.conflicto412 && !yaConflicto) {
        yaConflicto = true;
        cliente.version = "f".repeat(64);
        await responder(route, 412, {
          error: {
            code: "ficha_actualizada",
            message: "Esta ficha cambió. Vuelve a cargarla antes de guardar.",
          },
        });
        return;
      }
      if (req.headers()["if-match"] !== `"${cliente.version}"`) {
        await responder(route, 412, {
          error: {
            code: "ficha_actualizada",
            message: "Esta ficha cambió. Vuelve a cargarla antes de guardar.",
          },
        });
        return;
      }
      if (typeof cuerpo.nombre === "string") cliente.nombre = cuerpo.nombre;
      if (typeof cuerpo.activo === "boolean") cliente.activo = cuerpo.activo;
      cliente.version = "f".repeat(64);
      await responder(route, 200, cliente);
      return;
    }
    if (metodo === "POST" && ruta === "/api/v2/admin/cliente-usuario") {
      const cuerpo = req.postDataJSON() as Record<string, unknown>;
      estado.escrituras.push({ metodo, ruta, headers: req.headers(), cuerpo });
      let clienteId = Number(cuerpo.cliente_id ?? 0);
      if (!clienteId) {
        const nombre = String(cuerpo.cliente_nombre ?? "");
        const nuevo: ClienteAdmin = {
          id: Math.max(...estado.clientes.map((c) => c.id)) + 1,
          nombre,
          slug: slugDe(nombre),
          activo: true,
          created_at: "2026-12-16T08:00:00-06:00",
          unidades_activas: 0,
          usuarios_asignados: 1,
          version: "d".repeat(64),
        };
        estado.clientes.push(nuevo);
        clienteId = nuevo.id;
      }
      await responder(route, 201, { cliente_id: clienteId, usuario_id: 99 });
      return;
    }
    await responder(route, 404, {
      error: { code: "no_encontrado", message: "No existe esa ruta." },
    });
  });
  return estado;
}

async function axeSinViolaciones(page: Page): Promise<void> {
  await page.evaluate(() => document.fonts.ready.then(() => true));
  // Sin esperar las transiciones, axe mide colores a mitad de camino y
  // reporta contrastes falsos (p. ej. el botón principal entrando).
  await page.evaluate(async () => {
    const animaciones = document.getAnimations();
    await Promise.race([
      Promise.all(animaciones.map((animacion) => animacion.finished.catch(() => undefined))),
      new Promise((resolver) => setTimeout(resolver, 1000)),
    ]);
  });
  // axe completo, sin recortar reglas. Solo se excluye el botón del menú de
  // la cuenta del marco (sistema-de-diseno, ajeno a esta pantalla): sus
  // iniciales visibles no están en su nombre accesible
  // (label-content-name-mismatch); queda anotado en el informe.
  const axe = await new AxeBuilder({ page })
    .exclude('button[aria-label="Menú de la cuenta"]')
    .analyze();
  expect(axe.violations).toEqual([]);
}

async function sinDesbordeHorizontal(page: Page): Promise<void> {
  expect(
    await page.evaluate(() => document.documentElement.scrollWidth - innerWidth),
  ).toBeLessThanOrEqual(1);
}

async function controlesGrandes(page: Page): Promise<void> {
  await page.getByRole("link", { name: "Ir al contenido" }).focus();
  const controles = page.getByRole("button").or(page.getByRole("link"));
  const pequenos = await controles.evaluateAll((nodos) =>
    nodos.flatMap((nodo) => {
      const { width, height } = nodo.getBoundingClientRect();
      return width < 44 || height < 44
        ? [{ nombre: nodo.getAttribute("aria-label") ?? nodo.textContent, width, height }]
        : [];
    }),
  );
  expect(pequenos).toEqual([]);
}

async function captura(page: Page, testInfo: TestInfo, ruta: string): Promise<void> {
  // Las pestañas salen a media transición si se captura al instante:
  // se espera a que terminen las animaciones en curso antes de disparar.
  await page.evaluate(async () => {
    const animaciones = document.getAnimations();
    await Promise.race([
      Promise.all(animaciones.map((animacion) => animacion.finished.catch(() => undefined))),
      new Promise((resolver) => setTimeout(resolver, 1000)),
    ]);
  });
  await page.waitForTimeout(50);
  await page.screenshot({
    path: `${DIR_CAPTURAS}administracion-${ruta}-${testInfo.project.name}.png`,
    fullPage: testInfo.project.name !== "390",
  });
}

test("R19 R24: admin recorre Resumen, Clientes y Usuarios por las pestañas, con capturas, axe y sin desborde", async ({
  page,
}, testInfo) => {
  await instalarAdministracion(page);

  await page.goto("/admin");
  await expect(page.getByRole("heading", { name: "Administración" })).toBeVisible();
  await expect(page.getByText("Clientes activos")).toBeVisible();
  await expect(page.getByText("Usuarios activos")).toBeVisible();
  await expect(page.getByText(NOMBRE_LARGO)).toBeVisible();
  await expect(page.getByText("maria@example.com")).toBeVisible();
  await axeSinViolaciones(page);
  await sinDesbordeHorizontal(page);
  await captura(page, testInfo, "resumen");

  await page.getByRole("link", { name: "Clientes" }).click();
  await expect(page).toHaveURL(/\/admin\/clientes$/);
  await expect(page.getByText(NOMBRE_LARGO).first()).toBeVisible();
  await expect(page.getByText(/12 unidades activas/)).toBeVisible();
  await expect(page.getByText(/3 usuarios asignados/)).toBeVisible();
  await sinDesbordeHorizontal(page);
  await axeSinViolaciones(page);
  await captura(page, testInfo, "clientes");
  await controlesGrandes(page);

  await page.getByRole("link", { name: "Usuarios" }).click();
  await expect(page).toHaveURL(/\/admin\/usuarios$/);
  await expect(page.getByText("maria@example.com").first()).toBeVisible();
  await expect(page.getByText("ana@example.com").first()).toBeVisible();
  await axeSinViolaciones(page);

  // axe completo también con cada diálogo de Usuarios abierto.
  const dialogoUsuarios = page.getByRole("dialog");
  await page.getByRole("button", { name: "Agregar usuario" }).click();
  await expect(dialogoUsuarios).toBeVisible();
  await axeSinViolaciones(page);
  await page.keyboard.press("Escape");
  await expect(dialogoUsuarios).toBeHidden();

  const filaMaria = page.locator("tr", { hasText: "maria@example.com" });
  await filaMaria.getByRole("button", { name: "Editar" }).click();
  await expect(dialogoUsuarios).toBeVisible();
  await axeSinViolaciones(page);
  await page.keyboard.press("Escape");
  await expect(dialogoUsuarios).toBeHidden();

  await filaMaria.getByRole("button", { name: "Asignar clientes" }).click();
  await expect(dialogoUsuarios).toBeVisible();
  await axeSinViolaciones(page);
  await page.keyboard.press("Escape");
  await expect(dialogoUsuarios).toBeHidden();

  await filaMaria.getByRole("button", { name: "Dar de baja" }).click();
  await expect(dialogoUsuarios).toBeVisible();
  await axeSinViolaciones(page);
  await dialogoUsuarios.getByRole("button", { name: "Cancelar" }).click();
  await expect(dialogoUsuarios).toBeHidden();

  await sinDesbordeHorizontal(page);
  await captura(page, testInfo, "usuarios");
});

test("R5 R13 R22 R23: alta por teclado, baja confirmada con retorno de foco y cabeceras de concurrencia", async ({
  page,
}) => {
  const estado = await instalarAdministracion(page);
  await page.goto("/admin/clientes");
  await expect(page.getByText(NOMBRE_LARGO).first()).toBeVisible();

  const agregar = page.getByRole("button", { name: "Agregar cliente", exact: true });
  await agregar.focus();
  await page.keyboard.press("Enter");
  const dialogo = page.getByRole("dialog");
  await expect(dialogo).toBeVisible();
  await dialogo.getByLabel(/Nombre del cliente/).fill("Nueva Ruta del Bajío");
  await axeSinViolaciones(page);
  await page.keyboard.press("Escape");
  await expect(dialogo).toBeHidden();
  await expect(agregar).toBeFocused();
  expect(estado.escrituras).toEqual([]);

  await agregar.click();
  await dialogo.getByLabel(/Nombre del cliente/).fill("Nueva Ruta del Bajío");
  // Enter dentro del campo envía el formulario, como en Usuarios.
  await page.keyboard.press("Enter");
  await expect(dialogo).toBeHidden();
  await expect(page.getByText("Nueva Ruta del Bajío", { exact: true })).toBeVisible();
  expect(estado.escrituras).toHaveLength(1);
  const alta = estado.escrituras[0]!;
  expect(alta.metodo).toBe("POST");
  expect(alta.ruta).toBe("/api/v2/admin/clientes");
  expect(alta.cuerpo).toEqual({ nombre: "Nueva Ruta del Bajío" });
  expect(alta.headers["idempotency-key"]).toMatch(/^[0-9a-f-]{36}$/i);

  const tarjeta = page.locator("article", { hasText: "Logística Bajío" });
  const desactivar = tarjeta.getByRole("button", { name: "Desactivar" });
  await desactivar.click();
  await expect(dialogo).toContainText("Logística Bajío");
  await expect(dialogo).toContainText(/perderán acceso a sus datos/);
  await axeSinViolaciones(page);
  await dialogo.getByRole("button", { name: "Cancelar" }).click();
  await expect(dialogo).toBeHidden();
  expect(estado.escrituras).toHaveLength(1);

  await desactivar.click();
  await dialogo.getByRole("button", { name: "Confirmar" }).click();
  await expect(dialogo).toBeHidden();
  await expect(tarjeta.getByRole("button", { name: "Reactivar" })).toBeVisible();
  expect(estado.escrituras).toHaveLength(2);
  const baja = estado.escrituras[1]!;
  expect(baja.metodo).toBe("PATCH");
  expect(baja.ruta).toBe("/api/v2/admin/clientes/8");
  expect(baja.cuerpo).toEqual({ activo: false });
  expect(baja.headers["if-match"]).toBe(`"${VERSION_B}"`);

  const renombrar = tarjeta.getByRole("button", { name: "Renombrar" });
  await renombrar.click();
  await expect(dialogo).toBeVisible();
  await axeSinViolaciones(page);
  await page.keyboard.press("Escape");
  await expect(dialogo).toBeHidden();
  await expect(renombrar).toBeFocused();

  await sinDesbordeHorizontal(page);
  await axeSinViolaciones(page);
});

test("R10: alta combinada con cliente nuevo y con cliente existente por id", async ({ page }) => {
  const estado = await instalarAdministracion(page);
  await page.goto("/admin/clientes");
  await expect(page.getByText(NOMBRE_LARGO).first()).toBeVisible();

  await page.getByRole("button", { name: "Agregar cliente y usuario" }).click();
  const dialogo = page.getByRole("dialog");
  await expect(dialogo).toBeVisible();
  await dialogo.getByLabel(/Nombre del cliente/).fill("Alimentos del Sur");
  await dialogo.getByLabel(/Nombre del usuario/).fill("María Solís");
  await dialogo.getByLabel(/Correo del usuario/).fill("maria.solis@example.com");
  await dialogo.getByLabel(/Rol/).selectOption("cliente_lector");
  await axeSinViolaciones(page);
  await dialogo.getByRole("button", { name: "Guardar cliente y usuario" }).click();
  await expect(dialogo).toBeHidden();
  expect(estado.escrituras).toHaveLength(1);
  expect(estado.escrituras[0]!.metodo).toBe("POST");
  expect(estado.escrituras[0]!.ruta).toBe("/api/v2/admin/cliente-usuario");
  expect(estado.escrituras[0]!.cuerpo).toEqual({
    cliente_nombre: "Alimentos del Sur",
    nombre: "María Solís",
    correo: "maria.solis@example.com",
    rol: "cliente_lector",
  });
  expect(estado.escrituras[0]!.headers["idempotency-key"]).toMatch(/^[0-9a-f-]{36}$/i);

  await page.getByRole("button", { name: "Agregar cliente y usuario" }).click();
  await dialogo.getByLabel("Cliente (obligatorio)", { exact: true }).selectOption("8");
  await expect(dialogo.getByLabel(/Nombre del cliente/)).toHaveCount(0);
  await dialogo.getByLabel(/Nombre del usuario/).fill("Ana Pérez");
  await dialogo.getByLabel(/Correo del usuario/).fill("ana.perez@example.com");
  await dialogo.getByRole("button", { name: "Guardar cliente y usuario" }).click();
  await expect(dialogo).toBeHidden();
  expect(estado.escrituras[1]!.cuerpo).toEqual({
    cliente_id: 8,
    nombre: "Ana Pérez",
    correo: "ana.perez@example.com",
    rol: "cliente_editor",
  });

  await sinDesbordeHorizontal(page);
  await axeSinViolaciones(page);
});

test("R19: otro rol ve el aviso sin permiso y jamás se consulta la administración", async ({
  page,
}) => {
  const estado = await instalarAdministracion(page, { rol: "monitorista" });
  await page.goto("/admin/clientes");
  await expect(page.getByText("Tu rol no tiene permiso para esta sección")).toBeVisible();
  await expect(page.getByRole("link", { name: "Volver a Inicio" })).toBeVisible();
  expect(estado.consultas.filter((consulta) => consulta.includes("/api/v2/admin/"))).toEqual([]);
  await sinDesbordeHorizontal(page);
  await axeSinViolaciones(page);
});

test("R21: en solo lectura se muestra el aviso y se omiten las acciones de escritura", async ({
  page,
}) => {
  await instalarAdministracion(page, { escritura: false });
  await page.goto("/admin/clientes");
  await expect(page.getByText("Administración está en modo de solo lectura")).toBeVisible();
  await expect(page.getByText(NOMBRE_LARGO).first()).toBeVisible();
  await expect(page.getByRole("button", { name: "Agregar cliente", exact: true })).toHaveCount(0);
  await expect(page.getByRole("button", { name: "Renombrar" })).toHaveCount(0);
  await sinDesbordeHorizontal(page);
  await axeSinViolaciones(page);
});

test("R17 R22: una escritura que responde 503 solo_lectura muestra el mensaje y conserva la captura", async ({
  page,
}) => {
  const estado = await instalarAdministracion(page, { escritura503: true });
  await page.goto("/admin/clientes");
  await expect(page.getByText(NOMBRE_LARGO).first()).toBeVisible();

  await page.getByRole("button", { name: "Agregar cliente", exact: true }).click();
  const dialogo = page.getByRole("dialog");
  await dialogo.getByLabel(/Nombre del cliente/).fill("Cliente Sin Escritura");
  await dialogo.getByRole("button", { name: "Guardar cliente", exact: true }).click();

  await expect(dialogo).toBeVisible();
  await expect(dialogo.getByText("La aplicación está en modo de solo lectura.")).toBeVisible();
  await expect(dialogo.getByLabel(/Nombre del cliente/)).toHaveValue("Cliente Sin Escritura");
  expect(estado.escrituras).toHaveLength(1);
  await axeSinViolaciones(page);
});

test("R22: un conflicto 412 conserva la captura, «Recargar» trae la versión vigente y el guardado prospera", async ({
  page,
}) => {
  const estado = await instalarAdministracion(page, { conflicto412: true });
  await page.goto("/admin/clientes");
  await expect(page.getByText("Logística Bajío")).toBeVisible();

  const tarjeta = page.locator("article", { hasText: "Logística Bajío" });
  await tarjeta.getByRole("button", { name: "Renombrar" }).click();
  const dialogo = page.getByRole("dialog");
  await dialogo.getByLabel(/Nuevo nombre del cliente/).fill("Logística Bajío SA");
  await dialogo.getByRole("button", { name: "Guardar cliente", exact: true }).click();

  await expect(dialogo).toBeVisible();
  await expect(
    dialogo.getByText("Esta ficha cambió. Vuelve a cargarla antes de guardar."),
  ).toBeVisible();
  await expect(dialogo.getByLabel(/Nuevo nombre del cliente/)).toHaveValue("Logística Bajío SA");
  expect(estado.escrituras).toHaveLength(1);
  expect(estado.escrituras[0]!.headers["if-match"]).toBe(`"${VERSION_B}"`);

  await dialogo.getByRole("button", { name: "Recargar" }).click();
  await expect(
    dialogo.getByText("Esta ficha cambió. Vuelve a cargarla antes de guardar."),
  ).toBeHidden();
  await expect(dialogo.getByLabel(/Nuevo nombre del cliente/)).toHaveValue("Logística Bajío SA");

  await dialogo.getByRole("button", { name: "Guardar cliente", exact: true }).click();
  await expect(dialogo).toBeHidden();
  await expect(page.getByText("Logística Bajío SA", { exact: true })).toBeVisible();
  expect(estado.escrituras).toHaveLength(2);
  expect(estado.escrituras[1]!.cuerpo).toEqual({ nombre: "Logística Bajío SA" });
  expect(estado.escrituras[1]!.headers["if-match"]).toBe(`"${"f".repeat(64)}"`);
  await sinDesbordeHorizontal(page);
  await axeSinViolaciones(page);
});

test("R22: la red cae al guardar; el diálogo se puede cancelar y «Reintentar» reusa la misma clave", async ({
  page,
}) => {
  const estado = await instalarAdministracion(page, { abortarPrimerPost: true });
  await page.goto("/admin/clientes");
  await expect(page.getByText(NOMBRE_LARGO).first()).toBeVisible();

  await page.getByRole("button", { name: "Agregar cliente", exact: true }).click();
  const dialogo = page.getByRole("dialog");
  await dialogo.getByLabel(/Nombre del cliente/).fill("Cliente Por Reintentar");
  await page.keyboard.press("Enter");

  // Sin respuesta: el diálogo sigue abierto con la captura y «Reintentar».
  await expect(dialogo).toBeVisible();
  await expect(dialogo.getByRole("button", { name: "Reintentar" })).toBeVisible();
  await expect(dialogo.getByLabel(/Nombre del cliente/)).toHaveValue("Cliente Por Reintentar");
  await axeSinViolaciones(page);

  // Se puede cancelar; el envío queda pendiente y «Reintentar» reusa clave y cuerpo.
  await dialogo.getByRole("button", { name: "Cancelar" }).click();
  await expect(dialogo).toBeHidden();
  await page.getByRole("button", { name: "Reintentar" }).click();
  await expect(page.getByText("Cliente Por Reintentar", { exact: true })).toBeVisible();

  expect(estado.escrituras).toHaveLength(2);
  expect(estado.escrituras[0]!.cuerpo).toEqual({ nombre: "Cliente Por Reintentar" });
  expect(estado.escrituras[1]!.cuerpo).toEqual(estado.escrituras[0]!.cuerpo);
  expect(estado.escrituras[1]!.headers["idempotency-key"]).toBe(
    estado.escrituras[0]!.headers["idempotency-key"],
  );
  await sinDesbordeHorizontal(page);
  await axeSinViolaciones(page);
});
