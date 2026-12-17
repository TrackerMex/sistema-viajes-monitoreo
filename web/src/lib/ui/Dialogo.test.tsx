// @vitest-environment happy-dom
import { cleanup, render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { useEffect, useRef, useState } from "react";
import { afterEach, describe, expect, it, vi } from "vitest";

afterEach(() => {
  vi.doUnmock("./DialogoInterno");
  vi.resetModules();
  cleanup();
});

describe("Dialogo diferido (X2)", () => {
  it("primera apertura lenta: espera al chunk sin parpadear y muestra el diálogo al resolver", async () => {
    let resolverCarga: ((mod: typeof import("./DialogoInterno")) => void) | undefined;
    vi.doMock(
      "./DialogoInterno",
      () =>
        new Promise<typeof import("./DialogoInterno")>((resolve) => {
          resolverCarga = resolve;
        }),
    );

    const { Dialogo } = await import("./Dialogo");
    const CasoLento = () => {
      const botonRef = useRef<HTMLButtonElement>(null);
      return (
        <div>
          <button ref={botonRef} type="button">
            Abrir
          </button>
          <Dialogo
            titulo="Confirmar envío"
            abierto={true}
            alCambiar={() => {}}
            devolverFoco={botonRef}
          >
            <p>Contenido diferido</p>
          </Dialogo>
        </div>
      );
    };

    render(<CasoLento />);
    expect(screen.queryByRole("dialog")).toBeNull();

    const real = await vi.importActual<typeof import("./DialogoInterno")>("./DialogoInterno");
    resolverCarga?.(real);

    expect(await screen.findByRole("dialog")).toBeTruthy();
    expect(screen.getByText("Confirmar envío")).toBeTruthy();
    expect(screen.getByText("Contenido diferido")).toBeTruthy();
  });

  it("fallo y reintento: muestra aviso con Reintentar, no ejecuta la confirmación sin confirmar y abre al reintentar", async () => {
    const alConfirmar = vi.fn();
    let intentos = 0;
    vi.doMock("./DialogoInterno", async () => {
      intentos += 1;
      if (intentos === 1) {
        throw new Error("Fallo de red simulado");
      }
      return vi.importActual<typeof import("./DialogoInterno")>("./DialogoInterno");
    });

    const { Dialogo } = await import("./Dialogo");
    const CasoFallo = () => {
      const botonRef = useRef<HTMLButtonElement>(null);
      return (
        <div>
          <button ref={botonRef} type="button">
            Abrir
          </button>
          <Dialogo
            titulo="Eliminar registro"
            abierto={true}
            alCambiar={() => {}}
            devolverFoco={botonRef}
          >
            <button type="button" onClick={alConfirmar}>
              Confirmar eliminación
            </button>
          </Dialogo>
        </div>
      );
    };

    const errorSpy = vi.spyOn(console, "error").mockImplementation(() => {});
    try {
      render(<CasoFallo />);

      const alerta = await screen.findByRole("alertdialog");
      expect(alerta).toBeTruthy();
      expect(screen.getByText(/No se pudo cargar el diálogo/)).toBeTruthy();
      expect(alConfirmar).not.toHaveBeenCalled();

      const user = userEvent.setup();
      await user.click(screen.getByRole("button", { name: "Reintentar" }));

      expect(await screen.findByRole("dialog")).toBeTruthy();
      expect(screen.getByText("Eliminar registro")).toBeTruthy();
      expect(alConfirmar).not.toHaveBeenCalled();
    } finally {
      errorSpy.mockRestore();
    }
  });

  it("aviso de fallo: atrapa Tab y devuelve el foco al botón con Esc y con Cerrar", async () => {
    vi.doMock("./DialogoInterno", async () => {
      throw new Error("Sin red");
    });

    const { Dialogo } = await import("./Dialogo");
    const CasoFalloFoco = () => {
      const [abierto, setAbierto] = useState(false);
      const disparadorRef = useRef<HTMLButtonElement>(null);
      return (
        <div>
          <button ref={disparadorRef} type="button" onClick={() => setAbierto(true)}>
            Abrir fallo
          </button>
          <button type="button">Fuera del diálogo</button>
          <Dialogo
            titulo="Acción bloqueada"
            abierto={abierto}
            alCambiar={setAbierto}
            devolverFoco={disparadorRef}
          >
            <p>Sin contenido</p>
          </Dialogo>
        </div>
      );
    };

    const errorSpy = vi.spyOn(console, "error").mockImplementation(() => {});
    try {
      render(<CasoFalloFoco />);
      const user = userEvent.setup();
      const disparador = screen.getByRole("button", { name: "Abrir fallo" });

      await user.click(disparador);
      expect(await screen.findByRole("alertdialog")).toBeTruthy();

      const btnCerrar = screen.getByRole("button", { name: "Cerrar" });
      const btnReintentar = screen.getByRole("button", { name: "Reintentar" });
      expect(document.activeElement).toBe(btnReintentar);

      await user.tab();
      expect(document.activeElement).toBe(btnCerrar);
      await user.tab();
      expect(document.activeElement).toBe(btnReintentar);
      await user.tab({ shift: true });
      expect(document.activeElement).toBe(btnCerrar);

      await user.keyboard("{Escape}");
      expect(screen.queryByRole("alertdialog")).toBeNull();
      expect(document.activeElement).toBe(disparador);

      await user.click(disparador);
      expect(await screen.findByRole("alertdialog")).toBeTruthy();
      await user.click(screen.getByRole("button", { name: "Cerrar" }));
      expect(screen.queryByRole("alertdialog")).toBeNull();
      expect(document.activeElement).toBe(disparador);
    } finally {
      errorSpy.mockRestore();
    }
  });

  it("foco al abrir y al cerrar: lleva el foco a focoInicial y lo devuelve al disparador con Escape", async () => {
    const { Dialogo } = await import("./Dialogo");
    const CasoFoco = () => {
      const [abierto, setAbierto] = useState(false);
      const disparadorRef = useRef<HTMLButtonElement>(null);
      const inputRef = useRef<HTMLInputElement>(null);
      return (
        <div>
          <button ref={disparadorRef} type="button" onClick={() => setAbierto(true)}>
            Abrir nota
          </button>
          <Dialogo
            titulo="Añadir nota"
            abierto={abierto}
            alCambiar={setAbierto}
            focoInicial={inputRef}
            devolverFoco={disparadorRef}
          >
            <input ref={inputRef} aria-label="Nota" />
          </Dialogo>
        </div>
      );
    };

    render(<CasoFoco />);
    const user = userEvent.setup();
    const disparador = screen.getByRole("button", { name: "Abrir nota" });
    await user.click(disparador);

    const dialogo = await screen.findByRole("dialog");
    expect(dialogo).toBeTruthy();
    expect(document.activeElement).toBe(screen.getByLabelText("Nota"));

    await user.keyboard("{Escape}");
    expect(screen.queryByRole("dialog")).toBeNull();
    expect(document.activeElement).toBe(disparador);
  });

  it("abrir y cerrar 20 veces monta DialogoInterno una sola vez y lo mantiene montado con abierto={false}", async () => {
    let montajes = 0;
    const real = await vi.importActual<typeof import("./DialogoInterno")>("./DialogoInterno");
    const InternoReal = real.default;

    vi.doMock("./DialogoInterno", async () => ({
      default: function DialogoInternoMedido(props: Parameters<typeof InternoReal>[0]) {
        useEffect(() => {
          montajes += 1;
        }, []);
        return <InternoReal {...props} />;
      },
    }));

    const { Dialogo } = await import("./Dialogo");
    const CasoCiclos = () => {
      const [abierto, setAbierto] = useState(false);
      const disparadorRef = useRef<HTMLButtonElement>(null);
      return (
        <div>
          <button ref={disparadorRef} type="button" onClick={() => setAbierto((v) => !v)}>
            Alternar
          </button>
          <Dialogo
            titulo="Ciclo"
            abierto={abierto}
            alCambiar={setAbierto}
            devolverFoco={disparadorRef}
          >
            <p>Cuerpo</p>
          </Dialogo>
        </div>
      );
    };

    render(<CasoCiclos />);
    const user = userEvent.setup();
    const boton = screen.getByRole("button", { name: "Alternar" });

    for (let i = 0; i < 20; i += 1) {
      await user.click(boton);
      await screen.findByRole("dialog");
      await user.keyboard("{Escape}");
      expect(screen.queryByRole("dialog")).toBeNull();
    }

    expect(montajes).toBe(1);
  });
});
