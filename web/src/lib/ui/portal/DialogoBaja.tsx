// migracion-portal-cliente (15, parte D, R66): confirmación de la baja de un
// operador o un contacto. La baja manda su `If-Match` y el 409 de negocio
// (p. ej. `operador_asignado`) se muestra en el mismo diálogo. Tras perder la
// respuesta y recargar (N2): si la fila ya no está en el listado, la baja sí
// llegó y el diálogo se cierra; si cambió pero trae otra cosa, hay conflicto;
// si solo cambió la versión, se adopta y la baja usa la versión nueva.
import { useEffect, useRef, useState } from "react";

import type { ResultadoOperacionPortal } from "../../api/portal";
import { DialogoCatalogo } from "./DialogoCatalogo";

export interface PropsDeDialogoBaja {
  titulo: string;
  operacion: ResultadoOperacionPortal;
  descripcion: string;
  /** «Dar de baja» o «Quitar», según el catálogo. */
  textoBoton: string;
  /** La fila recargada (campos planos, con `id` y `version`); `null` si ya no está en el listado. */
  fila?: Record<string, unknown> | null;
  alConfirmar: (version: string) => Promise<boolean>;
  alCerrar: () => void;
}

function mismosCampos(base: Record<string, unknown>, actual: Record<string, unknown>): boolean {
  return Object.keys(base).every((clave) => {
    if (clave === "version" || clave === "id") return true;
    const a = base[clave];
    const b = actual[clave];
    return Array.isArray(a) && Array.isArray(b) ? JSON.stringify(a) === JSON.stringify(b) : a === b;
  });
}

export function DialogoBaja({
  titulo,
  operacion,
  descripcion,
  textoBoton,
  fila,
  alConfirmar,
  alCerrar,
}: PropsDeDialogoBaja) {
  const bloqueado = operacion.reintentoPendiente;
  const [base, setBase] = useState<Record<string, unknown> | null>(fila ?? null);
  const bloqueadoPrevio = useRef(bloqueado);
  useEffect(() => {
    const fueBloqueado = bloqueadoPrevio.current;
    bloqueadoPrevio.current = bloqueado;
    if (!fueBloqueado || bloqueado || !base) return;
    if (fila === null) {
      // La recarga ya no trae la fila: la baja sí llegó al servidor.
      alCerrar();
      return;
    }
    if (!fila || fila.id !== base.id || fila.version === base.version) return;
    if (mismosCampos(base, fila)) setBase(fila);
    else operacion.forzarConflicto();
  }, [bloqueado, fila, base, operacion, alCerrar]);

  return (
    <DialogoCatalogo
      titulo={titulo}
      operacion={operacion}
      textoBoton={textoBoton}
      varianteBoton="destructivo"
      alCerrar={alCerrar}
      alEnviar={() => {
        void (async () => {
          if (await alConfirmar(typeof base?.version === "string" ? base.version : "")) alCerrar();
        })();
      }}
    >
      <p className="text-cuerpo text-texto wrap-break-word">{descripcion}</p>
    </DialogoCatalogo>
  );
}
