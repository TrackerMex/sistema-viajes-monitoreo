// migracion-portal-cliente (15, parte D, R66): confirmación de la baja de un
// operador o un contacto. La baja manda su `If-Match` y el 409 de negocio
// (p. ej. `operador_asignado`) se muestra en el mismo diálogo.
import type { ResultadoOperacionPortal } from "../../api/portal";
import { DialogoCatalogo } from "./DialogoCatalogo";

export interface PropsDeDialogoBaja {
  titulo: string;
  operacion: ResultadoOperacionPortal;
  descripcion: string;
  /** «Dar de baja» o «Quitar», según el catálogo. */
  textoBoton: string;
  alConfirmar: () => Promise<boolean>;
  alCerrar: () => void;
}

export function DialogoBaja({
  titulo,
  operacion,
  descripcion,
  textoBoton,
  alConfirmar,
  alCerrar,
}: PropsDeDialogoBaja) {
  return (
    <DialogoCatalogo
      titulo={titulo}
      operacion={operacion}
      textoBoton={textoBoton}
      varianteBoton="destructivo"
      alCerrar={alCerrar}
      alEnviar={() => {
        void (async () => {
          if (await alConfirmar()) alCerrar();
        })();
      }}
    >
      <p className="text-cuerpo text-texto wrap-break-word">{descripcion}</p>
    </DialogoCatalogo>
  );
}
