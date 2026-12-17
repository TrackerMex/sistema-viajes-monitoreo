// migracion-portal-cliente (15, parte D, R67): «Contactos de monitoreo» del
// portal del cliente. Muestra el directorio con teléfonos (`tel:`) y correos
// (`mailto:`) tal como vinieron importados; las acciones de alta, cambio y
// baja solo existen para `cliente_editor` y van por `useOperacionPortal`.
import { useQuery } from "@tanstack/react-query";
import { Fragment, useState } from "react";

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
import { DialogoContacto } from "./DialogoContacto";
import { TablaCatalogo } from "./TablaCatalogo";
import { Entero, partible } from "./textos";

type ContactoCatalogo = components["schemas"]["Contacto"];
type ClienteDelPortal = components["schemas"]["ClienteDeSesion"];

export interface PropsDePantallaContactos {
  api: ClienteApi;
  rol: Rol;
  clientes: ClienteDelPortal[];
}

const TEXTO_SOLO_LECTURA =
  "No se pueden guardar cambios: la aplicación está en modo de solo lectura.";

type DialogoAbierto =
  | { tipo: "contacto"; contacto: ContactoCatalogo | null }
  | { tipo: "baja"; contacto: ContactoCatalogo }
  | null;

/** «Critica» guardada se muestra «Crítica»; cualquier otro valor se muestra tal cual. */
function mostrarPrioridad(valor: string | null | undefined): string {
  const tokens = (valor ?? "")
    .split(",")
    .map((token) => token.trim())
    .filter(Boolean)
    .map((token) => (token === "Critica" ? "Crítica" : token));
  return tokens.length ? tokens.join(", ") : "Normal";
}

function ListaDeEnlaces({ valores, esquema }: { valores: string[]; esquema: "tel" | "mailto" }) {
  if (!valores.length) return <span className="text-texto-tenue">—</span>;
  return (
    <>
      {valores.map((valor, indice) => (
        <Fragment key={indice}>
          {indice > 0 ? ", " : null}
          <a
            href={`${esquema}:${valor}`}
            className="inline-flex min-h-11 items-center text-acento underline wrap-break-word"
          >
            {esquema === "tel" ? <Entero>{valor}</Entero> : partible(valor)}
          </a>
        </Fragment>
      ))}
    </>
  );
}

export function PantallaContactos({ api, rol, clientes }: PropsDePantallaContactos) {
  const esEditor = rol === "cliente_editor";
  const operacion = useOperacionPortal(api);
  const [clienteId, setClienteId] = useState<number | undefined>(clientes[0]?.id);
  const [dialogo, setDialogo] = useState<DialogoAbierto>(null);

  const clienteSeleccionado = clientes.find((cliente) => cliente.id === clienteId) ?? clientes[0];
  const idCliente = clienteSeleccionado?.id;

  const contactos = useQuery({
    queryKey: ["portal-contactos", idCliente],
    enabled: idCliente !== undefined,
    retry: false,
    queryFn: async ({ signal }) => {
      const { data } = await api.GET("/api/v2/contactos", {
        params: { query: idCliente !== undefined ? { cliente: idCliente } : {} },
        signal,
      });
      if (!data) throw new Error("Respuesta de contactos incompleta.");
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

  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo="Contactos de monitoreo"
        miga={miga}
        herramientas={
          esEditor ? (
            <Boton
              disabled={operacion.deshabilitado}
              onClick={() => abrir({ tipo: "contacto", contacto: null })}
            >
              Agregar contacto
            </Boton>
          ) : undefined
        }
      />
      {esEditor && operacion.soloLectura ? (
        <p className="text-cuerpo-chico text-texto-tenue wrap-break-word">{TEXTO_SOLO_LECTURA}</p>
      ) : null}
      {!clientes.length ? (
        <Aviso tono="info">Tu usuario no tiene una empresa asignada.</Aviso>
      ) : null}
      {clientes.length > 1 ? (
        <Campo
          tipo="seleccion"
          id="portal-contactos-cliente"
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

      {contactos.isPending ? (
        <Esqueleto etiqueta="Cargando contactos" className="min-h-48" />
      ) : contactos.isError && !contactos.data ? (
        <Aviso
          tono="error"
          acciones={
            <Boton variante="borde" onClick={() => void contactos.refetch()}>
              Reintentar
            </Boton>
          }
        >
          No se pudieron cargar los contactos.
        </Aviso>
      ) : contactos.data ? (
        <div className="flex flex-col gap-3">
          {contactos.isError ? (
            <Aviso
              tono="error"
              acciones={
                <Boton variante="borde" onClick={() => void contactos.refetch()}>
                  Reintentar
                </Boton>
              }
            >
              No se pudo actualizar la lista de contactos. Se conserva la última lista cargada.
            </Aviso>
          ) : null}
          {contactos.data.contactos.length ? (
            <TablaCatalogo
              etiqueta="Contactos de monitoreo"
              encabezados={[
                "Nombre",
                "Cargo",
                "Área",
                "Prioridad",
                "Teléfonos",
                "Correos",
                "Acciones",
                "Observaciones",
              ]}
              tablaDesde="xl"
              filas={contactos.data.contactos.map((contacto) => ({
                id: contacto.id,
                datos: [
                  contacto.nombre,
                  contacto.cargo?.trim() || "—",
                  contacto.area?.trim() || "—",
                  mostrarPrioridad(contacto.prioridad),
                  <ListaDeEnlaces key="t" valores={contacto.telefonos} esquema="tel" />,
                  <ListaDeEnlaces key="c" valores={contacto.correos} esquema="mailto" />,
                  contacto.acciones?.trim() || "—",
                  contacto.observaciones?.trim() || "—",
                ],
                acciones: esEditor ? (
                  <>
                    <Boton
                      variante="texto"
                      disabled={operacion.deshabilitado}
                      onClick={() => abrir({ tipo: "contacto", contacto })}
                    >
                      Editar contacto {partible(contacto.nombre)}
                    </Boton>
                    <Boton
                      variante="texto"
                      disabled={operacion.deshabilitado}
                      onClick={() => abrir({ tipo: "baja", contacto })}
                    >
                      Quitar contacto {partible(contacto.nombre)}
                    </Boton>
                  </>
                ) : null,
              }))}
            />
          ) : (
            <Vacio>
              Todavía no hay contactos. Agrega el primero para el directorio de monitoreo.
            </Vacio>
          )}
        </div>
      ) : null}

      {dialogo?.tipo === "contacto" && idCliente !== undefined ? (
        <DialogoContacto
          operacion={operacion}
          clienteId={idCliente}
          contacto={
            dialogo.contacto
              ? (contactos.data?.contactos.find((c) => c.id === dialogo.contacto?.id) ?? null)
              : null
          }
          alCerrar={cerrar}
        />
      ) : null}
      {dialogo?.tipo === "baja" ? (
        <DialogoBaja
          titulo={`Quitar a ${dialogo.contacto.nombre}`}
          operacion={operacion}
          descripcion={`El contacto ${dialogo.contacto.nombre} dejará de aparecer en el directorio de monitoreo.`}
          textoBoton="Quitar"
          fila={contactos.data?.contactos.find((c) => c.id === dialogo.contacto.id) ?? null}
          alConfirmar={(version) =>
            operacion.enviar(
              "DELETE",
              `/api/v2/contactos/${dialogo.contacto.id}`,
              null,
              version,
              `Contacto ${dialogo.contacto.nombre} quitado`,
            )
          }
          alCerrar={cerrar}
        />
      ) : null}
    </div>
  );
}
