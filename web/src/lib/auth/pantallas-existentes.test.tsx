// @vitest-environment happy-dom
// sistema-de-diseno, R33: las pantallas de migracion-auth-roles con los
// componentes de lib/ui, los mismos textos, roles y nombres accesibles, y
// cada botón y enlace con el foco visible y 44 px como mínimo.
import { render, screen, within } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";

import { falso } from "./prueba/clerk-falso";
import { YO, montar, respuestas, usarEntornoDePrueba, yo } from "./prueba/entorno";
import { CargandoSesion, FallaDeClerk, FallaDeSesion } from "./pantallas";

vi.mock("@clerk/react", async () => (await import("./prueba/clerk-falso")).moduloFalso);

usarEntornoDePrueba();

const clases = (elemento: Element | null | undefined) =>
  elemento?.getAttribute("class")?.split(/\s+/) ?? [];

/** Cada botón y cada enlace: foco visible (`focus-visible:foco`) y 44 px (`min-h-11` o `size-11`). */
function controlesSinFocoNiTamano(): string[] {
  return [...document.querySelectorAll("button, a")].flatMap((control) => {
    const c = clases(control);
    const nombre = control.getAttribute("aria-label") ?? control.textContent ?? "";
    return [
      ...(c.includes("focus-visible:foco") ? [] : [`${nombre}: sin focus-visible:foco`]),
      ...(c.some((x) => /^(?:focus:)?(?:min-h-11|size-11)$/.test(x))
        ? []
        : [`${nombre}: menos de 44 px`]),
    ];
  });
}

/** PantallaDePaso: el logo (que no es enlace) arriba, sobre `fondo`. */
function esPantallaDePaso() {
  const logo = screen.getByRole("img", { name: "TrackerMex" });
  expect(logo.closest("a")).toBeNull();
  expect(clases(logo.closest("main")?.parentElement)).toContain("bg-fondo");
}

describe("R33: avisos de la sesión", () => {
  it("R33: «Cargando tu sesión…» sobre fondo, sin logo, títulos, enlaces ni botones", () => {
    render(<CargandoSesion />);
    const reservado = screen.getByText("Cargando tu sesión…").closest('[aria-busy="true"]');
    expect(clases(reservado)).toEqual(expect.arrayContaining(["min-h-dvh", "bg-fondo"]));
    expect(screen.queryByRole("img")).toBeNull();
    expect(screen.queryByRole("heading")).toBeNull();
    expect(screen.queryByRole("link")).toBeNull();
    expect(screen.queryByRole("button")).toBeNull();
  });

  for (const [nombre, Pantalla, texto] of [
    [
      "FallaDeClerk",
      FallaDeClerk,
      "No se pudo conectar con el servicio de inicio de sesión. Vuelve a intentarlo en unos minutos.",
    ],
    [
      "FallaDeSesion",
      FallaDeSesion,
      "No se pudo cargar tu sesión. Revisa tu conexión y vuelve a intentar.",
    ],
  ] as const) {
    it(`R33: ${nombre} con PantallaDePaso, Aviso de error y «Reintentar» principal`, () => {
      render(<Pantalla alReintentar={() => {}} />);
      esPantallaDePaso();
      const alerta = screen.getByRole("alert");
      expect(alerta.textContent).toBe(texto);
      expect(clases(alerta.closest('[data-slot="alert"]'))).toContain("bg-retraso-bg");
      expect(clases(screen.getByRole("button", { name: "Reintentar" }))).toContain("bg-acento");
      expect(controlesSinFocoNiTamano()).toEqual([]);
    });
  }

  for (const [rol, ruta, texto, enlace] of [
    [
      "cliente_editor",
      "/inicio",
      "Esta sección es solo para el centro de monitoreo.",
      "Ir a Mis viajes",
    ],
    ["monitorista", "/mis-viajes", "Esta sección es solo para clientes.", "Ir a Inicio"],
  ] as const) {
    it(`R33: el aviso de grupo en ${ruta} con Aviso informativo y «${enlace}» principal`, async () => {
      respuestas.set(YO, yo(rol));
      montar(ruta);
      const aviso = (await screen.findByText(texto)).closest('[data-slot="alert"]');
      expect(clases(aviso)).toContain("bg-tarjeta");
      esPantallaDePaso();
      expect(clases(screen.getByRole("link", { name: enlace }))).toContain("bg-acento");
      expect(controlesSinFocoNiTamano()).toEqual([]);
    });
  }
});

describe("R33: /entrar, /sin-acceso y /doble-factor", () => {
  it("R33: /entrar con PantallaDePaso y el aviso de sesión vencida como Aviso de error encima de SignIn", async () => {
    falso.poner({ isSignedIn: false, sessionId: null });
    montar("/entrar?aviso=sesion_vencida");
    const formulario = await screen.findByText("Formulario de Clerk");
    esPantallaDePaso();
    const alerta = screen.getByRole("alert");
    expect(alerta.textContent).toBe("Tu sesión no es válida o ya venció. Vuelve a iniciar sesión.");
    expect(clases(alerta.closest('[data-slot="alert"]'))).toContain("bg-retraso-bg");
    expect(
      alerta.compareDocumentPosition(formulario) & Node.DOCUMENT_POSITION_FOLLOWING,
    ).toBeTruthy();
    expect(screen.getByRole("heading", { name: "Iniciar sesión" })).toBeTruthy();
  });

  it("R33: /sin-acceso con PantallaDePaso, título de página y «Cerrar sesión» principal", async () => {
    respuestas.set(YO, { estado: 403, cuerpo: { error: { code: "sin_acceso", message: "" } } });
    montar("/inicio");
    const titulo = await screen.findByRole("heading", { name: "Tu cuenta no tiene acceso" });
    expect(titulo.tagName).toBe("H1");
    expect(clases(titulo)).toContain("text-titulo-pagina");
    esPantallaDePaso();
    expect(screen.queryAllByRole("link")).toHaveLength(0);
    expect(clases(screen.getByRole("button", { name: "Cerrar sesión" }))).toContain("bg-acento");
    expect(controlesSinFocoNiTamano()).toEqual([]);
  });

  it("R33: /doble-factor con «Activar doble factor» principal y «Volver a entrar» con borde", async () => {
    respuestas.set(YO, {
      estado: 403,
      cuerpo: { error: { code: "doble_factor_requerido", message: "" } },
    });
    montar("/inicio");
    const titulo = await screen.findByRole("heading", { name: "Activa el doble factor" });
    expect(clases(titulo)).toContain("text-titulo-pagina");
    esPantallaDePaso();
    expect(clases(screen.getByRole("button", { name: "Activar doble factor" }))).toContain(
      "bg-acento",
    );
    expect(clases(screen.getByRole("button", { name: "Volver a entrar" }))).toContain(
      "border-borde-control",
    );
    expect(controlesSinFocoNiTamano()).toEqual([]);
  });
});

describe("R33: layouts con MarcoApp", () => {
  for (const [rol, ruta, titulo, esperados] of [
    [
      "admin",
      "/inicio",
      "Inicio",
      [
        "Inicio",
        "Seguimiento en vivo",
        "Viajes",
        "Despacho",
        "Incidencias",
        "Bitácora",
        "KPIs",
        "Informes",
        "Papelera",
        "Solicitudes de edición",
        "Importar",
        "Administración",
      ],
    ],
    [
      "monitorista",
      "/inicio",
      "Inicio",
      [
        "Inicio",
        "Seguimiento en vivo",
        "Viajes",
        "Despacho",
        "Incidencias",
        "Bitácora",
        "KPIs",
        "Informes",
        "Papelera",
      ],
    ],
    // R50/R65/R67: el lector ve también Unidades y Contactos (consulta).
    [
      "cliente_lector",
      "/mis-viajes",
      "Mis viajes",
      ["Mis viajes", "Mis solicitudes", "Unidades", "Contactos", "Mis informes"],
    ],
    [
      "cliente_editor",
      "/mis-viajes",
      "Mis viajes",
      [
        "Mis viajes",
        "Planificar viaje",
        "Mis solicitudes",
        "Unidades",
        "Contactos",
        "Mis informes",
      ],
    ],
  ] as const) {
    const esMonitoreo = rol === "admin" || rol === "monitorista";
    it(`R33: el layout de ${rol} con MarcoApp, su destino «${titulo}» y la página con EncabezadoPagina`, async () => {
      respuestas.set(YO, yo(rol, "Ana Pérez"));
      montar(ruta);
      const encabezado = await screen.findByRole("heading", {
        name: esMonitoreo ? /^(Buenos días|Buenas tardes|Buenas noches), Ana Pérez$/ : titulo,
        level: 1,
      });
      const nav = screen.getByRole("navigation", { name: "Navegación principal" });
      const destinos = within(nav)
        .getAllByRole("link")
        .filter((a) => a.getAttribute("aria-label") !== "TrackerMex");
      expect(destinos.map((a) => a.getAttribute("aria-label") ?? a.textContent)).toEqual([
        ...esperados,
      ]);
      const [destino] = destinos;
      expect(destino?.getAttribute("aria-current")).toBe("page");
      expect(destino?.querySelector("svg.lucide-layout-grid")).toBeTruthy();
      expect(within(nav).getByRole("button", { name: "Menú de la cuenta" })).toBeTruthy();

      const main = screen.getByRole("main");
      expect(main.id).toBe("contenido");
      expect(main.contains(encabezado)).toBe(true);
      expect(encabezado.closest("header")).toBeTruthy();
      expect(within(main).getByText(esMonitoreo ? /H · CDMX$/ : "Transportes Uno")).toBeTruthy();
      expect(screen.getAllByRole("main")).toHaveLength(1);
      expect(controlesSinFocoNiTamano()).toEqual([]);
    });
  }
});
