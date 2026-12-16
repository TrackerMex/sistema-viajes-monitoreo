// R50–R64: «Planificar viaje» del portal del cliente. Ruta delgada: la
// composición vive en `-planificar/`. Con `cliente_lector` no se consulta
// nada: se muestra el estado sin permiso (R50).
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { createFileRoute } from "@tanstack/react-router";

import { useFase } from "../../lib/api/fase";
import type { ClienteApi } from "../../lib/auth/api";
import { hoyEnCdmx } from "../../lib/dominio/fechas";
import { Aviso } from "../../lib/ui/Aviso";
import { Boton } from "../../lib/ui/Boton";
import { EnlaceBoton } from "../../lib/ui/EnlaceBoton";
import { EncabezadoPagina } from "../../lib/ui/EncabezadoPagina";
import { Esqueleto } from "../../lib/ui/Esqueleto";
import { obtenerViaje } from "./-planificar/apiPlanificar";
import { FormularioViaje, type TerminoDeEnvio } from "./-planificar/FormularioViaje";
import type { ModoPlanificar } from "./-planificar/FormularioViaje";

interface BusquedaDePlanificar {
  duplicar?: number | undefined;
  viaje?: number | undefined;
  modo?: ModoPlanificar | undefined;
}

function numeroPositivo(valor: unknown): number | undefined {
  const numero = typeof valor === "string" ? Number(valor) : (valor as number);
  return Number.isSafeInteger(numero) && numero > 0 ? numero : undefined;
}

function validarBusqueda(entrada: Record<string, unknown>): BusquedaDePlanificar {
  const modo = entrada.modo;
  return {
    duplicar: numeroPositivo(entrada.duplicar),
    viaje: numeroPositivo(entrada.viaje),
    modo:
      modo === "agregar-tramo" || modo === "corregir" || modo === "duplicar" || modo === "crear"
        ? modo
        : undefined,
  };
}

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
      {sesion.rol !== "cliente_editor" ? (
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
        <Editor api={api} clientes={sesion.clientes} busqueda={busqueda} />
      )}
    </div>
  );
}

function Editor({
  api,
  clientes,
  busqueda,
}: {
  api: ClienteApi;
  clientes: Array<{ id: number; nombre: string }>;
  busqueda: BusquedaDePlanificar;
}) {
  const navegar = Route.useNavigate();
  const queryClient = useQueryClient();
  const fase = useFase(api);
  const modo: ModoPlanificar = busqueda.modo ?? (busqueda.duplicar ? "duplicar" : "crear");
  const idPrecarga =
    busqueda.duplicar ??
    (modo === "agregar-tramo" || modo === "corregir" ? busqueda.viaje : undefined);

  const viajeConsulta = useQuery({
    queryKey: ["planificar", "viaje", idPrecarga ?? "ninguno"],
    enabled: idPrecarga !== undefined,
    queryFn: async ({ signal }) => (await obtenerViaje(api, idPrecarga!, signal)).viaje,
  });

  const alTerminar = (termino: TerminoDeEnvio) => {
    void navegar({ to: "/mis-viajes", search: { viaje: termino.viajeId } });
  };

  if (idPrecarga !== undefined && viajeConsulta.isPending)
    return <Esqueleto etiqueta="Cargando viaje" className="min-h-96" />;
  if (idPrecarga !== undefined && viajeConsulta.isError)
    return (
      <Aviso
        tono="error"
        acciones={
          <>
            <Boton variante="borde" onClick={() => void viajeConsulta.refetch()}>
              Reintentar
            </Boton>
            <EnlaceBoton variante="borde" to="/mis-viajes">
              Ir a Mis viajes
            </EnlaceBoton>
          </>
        }
      >
        No se pudo cargar el viaje. Revisa tu conexión o vuelve a intentarlo.
      </Aviso>
    );

  return (
    <FormularioViaje
      api={api}
      clientes={clientes}
      hoy={hoyEnCdmx(new Date())}
      modo={modo}
      escrituraHabilitada={fase.escrituraNativa}
      viajePrecargado={viajeConsulta.data ?? null}
      alTerminar={alTerminar}
      alRecargarViaje={() => void viajeConsulta.refetch()}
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
