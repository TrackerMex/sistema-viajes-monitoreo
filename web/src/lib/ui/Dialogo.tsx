import {
  Component,
  lazy,
  Suspense,
  useCallback,
  useEffect,
  useRef,
  useState,
  type ComponentType,
  type ReactNode,
  type RefObject,
} from "react";

import { Boton } from "./Boton";

export interface PropsDeDialogo {
  titulo: string;
  abierto: boolean;
  alCambiar: (abierto: boolean) => void;
  focoInicial?: RefObject<HTMLElement | null>;
  devolverFoco: RefObject<HTMLElement | null>;
  children: ReactNode;
}

type ModuloDialogo = { default: ComponentType<PropsDeDialogo> };

let promesaCarga: Promise<ModuloDialogo> | null = null;

function cargarDialogo(): Promise<ModuloDialogo> {
  promesaCarga ??= import("./DialogoInterno").catch((error: unknown) => {
    promesaCarga = null;
    throw error;
  });
  return promesaCarga;
}

let DialogoDiferido = lazy(cargarDialogo);

function reintentarDialogo() {
  promesaCarga = null;
  DialogoDiferido = lazy(cargarDialogo);
}

/** Precarga el chunk del diálogo cuando el marco queda libre tras montar. */
export function precargarDialogo(): Promise<void> {
  return cargarDialogo()
    .then(() => undefined)
    .catch(() => undefined);
}

interface PropsLimiteError {
  titulo: string;
  abierto: boolean;
  alReintentar: () => void;
  alCerrar: () => void;
  children: ReactNode;
}

interface EstadoLimiteError {
  fallo: boolean;
}

class LimiteErrorDialogo extends Component<PropsLimiteError, EstadoLimiteError> {
  override state: EstadoLimiteError = { fallo: false };

  static getDerivedStateFromError(): EstadoLimiteError {
    return { fallo: true };
  }

  override render() {
    if (this.state.fallo) {
      if (!this.props.abierto) return null;
      return (
        <AvisoFalloDialogo
          titulo={this.props.titulo}
          alReintentar={() => {
            this.setState({ fallo: false });
            this.props.alReintentar();
          }}
          alCerrar={this.props.alCerrar}
        />
      );
    }
    return this.props.children;
  }
}

function AvisoFalloDialogo({
  titulo,
  alReintentar,
  alCerrar,
}: {
  titulo: string;
  alReintentar: () => void;
  alCerrar: () => void;
}) {
  const dialogoRef = useRef<HTMLDivElement>(null);
  const reintentarRef = useRef<HTMLButtonElement>(null);

  useEffect(() => {
    reintentarRef.current?.focus();
  }, []);

  useEffect(() => {
    const alPulsarTecla = (evento: KeyboardEvent) => {
      if (evento.key === "Escape") {
        evento.preventDefault();
        alCerrar();
        return;
      }
      if (evento.key !== "Tab" || !dialogoRef.current) return;
      const enfocables = Array.from(
        dialogoRef.current.querySelectorAll<HTMLElement>(
          'button:not([disabled]), [href], input:not([disabled]), select:not([disabled]), textarea:not([disabled]), [tabindex]:not([tabindex="-1"])',
        ),
      );
      if (enfocables.length === 0) return;
      const primero = enfocables[0]!;
      const ultimo = enfocables[enfocables.length - 1]!;
      const activo = document.activeElement;
      if (evento.shiftKey) {
        if (activo === primero || !dialogoRef.current.contains(activo)) {
          evento.preventDefault();
          ultimo.focus();
        }
      } else if (activo === ultimo || !dialogoRef.current.contains(activo)) {
        evento.preventDefault();
        primero.focus();
      }
    };
    window.addEventListener("keydown", alPulsarTecla);
    return () => window.removeEventListener("keydown", alPulsarTecla);
  }, [alCerrar]);

  return (
    <>
      <div role="presentation" className="fixed inset-0 z-50 bg-velo" onMouseDown={alCerrar} />
      <div className="pointer-events-none fixed inset-0 z-50 flex items-center justify-center p-4">
        <div
          ref={dialogoRef}
          role="alertdialog"
          aria-modal="true"
          aria-label={titulo}
          className="pointer-events-auto flex w-full max-w-xl flex-col gap-4 rounded-modal border border-borde bg-tarjeta p-5 shadow-modal"
        >
          <p className="text-titulo-tarjeta text-texto">{titulo}</p>
          <p className="text-cuerpo text-texto-2">
            No se pudo cargar el diálogo. Revisa tu conexión e inténtalo de nuevo.
          </p>
          <div className="flex flex-wrap justify-end gap-2">
            <Boton variante="borde" onClick={alCerrar}>
              Cerrar
            </Boton>
            <Boton ref={reintentarRef} variante="principal" onClick={alReintentar}>
              Reintentar
            </Boton>
          </div>
        </div>
      </div>
    </>
  );
}

export function Dialogo(props: PropsDeDialogo) {
  const { abierto, alCambiar, devolverFoco, titulo } = props;
  const [intento, setIntento] = useState(0);
  const haAbiertoRef = useRef(abierto);
  if (abierto) {
    haAbiertoRef.current = true;
  }

  const cerrarDesdeFallo = useCallback(() => {
    reintentarDialogo();
    setIntento((n) => n + 1);
    alCambiar(false);
    queueMicrotask(() => devolverFoco.current?.focus());
  }, [alCambiar, devolverFoco]);

  const alReintentar = useCallback(() => {
    reintentarDialogo();
    setIntento((n) => n + 1);
  }, []);

  if (!haAbiertoRef.current) return null;

  return (
    <LimiteErrorDialogo
      key={intento}
      titulo={titulo}
      abierto={abierto}
      alReintentar={alReintentar}
      alCerrar={cerrarDesdeFallo}
    >
      <Suspense fallback={null}>
        <DialogoDiferido {...props} />
      </Suspense>
    </LimiteErrorDialogo>
  );
}
