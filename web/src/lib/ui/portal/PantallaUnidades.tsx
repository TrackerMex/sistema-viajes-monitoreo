// migracion-portal-cliente (15, parte D, R65–R66): «Unidades» del portal del
// cliente con su tabla de unidades y, debajo, el catálogo de operadores. Las
// lecturas usan el cliente tipado del contrato; las escrituras van por
// `useOperacionPortal`. Un fallo al recargar conserva la tabla ya cargada.
import { useQuery } from "@tanstack/react-query";
import { useState, type ReactNode } from "react";

import { useOperacionPortal } from "../../api/portal";
import type { components } from "../../api/tipos";
import type { ClienteApi } from "../../auth/api";
import type { Rol } from "../../auth/sesion";
import { Aviso } from "../Aviso";
import { Boton } from "../Boton";
import { Campo } from "../Campo";
import { EncabezadoPagina } from "../EncabezadoPagina";
import { Esqueleto } from "../Esqueleto";
import { Vacio } from "../Vacio";
import { DialogoBaja } from "./DialogoBaja";
import { DialogoOperador } from "./DialogoOperador";
import { DialogoUnidad } from "./DialogoUnidad";
import { TablaCatalogo } from "./TablaCatalogo";
type UnidadCatalogo = components["schemas"]["Unidad"];
type OperadorCatalogo = components["schemas"]["Operador"];
type ClienteDelPortal = components["schemas"]["ClienteDeSesion"];

export interface PropsDePantallaUnidades {
  api: ClienteApi;
  rol: Rol;
  clientes: ClienteDelPortal[];
}

const TEXTO_SOLO_LECTURA =
  "No se pueden guardar cambios: la aplicación está en modo de solo lectura.";

/** Estados de una sección: cargando, error sin datos, o datos (con aviso si la recarga falló). */
function SeccionDeCatalogo<T>(props: {
  cargando: boolean;
  fallida: boolean;
  datos: T | undefined;
  etiquetaCarga: string;
  mensajeError: string;
  mensajeRecarga: string;
  alReintentar: () => void;
  children: (datos: T) => ReactNode;
}) {
  if (props.cargando) return <Esqueleto etiqueta={props.etiquetaCarga} className="min-h-40" />;
  if (props.fallida && props.datos === undefined) {
    return (
      <Aviso
        tono="error"
        acciones={
          <Boton variante="borde" onClick={props.alReintentar}>
            Reintentar
          </Boton>
        }
      >
        {props.mensajeError}
      </Aviso>
    );
  }
  if (props.datos === undefined) return null;
  return (
    <div className="flex flex-col gap-3">
      {props.fallida ? (
        <Aviso
          tono="error"
          acciones={
            <Boton variante="borde" onClick={props.alReintentar}>
              Reintentar
            </Boton>
          }
        >
          {props.mensajeRecarga}
        </Aviso>
      ) : null}
      {props.children(props.datos)}
    </div>
  );
}

type DialogoAbierto =
  | { tipo: "unidad"; unidad: UnidadCatalogo | null }
  | { tipo: "operador"; operador: OperadorCatalogo | null }
  | { tipo: "baja-operador"; operador: OperadorCatalogo }
  | null;

export function PantallaUnidades({ api, rol, clientes }: PropsDePantallaUnidades) {
  const esEditor = rol === "cliente_editor";
  const operacion = useOperacionPortal(api);
  const [clienteId, setClienteId] = useState<number | undefined>(clientes[0]?.id);
  const [dialogo, setDialogo] = useState<DialogoAbierto>(null);

  const clienteSeleccionado = clientes.find((cliente) => cliente.id === clienteId) ?? clientes[0];
  const idCliente = clienteSeleccionado?.id;

  const unidades = useQuery({
    queryKey: ["portal-unidades", idCliente],
    enabled: idCliente !== undefined,
    retry: false,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/unidades", {
        params: { query: { cliente: idCliente ?? 0 } },
        signal,
      });
      if (!data) throw new Error("Respuesta de unidades incompleta.");
      return data;
    },
  });
  const operadores = useQuery({
    queryKey: ["portal-operadores", idCliente],
    enabled: idCliente !== undefined,
    retry: false,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/operadores", {
        params: { query: { cliente: idCliente ?? 0 } },
        signal,
      });
      if (!data) throw new Error("Respuesta de operadores incompleta.");
      return data;
    },
  });

  const abrir = (apertura: Exclude<DialogoAbierto, null>) => {
    operacion.limpiar();
    setDialogo(apertura);
  };
  const cerrar = () => {
    setDialogo(null);
    operacion.limpiar();
  };

  const miga =
    clienteSeleccionado && clientes.length === 1
      ? clienteSeleccionado.nombre
      : "PORTAL DEL CLIENTE";

  const textoSoloLectura = esEditor && operacion.soloLectura && (
    <p className="text-cuerpo-chico text-texto-tenue wrap-break-word">{TEXTO_SOLO_LECTURA}</p>
  );

  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo="Unidades"
        miga={miga}
        herramientas={
          esEditor ? (
            <Boton
              disabled={operacion.deshabilitado}
              onClick={() => abrir({ tipo: "unidad", unidad: null })}
            >
              Agregar unidad
            </Boton>
          ) : undefined
        }
      />
      {esEditor && operacion.soloLectura ? textoSoloLectura : null}
      {!clientes.length ? (
        <Aviso tono="info">Tu usuario no tiene una empresa asignada.</Aviso>
      ) : null}
      {clientes.length > 1 ? (
        <Campo
          tipo="seleccion"
          id="portal-unidades-cliente"
          etiqueta="Cliente"
          value={String(idCliente ?? "")}
          onChange={(evento) => setClienteId(Number(evento.target.value))}
        >
          {clientes.map((cliente) => (
            <option key={cliente.id} value={String(cliente.id)}>
              {cliente.nombre}
            </option>
          ))}
        </Campo>
      ) : null}

      <section aria-label="Unidades" className="flex min-w-0 flex-col gap-3">
        <h2 className="text-titulo-tarjeta text-texto">Unidades</h2>
        <SeccionDeCatalogo
          cargando={unidades.isPending}
          fallida={unidades.isError}
          datos={unidades.data}
          etiquetaCarga="Cargando unidades"
          mensajeError="No se pudieron cargar las unidades."
          mensajeRecarga="No se pudo actualizar la lista de unidades. Se conserva la última lista cargada."
          alReintentar={() => void unidades.refetch()}
        >
          {(datos) =>
            datos.unidades.length ? (
              <TablaCatalogo
                etiqueta="Unidades del cliente"
                encabezados={[
                  "Económico",
                  "Placas",
                  "Operador",
                  "Teléfonos",
                  "Equipos",
                  <span className="sr-only" key="op">
                    Opciones
                  </span>,
                ]}
                filas={datos.unidades.map((unidad) => [
                  unidad.economico,
                  unidad.placas?.trim() || "—",
                  unidad.operador?.trim() || "Sin asignar",
                  unidad.telefonos?.trim() || "—",
                  unidad.equipos?.trim() || "—",
                  esEditor ? (
                    <Boton
                      variante="texto"
                      disabled={operacion.deshabilitado}
                      onClick={() => abrir({ tipo: "unidad", unidad })}
                    >
                      Editar unidad {unidad.economico}
                    </Boton>
                  ) : null,
                ])}
              />
            ) : (
              <Vacio>Todavía no hay unidades. Agrega la primera para programar viajes.</Vacio>
            )
          }
        </SeccionDeCatalogo>
      </section>

      <section aria-label="Operadores" className="flex min-w-0 flex-col gap-3">
        <div className="flex flex-wrap items-center justify-between gap-3">
          <h2 className="text-titulo-tarjeta text-texto">Operadores</h2>
          {esEditor ? (
            <Boton
              disabled={operacion.deshabilitado}
              onClick={() => abrir({ tipo: "operador", operador: null })}
            >
              Agregar operador
            </Boton>
          ) : null}
        </div>
        {esEditor && operacion.soloLectura ? textoSoloLectura : null}
        <SeccionDeCatalogo
          cargando={operadores.isPending}
          fallida={operadores.isError}
          datos={operadores.data}
          etiquetaCarga="Cargando operadores"
          mensajeError="No se pudieron cargar los operadores."
          mensajeRecarga="No se pudo actualizar la lista de operadores. Se conserva la última lista cargada."
          alReintentar={() => void operadores.refetch()}
        >
          {(datos) =>
            datos.operadores.length ? (
              <TablaCatalogo
                etiqueta="Operadores del cliente"
                encabezados={[
                  "Nombre",
                  "Teléfonos",
                  <span className="sr-only" key="op">
                    Opciones
                  </span>,
                ]}
                filas={datos.operadores.map((operador) => [
                  operador.nombre,
                  operador.telefonos?.trim() || "—",
                  esEditor ? (
                    <span key="acciones" className="flex flex-wrap gap-1">
                      <Boton
                        variante="texto"
                        disabled={operacion.deshabilitado}
                        onClick={() => abrir({ tipo: "operador", operador })}
                      >
                        Editar operador {operador.nombre}
                      </Boton>
                      <Boton
                        variante="texto"
                        disabled={operacion.deshabilitado}
                        onClick={() => abrir({ tipo: "baja-operador", operador })}
                      >
                        Dar de baja a {operador.nombre}
                      </Boton>
                    </span>
                  ) : null,
                ])}
              />
            ) : (
              <Vacio>
                Todavía no hay operadores. Agrega el primero para asignarlo a una unidad.
              </Vacio>
            )
          }
        </SeccionDeCatalogo>
      </section>

      {dialogo?.tipo === "unidad" && idCliente !== undefined ? (
        <DialogoUnidad
          operacion={operacion}
          clienteId={idCliente}
          unidad={
            dialogo.unidad
              ? (unidades.data?.unidades.find((u) => u.id === dialogo.unidad?.id) ?? null)
              : null
          }
          operadores={operadores.data?.operadores ?? []}
          operadoresFallaron={operadores.isError}
          alReintentarOperadores={() => void operadores.refetch()}
          alCerrar={cerrar}
        />
      ) : null}
      {dialogo?.tipo === "operador" && idCliente !== undefined ? (
        <DialogoOperador
          operacion={operacion}
          clienteId={idCliente}
          operador={
            dialogo.operador
              ? (operadores.data?.operadores.find((o) => o.id === dialogo.operador?.id) ?? null)
              : null
          }
          alCerrar={cerrar}
        />
      ) : null}
      {dialogo?.tipo === "baja-operador" ? (
        <DialogoBaja
          titulo={`Dar de baja a ${dialogo.operador.nombre}`}
          operacion={operacion}
          descripcion={`El operador ${dialogo.operador.nombre} dejará de aparecer en el catálogo. Si está asignado a una unidad activa, la baja se rechazará.`}
          textoBoton="Dar de baja"
          fila={operadores.data?.operadores.find((o) => o.id === dialogo.operador.id) ?? null}
          alConfirmar={(version) =>
            operacion.enviar(
              "DELETE",
              `/api/v2/operadores/${dialogo.operador.id}`,
              null,
              version,
              `Operador ${dialogo.operador.nombre} dado de baja`,
            )
          }
          alCerrar={cerrar}
        />
      ) : null}
    </div>
  );
}
