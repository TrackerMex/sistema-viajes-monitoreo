// migracion-portal-cliente (15, parte D, R66): alta y cambio de un operador
// del catálogo. Al editar manda solo los campos que cambiaron frente a la
// fila que se abrió; el 409 `operador_repetido` va bajo «Nombre».
import { useEffect, useRef, useState } from "react";

import type { ResultadoOperacionPortal } from "../../api/portal";
import { Campo } from "../Campo";
import { DialogoCatalogo } from "./DialogoCatalogo";
import type { components } from "../../api/tipos";

type OperadorCatalogo = components["schemas"]["Operador"];
import { campoDelMensaje, textoParaEnviar } from "./validacion";

function camposDe(fila: OperadorCatalogo): Record<string, unknown> {
  return {
    nombre: fila.nombre.trim(),
    telefonos: textoParaEnviar(fila.telefonos ?? ""),
  };
}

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
  const [base, setBase] = useState(operador);
  const enviadoRef = useRef<Record<string, unknown> | null>(null);
  const bloqueadoPrevio = useRef(bloqueado);
  const [pendienteRecarga, setPendienteRecarga] = useState(false);
  useEffect(() => {
    if (!pendienteRecarga) return;
    setPendienteRecarga(false);
    if (!base || !operador) return;
    if (nombre === base.nombre) setNombre(operador.nombre);
    if (telefonos === (base.telefonos ?? "")) setTelefonos(operador.telefonos ?? "");
    setBase(operador);
  }, [pendienteRecarga, operador, base, nombre, telefonos]);
  useEffect(() => {
    const fueBloqueado = bloqueadoPrevio.current;
    bloqueadoPrevio.current = bloqueado;
    if (!fueBloqueado || bloqueado || !base) return;
    if (!operador) {
      operacion.forzarConflicto();
      return;
    }
    if (operador.id !== base.id || operador.version === base.version) return;
    const esperado: Record<string, unknown> = {
      ...camposDe(base),
      ...enviadoRef.current,
    };
    const actual = camposDe(operador);
    const yaLlego = Object.keys(esperado).every((clave) => actual[clave] === esperado[clave]);
    if (yaLlego) setBase(operador);
    else operacion.forzarConflicto();
  }, [bloqueado, operador, base, operacion]);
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

    if (!base) {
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
    if (nombreNuevo !== (base.nombre ?? "").trim()) cambios.nombre = nombreNuevo;
    if (telefonosNuevos !== (base.telefonos ?? null)) cambios.telefonos = telefonosNuevos;
    if (!Object.keys(cambios).length) {
      alCerrar();
      return;
    }
    enviadoRef.current = { ...cambios };
    void cerrar(
      operacion.enviar(
        "PATCH",
        `/api/v2/operadores/${base.id}`,
        cambios,
        base.version,
        `Operador ${nombreNuevo} guardado`,
      ),
    );
  };

  return (
    <DialogoCatalogo
      titulo={base ? `Editar operador ${base.nombre}` : "Agregar operador"}
      operacion={operacion}
      textoBoton={operador ? "Guardar operador" : "Guardar operador"}
      alCerrar={alCerrar}
      alRecargar={() => setPendienteRecarga(true)}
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
