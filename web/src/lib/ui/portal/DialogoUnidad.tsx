// migracion-portal-cliente (15, parte D, R66): alta y cambio de una unidad.
// Si el catálogo de operadores falla al cargar, el diálogo lo dice y ofrece
// «Reintentar» —nunca afirma que no hay operadores— y el operador ya asignado
// se conserva entre las opciones. Al editar manda solo los campos cambiados;
// el 409 `unidad_repetida` va bajo «Económico» y el de operador bajo «Operador».
import { useEffect, useRef, useState } from "react";

import type { ResultadoOperacionPortal } from "../../api/portal";
import { Aviso } from "../Aviso";
import { Boton } from "../Boton";
import { Campo } from "../Campo";
import { DialogoCatalogo } from "./DialogoCatalogo";
import type { components } from "../../api/tipos";

type UnidadCatalogo = components["schemas"]["Unidad"];
type OperadorCatalogo = components["schemas"]["Operador"];
import { campoDelMensaje, textoParaEnviar } from "./validacion";

function camposDe(fila: UnidadCatalogo): Record<string, unknown> {
  return {
    economico: fila.economico.trim(),
    placas: textoParaEnviar(fila.placas ?? ""),
    operador_id: fila.operador_id ?? null,
    telefonos: textoParaEnviar(fila.telefonos ?? ""),
    equipos: textoParaEnviar(fila.equipos ?? ""),
  };
}

export interface PropsDeDialogoUnidad {
  operacion: ResultadoOperacionPortal;
  clienteId: number;
  /** Nulo: alta. La fila abierta: cambio. */
  unidad: UnidadCatalogo | null;
  operadores: OperadorCatalogo[];
  operadoresFallaron: boolean;
  alReintentarOperadores: () => void;
  alCerrar: () => void;
}

export function DialogoUnidad({
  operacion,
  clienteId,
  unidad,
  operadores,
  operadoresFallaron,
  alReintentarOperadores,
  alCerrar,
}: PropsDeDialogoUnidad) {
  const bloqueado = operacion.reintentoPendiente;
  // La fila con la que se abrió el diálogo; solo se adopta la recargada tras
  // «Seguir editando» cuando ya trae lo que se envió (N2).
  const [base, setBase] = useState(unidad);
  const enviadoRef = useRef<Record<string, unknown> | null>(null);
  const bloqueadoPrevio = useRef(bloqueado);
  useEffect(() => {
    const fueBloqueado = bloqueadoPrevio.current;
    bloqueadoPrevio.current = bloqueado;
    if (!fueBloqueado || bloqueado || !base) return;
    if (!unidad) {
      operacion.forzarConflicto();
      return;
    }
    if (unidad.id !== base.id || unidad.version === base.version) return;
    const esperado: Record<string, unknown> = {
      ...camposDe(base),
      ...enviadoRef.current,
    };
    const actual = camposDe(unidad);
    const yaLlego = Object.keys(esperado).every((clave) => actual[clave] === esperado[clave]);
    if (yaLlego) setBase(unidad);
    else operacion.forzarConflicto();
  }, [bloqueado, unidad, base, operacion]);
  const [economico, setEconomico] = useState(unidad?.economico ?? "");
  const [placas, setPlacas] = useState(unidad?.placas ?? "");
  const [operadorId, setOperadorId] = useState<string>(
    unidad?.operador_id ? String(unidad.operador_id) : "",
  );
  const [telefonos, setTelefonos] = useState(unidad?.telefonos ?? "");
  const [equipos, setEquipos] = useState(unidad?.equipos ?? "");
  const [pendienteRecarga, setPendienteRecarga] = useState(false);
  useEffect(() => {
    if (!pendienteRecarga) return;
    setPendienteRecarga(false);
    if (!base || !unidad) return;
    if (economico === base.economico) setEconomico(unidad.economico);
    if (placas === (base.placas ?? "")) setPlacas(unidad.placas ?? "");
    if (operadorId === (base.operador_id ? String(base.operador_id) : "")) {
      setOperadorId(unidad.operador_id ? String(unidad.operador_id) : "");
    }
    if (telefonos === (base.telefonos ?? "")) setTelefonos(unidad.telefonos ?? "");
    if (equipos === (base.equipos ?? "")) setEquipos(unidad.equipos ?? "");
    setBase(unidad);
  }, [pendienteRecarga, unidad, base, economico, placas, operadorId, telefonos, equipos]);
  const [errorEconomico, setErrorEconomico] = useState<string | undefined>();
  const [errorPlacas, setErrorPlacas] = useState<string | undefined>();
  const [errorTelefonos, setErrorTelefonos] = useState<string | undefined>();
  const [errorEquipos, setErrorEquipos] = useState<string | undefined>();

  const fallo = operacion.fallo;
  const campoApi = fallo?.codigo === "datos_invalidos" ? campoDelMensaje(fallo.mensaje) : undefined;
  const servidorEconomico =
    fallo && (fallo.codigo === "unidad_repetida" || campoApi === "economico")
      ? fallo.mensaje
      : undefined;
  const servidorOperador =
    fallo &&
    (fallo.codigo === "empalme" ||
      fallo.codigo === "operador_requerido" ||
      campoApi === "operador_id")
      ? fallo.mensaje
      : undefined;
  const servidorPlacas = fallo && campoApi === "placas" ? fallo.mensaje : undefined;
  const servidorTelefonos = fallo && campoApi === "telefonos" ? fallo.mensaje : undefined;
  const servidorEquipos = fallo && campoApi === "equipos" ? fallo.mensaje : undefined;

  // El operador ya asignado se conserva como opción aunque el catálogo no cargue.
  const asignadoFueraDelCatalogo =
    unidad?.operador_id && !operadores.some((operador) => operador.id === unidad.operador_id)
      ? { id: unidad.operador_id, nombre: unidad.operador?.trim() || "Operador asignado" }
      : null;

  const guardar = () => {
    const economicoError = !economico.trim()
      ? "El económico es obligatorio."
      : economico.trim().length > 100
        ? "El económico debe tener como máximo 100 caracteres."
        : undefined;
    const placasError =
      placas.trim().length > 100 ? "Las placas deben tener como máximo 100 caracteres." : undefined;
    const telefonosError =
      telefonos.trim().length > 255
        ? "Los teléfonos deben tener como máximo 255 caracteres."
        : undefined;
    const equiposError =
      equipos.trim().length > 255
        ? "Los equipos deben tener como máximo 255 caracteres."
        : undefined;
    setErrorEconomico(economicoError);
    setErrorPlacas(placasError);
    setErrorTelefonos(telefonosError);
    setErrorEquipos(equiposError);
    if (economicoError || placasError || telefonosError || equiposError) {
      document
        .getElementById(
          economicoError
            ? "portal-unidad-economico"
            : placasError
              ? "portal-unidad-placas"
              : telefonosError
                ? "portal-unidad-telefonos"
                : "portal-unidad-equipos",
        )
        ?.focus();
      return;
    }

    const economicoNuevo = economico.trim();
    const placasNuevas = textoParaEnviar(placas);
    const operadorNuevo: number | null = operadorId ? Number(operadorId) : null;
    const telefonosNuevos = textoParaEnviar(telefonos);
    const equiposNuevos = textoParaEnviar(equipos);
    const cerrar = async (promesa: Promise<boolean>) => {
      if (await promesa) alCerrar();
    };

    if (!base) {
      const cuerpo: components["schemas"]["UnidadNueva"] = {
        cliente_id: clienteId,
        economico: economicoNuevo,
        placas: placasNuevas,
        operador_id: operadorNuevo,
        telefonos: telefonosNuevos,
        equipos: equiposNuevos,
      };
      void cerrar(
        operacion.enviar(
          "POST",
          "/api/v2/unidades",
          cuerpo,
          undefined,
          `Unidad ${economicoNuevo} guardada`,
        ),
      );
      return;
    }
    const cambios: components["schemas"]["CambioDeUnidad"] = {};
    if (economicoNuevo !== (base.economico ?? "").trim()) cambios.economico = economicoNuevo;
    if (placasNuevas !== (base.placas ?? null)) cambios.placas = placasNuevas;
    if (operadorNuevo !== (base.operador_id ?? null)) cambios.operador_id = operadorNuevo;
    if (telefonosNuevos !== (base.telefonos ?? null)) cambios.telefonos = telefonosNuevos;
    if (equiposNuevos !== (base.equipos ?? null)) cambios.equipos = equiposNuevos;
    if (!Object.keys(cambios).length) {
      alCerrar();
      return;
    }
    enviadoRef.current = { ...cambios };
    void cerrar(
      operacion.enviar(
        "PATCH",
        `/api/v2/unidades/${base.id}`,
        cambios,
        base.version,
        `Unidad ${economicoNuevo} guardada`,
      ),
    );
  };

  return (
    <DialogoCatalogo
      titulo={base ? `Editar unidad ${base.economico}` : "Agregar unidad"}
      operacion={operacion}
      textoBoton="Guardar unidad"
      alCerrar={alCerrar}
      alRecargar={() => setPendienteRecarga(true)}
      falloEnCampo={Boolean(
        servidorEconomico ||
        servidorOperador ||
        servidorPlacas ||
        servidorTelefonos ||
        servidorEquipos,
      )}
      alEnviar={() => guardar()}
    >
      {operadoresFallaron ? (
        <Aviso
          tono="error"
          acciones={
            <Boton variante="borde" onClick={alReintentarOperadores}>
              Reintentar
            </Boton>
          }
        >
          No se pudieron cargar los operadores. El operador que ya tenía la unidad se conserva;
          vuelve a intentarlo antes de cambiar este campo.
        </Aviso>
      ) : null}
      <Campo
        tipo="texto"
        id="portal-unidad-economico"
        etiqueta="Económico"
        obligatorio
        maxLength={100}
        disabled={bloqueado}
        value={economico}
        error={errorEconomico ?? servidorEconomico}
        onChange={(evento) => {
          setEconomico(evento.target.value);
          if (errorEconomico) setErrorEconomico(undefined);
        }}
      />
      <Campo
        tipo="texto"
        id="portal-unidad-placas"
        etiqueta="Placas"
        maxLength={100}
        disabled={bloqueado}
        value={placas}
        error={errorPlacas ?? servidorPlacas}
        onChange={(evento) => {
          setPlacas(evento.target.value);
          if (errorPlacas) setErrorPlacas(undefined);
        }}
      />
      <Campo
        tipo="seleccion"
        id="portal-unidad-operador"
        etiqueta="Operador"
        value={operadorId}
        disabled={bloqueado || operadoresFallaron}
        {...(servidorOperador ? { error: servidorOperador } : {})}
        {...(operadoresFallaron ? { ayuda: "Recarga los operadores para poder cambiarlo." } : {})}
        onChange={(evento) => setOperadorId(evento.target.value)}
      >
        <option value="">Sin operador</option>
        {asignadoFueraDelCatalogo ? (
          <option value={String(asignadoFueraDelCatalogo.id)}>
            {asignadoFueraDelCatalogo.nombre}
          </option>
        ) : null}
        {operadores.map((operador) => (
          <option key={operador.id} value={String(operador.id)}>
            {operador.nombre}
          </option>
        ))}
      </Campo>
      <Campo
        tipo="texto"
        id="portal-unidad-telefonos"
        etiqueta="Teléfonos"
        maxLength={255}
        disabled={bloqueado}
        value={telefonos}
        error={errorTelefonos ?? servidorTelefonos}
        onChange={(evento) => {
          setTelefonos(evento.target.value);
          if (errorTelefonos) setErrorTelefonos(undefined);
        }}
      />
      <Campo
        tipo="texto"
        id="portal-unidad-equipos"
        etiqueta="Equipos"
        maxLength={255}
        disabled={bloqueado}
        value={equipos}
        error={errorEquipos ?? servidorEquipos}
        onChange={(evento) => {
          setEquipos(evento.target.value);
          if (errorEquipos) setErrorEquipos(undefined);
        }}
      />
    </DialogoCatalogo>
  );
}
