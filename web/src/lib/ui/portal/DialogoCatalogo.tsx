// migracion-portal-cliente (15, parte D): cascarón de los diálogos de alta,
// cambio y baja de los catálogos. Un solo <form> por diálogo (Enter guarda),
// «Cancelar» siempre activo —con la red caída cancela el envío en curso en
// vez de dejar un botón girando sin fin— y el aviso del envío junto a los
// botones: reintentar tras un fallo incierto —con los campos bloqueados
// mientras tanto— o «Seguir editando», que descarta el intento y recarga
// antes de desbloquear; y recargar tras un 409 de versión sin pisar lo
// capturado (lo resuelve `useOperacionPortal`).
import { useRef, type FormEvent, type ReactNode, type RefObject } from "react";

import type { ResultadoOperacionPortal } from "../../api/portal";
import { Aviso } from "../Aviso";
import { Boton, type VarianteBoton } from "../Boton";
import { Dialogo } from "../Dialogo";

export interface PropsDeDialogoCatalogo {
  titulo: string;
  operacion: ResultadoOperacionPortal;
  /** Texto del botón de envío («Guardar unidad», «Dar de baja»…). */
  textoBoton: string;
  varianteBoton?: VarianteBoton;
  /** Cierra el diálogo (sin enviar): lo decide cada pantalla. */
  alCerrar: () => void;
  /** Tras recargar un 409 sin cerrar el diálogo, reconcilia los campos no tocados. */
  alRecargar?: () => void;
  /** Elemento al que vuelve el foco al cerrar; por omisión, el propio cascarón. */
  devolverFoco?: RefObject<HTMLElement | null>;
  /** El aviso general del fallo se omite: el diálogo ya lo pone bajo su campo. */
  falloEnCampo?: boolean;
  children: ReactNode;
  alEnviar: (evento: FormEvent<HTMLFormElement>) => void;
}

export function DialogoCatalogo({
  titulo,
  operacion,
  textoBoton,
  varianteBoton = "principal",
  alCerrar,
  alRecargar,
  devolverFoco,
  falloEnCampo = false,
  children,
  alEnviar,
}: PropsDeDialogoCatalogo) {
  const focoPropio = useRef<HTMLElement | null>(null);
  const cancelar = () => {
    operacion.cancelar();
    alCerrar();
  };

  const recargar = async () => {
    // Solo cierra (o reconcilia si el diálogo conserva la captura) cuando la
    // recarga anduvo: si falla, el diálogo y lo capturado se quedan intactos.
    if (await operacion.actualizar()) {
      if (alRecargar) alRecargar();
      else alCerrar();
    }
  };

  const aviso =
    operacion.conflicto && operacion.fallo ? (
      <Aviso
        tono="error"
        acciones={
          <Boton variante="borde" onClick={() => void recargar()}>
            Recargar datos
          </Boton>
        }
      >
        {operacion.fallo.mensaje}
      </Aviso>
    ) : operacion.reintentar && operacion.fallo ? (
      <Aviso
        tono="error"
        acciones={
          operacion.soloLectura ? undefined : (
            <>
              <Boton variante="borde" onClick={() => void operacion.reintentar?.()}>
                Reintentar
              </Boton>
              <Boton variante="borde" onClick={() => void operacion.seguirEditando()}>
                Seguir editando
              </Boton>
            </>
          )
        }
      >
        {operacion.fallo.mensaje} Los campos quedan bloqueados mientras tanto.
      </Aviso>
    ) : operacion.reintentoPendiente && operacion.fallo ? (
      <Aviso
        tono="error"
        acciones={
          <Boton variante="borde" onClick={() => void operacion.seguirEditando()}>
            Reintentar la recarga
          </Boton>
        }
      >
        {operacion.fallo.mensaje} Los campos siguen bloqueados hasta recargar.
      </Aviso>
    ) : operacion.fallo && !falloEnCampo ? (
      <Aviso tono="error">{operacion.fallo.mensaje}</Aviso>
    ) : null;

  return (
    <Dialogo
      titulo={titulo}
      abierto
      devolverFoco={devolverFoco ?? focoPropio}
      alCambiar={(abierto) => {
        if (!abierto) cancelar();
      }}
    >
      <form
        noValidate
        onSubmit={(evento) => {
          evento.preventDefault();
          alEnviar(evento);
        }}
        className="flex min-w-0 flex-col gap-4"
      >
        {children}
        {aviso}
        <div className="flex flex-wrap justify-end gap-3 pt-2">
          <Boton variante="borde" onClick={cancelar}>
            Cancelar
          </Boton>
          <Boton
            type="submit"
            variante={varianteBoton}
            cargando={operacion.guardando}
            disabled={operacion.deshabilitado && !operacion.guardando}
          >
            {textoBoton}
          </Boton>
        </div>
      </form>
    </Dialogo>
  );
}
