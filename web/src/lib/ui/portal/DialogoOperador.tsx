// migracion-portal-cliente (15, parte D, R66): alta y cambio de un operador
// del catálogo. Al editar manda solo los campos que cambiaron frente a la
// fila que se abrió; el 409 `operador_repetido` va bajo «Nombre».
import { useState } from "react";

import type { ResultadoOperacionPortal } from "../../api/portal";
import { Campo } from "../Campo";
import { DialogoCatalogo } from "./DialogoCatalogo";
import type { components } from "../../api/tipos";

type OperadorCatalogo = components["schemas"]["Operador"];
import { campoDelMensaje, textoParaEnviar } from "./validacion";

export interface PropsDeDialogoOperador {
  operacion: ResultadoOperacionPortal;
  clienteId: number;
  /** Nulo: alta. La fila abierta: cambio. */
  operador: OperadorCatalogo | null;
  alCerrar: () => void;
}

export function DialogoOperador({
  operacion,
  clienteId,
  operador,
  alCerrar,
}: PropsDeDialogoOperador) {
  const [nombre, setNombre] = useState(operador?.nombre ?? "");
  const [telefonos, setTelefonos] = useState(operador?.telefonos ?? "");
  const bloqueado = operacion.reintentoPendiente;
  const [errorNombre, setErrorNombre] = useState<string | undefined>();
  const [errorTelefonos, setErrorTelefonos] = useState<string | undefined>();

  const fallo = operacion.fallo;
  const servidorNombre =
    fallo &&
    (fallo.codigo === "operador_repetido" ||
      (fallo.codigo === "datos_invalidos" && campoDelMensaje(fallo.mensaje) === "nombre"))
      ? fallo.mensaje
      : undefined;
  const servidorTelefonos =
    fallo && fallo.codigo === "datos_invalidos" && campoDelMensaje(fallo.mensaje) === "telefonos"
      ? fallo.mensaje
      : undefined;

  const guardar = () => {
    const nombreError = !nombre.trim()
      ? "El nombre es obligatorio."
      : nombre.trim().length > 150
        ? "El nombre debe tener como máximo 150 caracteres."
        : undefined;
    const telefonosError =
      telefonos.trim().length > 255
        ? "Los teléfonos deben tener como máximo 255 caracteres."
        : undefined;
    setErrorNombre(nombreError);
    setErrorTelefonos(telefonosError);
    if (nombreError || telefonosError) {
      document
        .getElementById(nombreError ? "portal-operador-nombre" : "portal-operador-telefonos")
        ?.focus();
      return;
    }

    const nombreNuevo = nombre.trim();
    const telefonosNuevos = textoParaEnviar(telefonos);
    const cerrar = async (promesa: Promise<boolean>) => {
      if (await promesa) alCerrar();
    };

    if (!operador) {
      const cuerpo: components["schemas"]["OperadorNuevo"] = {
        cliente_id: clienteId,
        nombre: nombreNuevo,
        telefonos: telefonosNuevos,
      };
      void cerrar(
        operacion.enviar(
          "POST",
          "/api/v2/operadores",
          cuerpo,
          undefined,
          `Operador ${nombreNuevo} guardado`,
        ),
      );
      return;
    }
    const cambios: components["schemas"]["CambioDeOperador"] = {};
    if (nombreNuevo !== (operador.nombre ?? "").trim()) cambios.nombre = nombreNuevo;
    if (telefonosNuevos !== (operador.telefonos ?? null)) cambios.telefonos = telefonosNuevos;
    if (!Object.keys(cambios).length) {
      alCerrar();
      return;
    }
    void cerrar(
      operacion.enviar(
        "PATCH",
        `/api/v2/operadores/${operador.id}`,
        cambios,
        operador.version,
        `Operador ${nombreNuevo} guardado`,
      ),
    );
  };

  return (
    <DialogoCatalogo
      titulo={operador ? `Editar operador ${operador.nombre}` : "Agregar operador"}
      operacion={operacion}
      textoBoton={operador ? "Guardar operador" : "Guardar operador"}
      alCerrar={alCerrar}
      falloEnCampo={Boolean(servidorNombre || servidorTelefonos)}
      alEnviar={() => guardar()}
    >
      <Campo
        tipo="texto"
        id="portal-operador-nombre"
        etiqueta="Nombre"
        obligatorio
        maxLength={150}
        disabled={bloqueado}
        value={nombre}
        error={errorNombre ?? servidorNombre}
        onChange={(evento) => {
          setNombre(evento.target.value);
          if (errorNombre) setErrorNombre(undefined);
        }}
      />
      <Campo
        tipo="texto"
        id="portal-operador-telefonos"
        etiqueta="Teléfonos"
        maxLength={255}
        disabled={bloqueado}
        value={telefonos}
        error={errorTelefonos ?? servidorTelefonos}
        ayuda="El teléfono o los teléfonos del operador, como se guardaron."
        onChange={(evento) => {
          setTelefonos(evento.target.value);
          if (errorTelefonos) setErrorTelefonos(undefined);
        }}
      />
    </DialogoCatalogo>
  );
}
