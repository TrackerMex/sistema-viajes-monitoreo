// R50–R64: «Planificar viaje» del portal del cliente. Ruta delgada: la
// composición vive en `-planificar/`. Con `cliente_lector` no se consulta
// nada: se muestra el estado sin permiso (R50).
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";
import { useState } from "react";

import { useFase } from "../../lib/api/fase";
import { ErrorDeApi, type ClienteApi } from "../../lib/auth/api";
import { hoyEnCdmx } from "../../lib/dominio/fechas";
import { Aviso } from "../../lib/ui/Aviso";
import { Boton } from "../../lib/ui/Boton";
import { EnlaceBoton } from "../../lib/ui/EnlaceBoton";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { Esqueleto } from "../../lib/ui/Esqueleto";
import { obtenerViaje } from "./-planificar/apiPlanificar";
import {
  claveDelFormulario,
  formularioPedido,
  validarBusqueda,
  type FormularioPedido,
} from "./-planificar/busqueda";
import { FormularioViaje, type TerminoDeEnvio } from "./-planificar/FormularioViaje";

export const Route = createFileRoute("/_cliente/planificar")({
  component: Planificar,
  validateSearch: validarBusqueda,
});

function Planificar() {
  const {
    auth: { api },
    sesion,
  } = Route.useRouteContext();
  const busqueda = Route.useSearch();
  const clave = claveDelFormulario(busqueda);
  const esEditor = sesion.rol === "cliente_editor";
  // El formulario que se abrió con permiso. Si el permiso se pierde, no se quita
  // hasta que él mismo lo pida: antes pregunta por lo capturado (R50, R60).
  const [abierto, setAbierto] = useState<string | null>(null);
  if (esEditor && abierto !== clave) setAbierto(clave);
  const miga =
    sesion.clientes.length === 1 && sesion.clientes[0]
      ? sesion.clientes[0].nombre
      : "PORTAL DEL CLIENTE";

  return (
    <div className="flex min-w-0 flex-col gap-6">
      <EncabezadoPagina
        titulo="Planificar viaje"
        miga={miga}
        herramientas={
          <EnlaceBoton variante="borde" to="/mis-viajes">
            Volver a Mis viajes
          </EnlaceBoton>
        }
      />
      {!esEditor && abierto !== clave ? (
        <Aviso
          tono="info"
          titulo="Sin permiso"
          acciones={
            <EnlaceBoton variante="borde" to="/mis-viajes">
              Ir a Mis viajes
            </EnlaceBoton>
          }
        >
          Tu usuario solo puede consultar viajes. Pide a un usuario editor de tu empresa que
          programe el viaje.
        </Aviso>
      ) : (
        // Otro modo u otro viaje es otro formulario: empieza limpio (R51, R60).
        <Editor
          key={clave}
          api={api}
          clientes={sesion.clientes}
          pedido={formularioPedido(busqueda)}
          permisoPerdido={!esEditor}
          alQuitar={() => setAbierto(null)}
        />
      )}
    </div>
  );
}

function Editor({
  api,
  clientes,
  pedido: { modo, viajeId },
  permisoPerdido,
  alQuitar,
}: {
  api: ClienteApi;
  clientes: Array<{ id: number; nombre: string }>;
  pedido: FormularioPedido;
  permisoPerdido: boolean;
  alQuitar: () => void;
}) {
  const navegar = Route.useNavigate();
  const queryClient = useQueryClient();
  const fase = useFase(api);

  const viajeConsulta = useQuery({
    queryKey: ["planificar", "viaje", viajeId ?? "ninguno"],
    enabled: viajeId !== undefined,
    queryFn: async ({ signal }) => (await obtenerViaje(api, viajeId!, signal)).viaje,
    retry: 1,
  });
  // El día con el que se ve qué tramos se pueden corregir cambia solo al volver
  // a cargar (R62): a medianoche no se retira una corrección a medio escribir.
  const [diaDeCarga, setDiaDeCarga] = useState(() => hoyEnCdmx(new Date()));

  const alTerminar = (termino: TerminoDeEnvio) => {
    void navegar({ to: "/mis-viajes", search: { viaje: termino.viajeId } });
  };

  // Con el viaje ya cargado el formulario no se desmonta: si una recarga falla,
  // lo dice el propio formulario y lo capturado sigue ahí (R58).
  if (viajeId !== undefined && viajeConsulta.data === undefined) {
    const { error } = viajeConsulta;
    if (!error) return <Esqueleto etiqueta="Cargando viaje" className="min-h-96" />;
    const yaNoExiste = error instanceof ErrorDeApi && error.estado === 404;
    return (
      <Aviso
        tono="error"
        acciones={
          <>
            {yaNoExiste ? null : (
              <Boton variante="borde" onClick={() => void viajeConsulta.refetch()}>
                Reintentar
              </Boton>
            )}
            <EnlaceBoton variante="borde" to="/mis-viajes">
              Ir a Mis viajes
            </EnlaceBoton>
          </>
        }
      >
        {yaNoExiste
          ? error.message
          : "No se pudo cargar el viaje. Revisa tu conexión o vuelve a intentarlo."}
      </Aviso>
    );
  }

  return (
    <FormularioViaje
      api={api}
      clientes={clientes}
      hoy={modo === "corregir" ? diaDeCarga : hoyEnCdmx(new Date())}
      modo={modo}
      escrituraHabilitada={fase.escrituraNativa}
      viajePrecargado={viajeConsulta.data ?? null}
      permisoPerdido={permisoPerdido}
      alQuitar={alQuitar}
      alTerminar={alTerminar}
      alRecargarViaje={async () => {
        const { error } = await viajeConsulta.refetch();
        if (!error) setDiaDeCarga(hoyEnCdmx(new Date()));
        return error;
      }}
      alResponderSoloLectura={() => {
        fase.reintentar();
        void queryClient.invalidateQueries({
          predicate: (consulta) =>
            consulta.queryKey[0] === "planificar" ||
            consulta.queryKey[0] === "viajes" ||
            consulta.queryKey[0] === "viaje",
        });
      }}
    />
  );
}
