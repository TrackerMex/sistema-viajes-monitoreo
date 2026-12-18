// Marco de los layouts con sesión (migracion-auth-roles, R34; sistema-de-diseno,
// R33): MarcoApp con los destinos del grupo y el menú de la cuenta, con el
// nombre del usuario, «Mi cuenta» (la cuenta de Clerk: contraseña y doble
// factor) y «Cerrar sesión».
import { useQuery } from "@tanstack/react-query";
import { Suspense, lazy, useContext, useRef, type ReactNode } from "react";

import { useAhora, useFase, useRevisandoSesion } from "../api/fase";
import { useEventos } from "../tiempo-real/useEventos";
import { destinosDeCliente, destinosDeMonitoreo } from "../navegacion";
import { EstadoDatos } from "../ui/EstadoDatos";
import { CampanaNotificaciones } from "../ui/CampanaNotificaciones";

// Fuera del arranque (mensajes-viaje, R12): la campana de cliente llega en
// su propio chunk cuando el marco del grupo cliente la monta.
const CampanaMensajes = lazy(async () =>
  import("../ui/CampanaMensajes").then((m) => ({ default: m.CampanaMensajes })),
);
import { MarcoApp } from "../ui/MarcoApp";
import { CargandoSesion } from "./pantallas";
import { SesionActiva, type EstadoDeAuth } from "./estado";
import { SalidaDeSesion, type PreguntaAlSalir } from "./salida";
import type { Grupo } from "./guardas";

interface PropsDeMarco {
  grupo: Grupo;
  administrador?: boolean | undefined;
  /** Solo portal del cliente (R50): el editor ve «Planificar viaje». */
  esEditor?: boolean | undefined;
  nombre: string;
  auth: EstadoDeAuth;
  children: ReactNode;
}

export function MarcoDeUsuario(props: PropsDeMarco) {
  // Desmontar también la consulta de fase de la cuenta anterior mientras
  // el router vuelve a evaluar los permisos de la sesión activa.
  if (useContext(SesionActiva) !== props.auth.idSesion) return <CargandoSesion />;
  return <MarcoDeSesion {...props} />;
}

function MarcoDeSesion({
  grupo,
  administrador,
  esEditor = false,
  nombre,
  auth,
  children,
}: PropsDeMarco) {
  const fase = useFase(auth.api);
  const ahora = useAhora();
  const revisando = useRevisandoSesion();
  // Motor de reglas (R17/R18): el flujo SSE invalida las consultas del
  // monitoreo; solo en el grupo de monitoreo y con la sesión activa.
  useEventos({
    obtenerToken: auth.obtenerToken ?? (async () => null),
    habilitado: grupo === "monitoreo" && !revisando,
    idSesion: auth.idSesion,
    alSinSesion: () => void auth.cerrarSesion(),
    vigente: () => grupo === "monitoreo",
  });
  // La cola de viaje da el total de activas incluso al pedir solo una fila.
  // Una escritura invalida la misma familia de consultas que usa la pantalla.
  const contador = useQuery({
    queryKey: ["incidencias", "contador", auth.idSesion],
    enabled: grupo === "monitoreo" && !revisando,
    retry: false,
    staleTime: 30_000,
    queryFn: async ({ signal }) => {
      const { data } = await auth.api.GET("/api/v2/incidencias", {
        params: { query: { origen: "viaje", limite: 1 } },
        signal,
      });
      return data?.activas ?? null;
    },
  });
  const preguntaRef = useRef<PreguntaAlSalir | null>(null);
  if (revisando) return <CargandoSesion />;
  const alCerrarSesion = () => {
    const pregunta = preguntaRef.current;
    if (!pregunta) return void auth.cerrarSesion();
    void pregunta().then((salir) => (salir ? auth.cerrarSesion() : undefined));
  };
  const aviso = fase.escrituraNativa ? undefined : (
    <EstadoDatos
      estado={fase.estado}
      ultimoRefresco={fase.ultimoRefresco}
      ahora={ahora}
      alReintentar={fase.reintentar}
    />
  );

  return (
    <MarcoApp
      usuario={{ nombre }}
      destinos={
        grupo === "monitoreo"
          ? destinosDeMonitoreo(
              administrador === true,
              contador.isSuccess ? (contador.data ?? undefined) : undefined,
            )
          : destinosDeCliente(esEditor)
      }
      alAbrirMiCuenta={() => auth.abrirMiCuenta()}
      alCerrarSesion={alCerrarSesion}
      aviso={aviso}
      campana={
        grupo === "monitoreo" ? (
          <CampanaNotificaciones api={auth.api} idSesion={auth.idSesion} />
        ) : (
          <Suspense fallback={null}>
            <CampanaMensajes api={auth.api} idSesion={auth.idSesion} />
          </Suspense>
        )
      }
    >
      <SalidaDeSesion value={preguntaRef}>{children}</SalidaDeSesion>
    </MarcoApp>
  );
}
