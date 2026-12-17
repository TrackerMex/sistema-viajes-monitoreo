// KPIs del periodo, informe ejecutivo e informes guardados (16, R30 y
// R33–R38): consulta por periodo con indicadores que filtran, gráficas con su
// equivalente textual, guardar/descargar desde «Total», lista y detalle de
// copias guardadas (la proyección de cliente, sin historial) y retiro
// confirmado. Solo monitoreo consulta y guarda; el cliente solo ve sus copias.
import { QueryClientContext } from "@tanstack/react-query";
import { useContext, useEffect, useRef, useState } from "react";

import { ErrorDeApi, type ClienteApi } from "../auth/api";
import {
  consultarPeriodo,
  descargarInforme,
  descargarPeriodo,
  guardarInforme,
  listarInformes,
  nuevaClave,
  obtenerInforme,
  reemplazarInforme,
  retirarInforme,
  type DetalleInformeGuardado,
  type FilaInforme,
  type InformeDePeriodo,
  type ResumenInformeGuardado,
} from "../api/importaciones";
import { bloquearEscritura } from "../api/fase";
import { formatearFechaHora } from "../dominio/fechas";
import { cn } from "../utils";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Campo } from "./Campo";
import { Dialogo } from "./Dialogo";
import { EnlaceBoton } from "./EnlaceBoton";
import { Esqueleto } from "./Esqueleto";
import { TablaDeInforme, type ColumnaDeInforme } from "./TablaDeInforme";
import { Tarjeta } from "./Tarjeta";
import { useConfirmacion } from "./Toast";
import { Vacio } from "./Vacio";

export type ModoInformes = "kpis" | "informes" | "guardados";

// Color por estado según visual-direction §3 (tokens `--color-*`): ok solo
// para «A tiempo»; «En curso» va en `texto` (el negro con que la línea de
// tiempo marca dónde va el viaje), retraso para «Con retraso», acento para
// lo programado y neutro para cancelados (3c/H7, encargo 3h).
// `etiquetaFila` va en singular para un tramo («Programado»); los indicadores
// siguen en plural (3d/5).
const CATEGORIAS = [
  { id: "a_tiempo", etiqueta: "A tiempo", etiquetaFila: "A tiempo", claseBarra: "bg-ok" },
  {
    id: "con_retraso",
    etiqueta: "Con retraso",
    etiquetaFila: "Con retraso",
    claseBarra: "bg-retraso",
  },
  { id: "en_ruta", etiqueta: "En curso", etiquetaFila: "En curso", claseBarra: "bg-texto" },
  {
    id: "programados",
    etiqueta: "Programados",
    etiquetaFila: "Programado",
    claseBarra: "bg-acento",
  },
  { id: "cancelados", etiqueta: "Cancelados", etiquetaFila: "Cancelado", claseBarra: "bg-neutro" },
] as const;

function fechaCorta(iso: string | null | undefined): string {
  if (!iso) return "—";
  const m = /^(\d{4})-(\d{2})-(\d{2})/.exec(iso);
  return m ? `${m[3]}/${m[2]}/${m[1]}` : iso;
}

function periodoTexto(desde: string | null | undefined, hasta: string | null | undefined): string {
  return `${fechaCorta(desde)} a ${fechaCorta(hasta)}`;
}

const COLUMNAS_EJECUTIVO: ColumnaDeInforme[] = [
  { id: "folio", etiqueta: "Folio", anchoMinimo: true },
  { id: "economico", etiqueta: "Económico", anchoMinimo: true },
  { id: "tramo", etiqueta: "Tramo" },
  { id: "ruta", etiqueta: "Ruta" },
  { id: "salida", etiqueta: "Salida de patio", derecha: true },
  { id: "cita", etiqueta: "Cita de carga", derecha: true },
  { id: "salida_carga", etiqueta: "Salida de carga", derecha: true },
  { id: "descarga", etiqueta: "Descarga", derecha: true },
  { id: "gps", etiqueta: "Validación GPS" },
];

const COLUMNAS_KPIS: ColumnaDeInforme[] = [
  { id: "folio", etiqueta: "Folio", anchoMinimo: true },
  { id: "economico", etiqueta: "Económico" },
  { id: "cliente", etiqueta: "Cliente" },
  { id: "tramo", etiqueta: "Tramo" },
  { id: "estado", etiqueta: "Estado" },
];

function horaCorta(valor: string | null | undefined): string {
  if (!valor) return "—";
  // Fecha y hora van con espacio duro: no se parten entre sí y el texto
  // se lee completo aunque la celda se parta por otro lado (3g).
  return formatearFechaHora(valor).replace(" ", "\u00A0");
}

function textoGps(fila: FilaInforme, referencia?: string | null): string {
  const gps = fila.validacion_gps;
  if (!gps) return "Sin validación GPS";
  const estado = gps.estado.trim();
  if (!gps.fecha) return "Sin fecha de validación";
  const etiqueta =
    estado === "validado"
      ? "Validado"
      : estado === "parcial"
        ? "Validación parcial"
        : estado === "no_aplica"
          ? "No aplica"
          : estado === "pendiente"
            ? "Pendiente de validación"
            : estado;
  const antiguedad =
    gps.antiguedad_minutos != null
      ? ` (hace ${gps.antiguedad_minutos} min${referencia ? ` al ${formatearFechaHora(referencia)}` : ""})`
      : "";
  return `${etiqueta} · ${formatearFechaHora(gps.fecha)}${antiguedad}`;
}

function descargarBlob(blob: Blob, nombre: string) {
  const url = URL.createObjectURL(blob);
  const enlace = document.createElement("a");
  enlace.href = url;
  enlace.download = nombre;
  enlace.click();
  URL.revokeObjectURL(url);
}

export interface PropsDeInformesPeriodo {
  api: ClienteApi;
  rol: string;
  clientes: readonly { id: number; nombre: string }[];
  soloLectura?: boolean | undefined;
  modo: ModoInformes;
}

export function InformesPeriodo({
  api,
  rol,
  clientes,
  soloLectura = false,
  modo,
}: PropsDeInformesPeriodo) {
  const anunciar = useConfirmacion();
  const queryClient = useContext(QueryClientContext);
  // Un 503 `solo_lectura` al guardar o retirar actualiza el estado común por
  // el mismo camino que el resto de las pantallas: `bloquearEscritura` marca
  // la fase compartida (la ruta la refleja en la prop) y aquí se refleja de
  // inmediato (R31, patrón de `api/fase`).
  const [bloqueadaLocal, setBloqueadaLocal] = useState(false);
  const soloLecturaEfectiva = soloLectura || bloqueadaLocal;
  const alResponder503 = (error: unknown): boolean => {
    if (error instanceof ErrorDeApi && error.estado === 503 && error.codigo === "solo_lectura") {
      setBloqueadaLocal(true);
      if (queryClient) bloquearEscritura(queryClient);
      return true;
    }
    return false;
  };
  const primerFiltroRef = useRef<HTMLInputElement | null>(null);
  const enfocarPrimerFiltro = () => primerFiltroRef.current?.focus();
  const esCliente = rol === "cliente_editor" || rol === "cliente_lector";
  const puedeConsultar = !esCliente;
  const [desde, setDesde] = useState("");
  const [hasta, setHasta] = useState("");
  const [clienteId, setClienteId] = useState<number | "">(clientes[0]?.id ?? "");
  const [estadoFiltro, setEstadoFiltro] = useState("");
  const [categoria, setCategoria] = useState<string | null>(null);
  const [pagina, setPagina] = useState(1);
  const [informe, setInforme] = useState<InformeDePeriodo | null>(null);
  const [cargando, setCargando] = useState(false);
  const [fallo, setFallo] = useState<string | null>(null);
  const [falloDescarga, setFalloDescarga] = useState<{
    mensaje: string;
    conflicto: boolean;
  } | null>(null);
  const [sinPermiso, setSinPermiso] = useState(false);
  const [titulo, setTitulo] = useState("");
  const [guardando, setGuardando] = useState(false);
  const [copiaGuardada, setCopiaGuardada] = useState<ResumenInformeGuardado | null>(null);
  // 409 de copia duplicada: la vigente para reemplazarla sin reescribir el título (R22, 2k).
  const [conflictoCopia, setConflictoCopia] = useState<{ id: number; version: string } | null>(
    null,
  );
  const [guardados, setGuardados] = useState<ResumenInformeGuardado[]>([]);
  const [paginaGuardados, setPaginaGuardados] = useState(1);
  const [totalGuardados, setTotalGuardados] = useState(0);
  const [detalle, setDetalle] = useState<DetalleInformeGuardado | null>(null);
  const [retirarId, setRetirarId] = useState<ResumenInformeGuardado | null>(null);
  const cancelarRetiroRef = useRef<HTMLButtonElement | null>(null);
  // El botón que abrió el retiro y el encabezado de la sección: al cerrar,
  // el foco vuelve a aquél; si la copia ya no está en la lista, al
  // encabezado (R39), nunca a `body`.
  const botonRetirarRef = useRef<HTMLButtonElement | null>(null);
  const tituloGuardadosRef = useRef<HTMLHeadingElement | null>(null);
  const estabaRetirandoRef = useRef(false);
  const enVuelo = useRef(false);
  const enVueloClave = useRef<string | null>(null);
  const secuencia = useRef(0);
  // Foto de los filtros con los que se consultó: guardar y descargar usan
  // esos valores, nunca los que estén en los campos sin consultar (H4).
  const [consultados, setConsultados] = useState<{
    desde: string;
    hasta: string;
    clienteId: number | "";
    estadoFiltro: string;
  } | null>(null);
  const desactualizado = Boolean(
    informe &&
    consultados &&
    (desde !== consultados.desde ||
      hasta !== consultados.hasta ||
      clienteId !== consultados.clienteId ||
      estadoFiltro !== consultados.estadoFiltro),
  );

  useEffect(() => {
    if (retirarId) {
      estabaRetirandoRef.current = true;
      cancelarRetiroRef.current?.focus();
      return;
    }
    if (!estabaRetirandoRef.current) return;
    estabaRetirandoRef.current = false;
    const abridor = botonRetirarRef.current;
    const destino = abridor && document.contains(abridor) ? abridor : tituloGuardadosRef.current;
    destino?.focus();
  }, [retirarId]);

  const sinAcceso = !puedeConsultar && modo !== "guardados";

  const consultar = async (paginaNueva = pagina, categoriaNueva = categoria) => {
    if (!desde || !hasta) return;
    const filtrosConsulta = { desde, hasta, clienteId, estadoFiltro };
    const claveParams = JSON.stringify({ ...filtrosConsulta, categoriaNueva, paginaNueva, modo });
    // Doble clic con los mismos parámetros: una sola petición. Cambiar de
    // indicador o página con otra en curso sí lanza la nueva y gana lo último
    // (la secuencia descarta la respuesta vieja).
    if (enVuelo.current && enVueloClave.current === claveParams) return;
    enVuelo.current = true;
    enVueloClave.current = claveParams;
    const miSecuencia = ++secuencia.current;
    setCargando(true);
    setFallo(null);
    try {
      const respuesta = await consultarPeriodo(api, modo === "kpis" ? "kpis" : "ejecutivo", {
        desde: filtrosConsulta.desde,
        hasta: filtrosConsulta.hasta,
        clientes:
          typeof filtrosConsulta.clienteId === "number" ? filtrosConsulta.clienteId : undefined,
        estado: filtrosConsulta.estadoFiltro || undefined,
        categoria: categoriaNueva ?? undefined,
        paginaDetalle: paginaNueva,
        limiteDetalle: 25,
      });
      if (secuencia.current !== miSecuencia) return;
      setInforme(respuesta);
      setConsultados(filtrosConsulta);
      setConflictoCopia(null);
      setFalloDescarga(null);
      setSinPermiso(false);
    } catch (error) {
      if (secuencia.current !== miSecuencia) return;
      if (error instanceof ErrorDeApi && (error.estado === 403 || error.estado === 404)) {
        setInforme(null);
        setSinPermiso(true);
      } else if (error instanceof ErrorDeApi) {
        setFallo(error.message);
      } else {
        setFallo("No se pudo consultar el periodo. Vuelve a intentarlo.");
      }
    } finally {
      if (secuencia.current === miSecuencia) {
        enVuelo.current = false;
        enVueloClave.current = null;
        setCargando(false);
      }
    }
  };

  const cargarGuardados = async (paginaNueva = paginaGuardados) => {
    try {
      const respuesta = await listarInformes(api, {
        clientes: esCliente && clientes[0] ? clientes[0].id : undefined,
        pagina: paginaNueva,
        limite: 25,
      });
      setGuardados(respuesta.informes);
      setTotalGuardados(respuesta.total);
    } catch (error) {
      if (error instanceof ErrorDeApi && (error.estado === 403 || error.estado === 404)) {
        setGuardados([]);
        setSinPermiso(true);
      } else if (error instanceof ErrorDeApi) {
        setFallo(error.message);
      }
    }
  };

  useEffect(() => {
    if (modo === "guardados" || modo === "informes") void cargarGuardados(1);
    // Solo al montar: las páginas siguientes las pide cada botón.
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [modo]);

  // El cuerpo de guardar/reemplazar sale de la foto consultada y del
  // título ya escrito: reemplazar no vuelve a pedirlo (2k).
  const cuerpoGuardado = () => {
    if (!informe?.version_consulta || !consultados || typeof consultados.clienteId !== "number") {
      return null;
    }
    return {
      titulo: titulo.trim(),
      cliente_id: consultados.clienteId,
      desde: consultados.desde,
      hasta: consultados.hasta,
      estado: consultados.estadoFiltro || null,
      version_consulta: informe.version_consulta,
    };
  };

  const alGuardarOk = (guardado: ResumenInformeGuardado) => {
    setCopiaGuardada(guardado);
    setConflictoCopia(null);
    anunciar?.("Informe guardado en Informes.");
    void cargarGuardados(1);
  };

  const guardar = async () => {
    // El contrato pide `cliente_id` numérico: sin un cliente consultado no se guarda.
    const cuerpo = cuerpoGuardado();
    if (!cuerpo || desactualizado || !titulo.trim() || guardando) return;
    setGuardando(true);
    setFallo(null);
    try {
      const guardado = await guardarInforme(api, cuerpo, nuevaClave());
      alGuardarOk(guardado);
    } catch (error) {
      if (alResponder503(error)) {
        setFallo(null);
      } else if (
        error instanceof ErrorDeApi &&
        error.estado === 409 &&
        typeof error.informe_id === "number" &&
        typeof error.version === "string"
      ) {
        // Ya hay una copia vigente de esta consulta: se ofrece reemplazarla
        // con su versión, sin volver a escribir el título (R22, 2k).
        setConflictoCopia({ id: error.informe_id, version: error.version });
        setFallo(null);
      } else if (error instanceof ErrorDeApi) {
        setFallo(error.message);
      }
    } finally {
      setGuardando(false);
    }
  };

  const reemplazarCopia = async () => {
    const cuerpo = cuerpoGuardado();
    if (!cuerpo || !conflictoCopia || guardando) return;
    setGuardando(true);
    setFallo(null);
    try {
      const guardado = await reemplazarInforme(
        api,
        conflictoCopia.id,
        cuerpo,
        nuevaClave(),
        conflictoCopia.version,
      );
      alGuardarOk(guardado);
    } catch (error) {
      if (alResponder503(error)) {
        setFallo(null);
      } else if (
        error instanceof ErrorDeApi &&
        error.estado === 409 &&
        typeof error.informe_id === "number" &&
        typeof error.version === "string"
      ) {
        // Volvió a cambiar: la oferta sigue con la versión nueva y el
        // aviso explica qué pasó; el título escrito se conserva.
        setConflictoCopia({ id: error.informe_id, version: error.version });
        setFallo(
          "La copia guardada volvió a cambiar mientras la reemplazabas. Tu título se conserva: revísala y vuelve a reemplazarla.",
        );
      } else if (error instanceof ErrorDeApi) {
        setFallo(error.message);
      }
    } finally {
      setGuardando(false);
    }
  };

  const descargarActual = async (formato: "pdf" | "csv") => {
    if (enVuelo.current || !consultados || desactualizado || !informe?.version_consulta) return;
    enVuelo.current = true;
    setFalloDescarga(null);
    try {
      const blob = await descargarPeriodo(
        api,
        modo === "kpis" ? "kpis" : "ejecutivo",
        {
          desde: consultados.desde,
          hasta: consultados.hasta,
          clientes: typeof consultados.clienteId === "number" ? consultados.clienteId : undefined,
          estado: consultados.estadoFiltro || undefined,
        },
        formato,
        informe.version_consulta,
      );
      descargarBlob(blob, `informe-${consultados.desde}-a-${consultados.hasta}.${formato}`);
    } catch (error) {
      if (error instanceof ErrorDeApi && error.estado === 409) {
        setFalloDescarga({
          mensaje:
            "Los datos cambiaron desde que consultaste. Vuelve a consultar para descargar el informe actual.",
          conflicto: true,
        });
      } else if (
        error instanceof ErrorDeApi &&
        (error.estado === 413 ||
          error.estado === 422 ||
          error.estado === 429 ||
          error.estado === 503)
      ) {
        setFalloDescarga({ mensaje: error.message, conflicto: false });
      } else {
        setFalloDescarga({
          mensaje: "No se pudo descargar el informe. Vuelve a intentarlo.",
          conflicto: false,
        });
      }
    } finally {
      enVuelo.current = false;
    }
  };

  const descargarCopia = async (copia: ResumenInformeGuardado, formato: "pdf" | "csv") => {
    if (enVuelo.current) return;
    enVuelo.current = true;
    try {
      const blob = await descargarInforme(api, copia.id, formato);
      descargarBlob(blob, `informe-${copia.id}.${formato}`);
    } catch (error) {
      setFallo(
        error instanceof ErrorDeApi
          ? error.message
          : "No se pudo descargar el informe. Vuelve a intentarlo.",
      );
    } finally {
      enVuelo.current = false;
    }
  };

  const verCopia = async (copia: ResumenInformeGuardado) => {
    try {
      setDetalle(await obtenerInforme(api, copia.id));
    } catch (error) {
      if (error instanceof ErrorDeApi) setFallo(error.message);
    }
  };

  const confirmarRetiro = async () => {
    if (!retirarId?.version) return;
    setGuardando(true);
    try {
      await retirarInforme(api, retirarId.id, nuevaClave(), retirarId.version);
      // Primero la lista recarga (la fila retirada ya no está) y después
      // se cierra: el regreso de foco cae entonces al encabezado de la
      // sección, nunca a `body` (R39).
      await cargarGuardados(paginaGuardados);
      setRetirarId(null);
    } catch (error) {
      if (!alResponder503(error) && error instanceof ErrorDeApi) setFallo(error.message);
    } finally {
      setGuardando(false);
    }
  };

  if (sinAcceso) {
    return (
      <Aviso tono="info" titulo="Sin permiso">
        No tienes permiso para esta acción.{" "}
        <EnlaceBoton variante="enlace" to={esCliente ? "/mis-viajes" : "/inicio"}>
          {esCliente ? "Volver a Mis viajes" : "Volver a Inicio"}
        </EnlaceBoton>
      </Aviso>
    );
  }

  const esGuardados = modo === "guardados";
  const mostrarConsulta = !esGuardados;
  const indicadores = informe?.indicadores;
  const detalleFilas = informe?.detalle.filas ?? [];
  const totalDetalle = informe?.detalle.total ?? detalleFilas.length;
  const totalPaginas = Math.max(1, Math.ceil(totalDetalle / 25));
  const referencia = informe?.hora_calculo ?? null;
  const seleccionarCategoria = (nueva: string | null) => {
    setCategoria(nueva);
    setPagina(1);
    void consultar(1, nueva);
  };

  const columnas = modo === "kpis" ? COLUMNAS_KPIS : COLUMNAS_EJECUTIVO;
  const filasTabla = (detalleFilas as FilaInforme[]).map((fila) =>
    modo === "kpis"
      ? [
          fila.folio,
          fila.economico,
          fila.cliente ?? "—",
          fila.tramo_numero != null ? String(fila.tramo_numero) : "—",
          CATEGORIAS.find((c) => c.id === fila.categoria)?.etiquetaFila ?? fila.estado ?? "—",
        ]
      : [
          fila.folio,
          fila.economico,
          fila.tramo_numero != null ? String(fila.tramo_numero) : "—",
          fila.ruta ?? [fila.origen, fila.destino].filter(Boolean).join(" → "),
          horaCorta(fila.salida_patio),
          horaCorta(fila.cita_carga),
          horaCorta(fila.salida_carga),
          horaCorta(fila.descarga_programada),
          textoGps(fila, referencia),
        ],
  );

  return (
    <div className="flex min-w-0 flex-col gap-5">
      {sinPermiso ? (
        <Aviso tono="info" titulo="Sin permiso">
          No tienes permiso para esta acción.{" "}
          <EnlaceBoton variante="enlace" to={esCliente ? "/mis-viajes" : "/inicio"}>
            {esCliente ? "Volver a Mis viajes" : "Volver a Inicio"}
          </EnlaceBoton>
        </Aviso>
      ) : null}
      {soloLecturaEfectiva && !esCliente ? (
        <Aviso tono="info">
          No se pueden guardar cambios: la aplicación está en modo de solo lectura. Puedes
          consultar, pero no guardar, descargar ni retirar informes.
        </Aviso>
      ) : null}
      {fallo ? (
        <Aviso
          tono="error"
          acciones={
            <Boton variante="borde" onClick={() => void consultar()}>
              Reintentar
            </Boton>
          }
        >
          {fallo}
        </Aviso>
      ) : null}
      {conflictoCopia ? (
        <Aviso
          tono="info"
          acciones={
            <Boton variante="borde" cargando={guardando} onClick={() => void reemplazarCopia()}>
              Reemplazar la copia guardada
            </Boton>
          }
        >
          Ya tienes una copia guardada de este informe. Puedes reemplazarla con tu título actual,
          sin volver a escribirlo.
        </Aviso>
      ) : null}

      {mostrarConsulta ? (
        <Tarjeta
          tono="hoja"
          aria-label="Filtros del periodo"
          className="flex min-w-0 flex-col gap-4"
        >
          <h2 className="text-titulo-tarjeta">Periodo y filtros</h2>
          <p className="text-cuerpo-chico text-texto-2 wrap-anywhere">
            {modo === "kpis"
              ? "Se cuentan los viajes que cruzan el periodo, con todos sus tramos visibles."
              : "Se cuentan los tramos por su salida de patio dentro del periodo."}
          </p>
          <div className="grid min-w-0 grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-4">
            <Campo
              ref={primerFiltroRef}
              tipo="fecha"
              etiqueta="Desde"
              obligatorio
              value={desde}
              onChange={(e) => setDesde(e.currentTarget.value)}
            />
            <Campo
              tipo="fecha"
              etiqueta="Hasta"
              obligatorio
              value={hasta}
              onChange={(e) => setHasta(e.currentTarget.value)}
            />
            <Campo
              tipo="seleccion"
              etiqueta="Cliente"
              value={String(clienteId)}
              onChange={(e) =>
                setClienteId(e.currentTarget.value === "" ? "" : Number(e.currentTarget.value))
              }
            >
              <option value="">Todos los clientes</option>
              {clientes.map((cliente) => (
                <option key={cliente.id} value={cliente.id}>
                  {cliente.nombre}
                </option>
              ))}
            </Campo>
            <Campo
              tipo="seleccion"
              etiqueta="Estado del viaje"
              value={estadoFiltro}
              onChange={(e) => setEstadoFiltro(e.currentTarget.value)}
            >
              <option value="">Todos</option>
              <option value="planificado">Programado</option>
              <option value="en_curso">En curso</option>
              <option value="completado">Completado</option>
              <option value="cancelado">Cancelado</option>
            </Campo>
          </div>
          <div className="flex flex-wrap justify-end gap-3">
            <Boton
              variante="principal"
              disabled={cargando || !desde || !hasta}
              cargando={cargando}
              onClick={() => void consultar(1, categoria)}
            >
              Consultar
            </Boton>
          </div>
        </Tarjeta>
      ) : null}

      {mostrarConsulta ? (
        <div aria-busy={cargando || undefined} className="min-h-48 min-w-0">
          {cargando && !informe ? (
            <Esqueleto etiqueta="Cargando el informe del periodo" className="min-h-48" />
          ) : informe && indicadores ? (
            <div className="flex min-w-0 flex-col gap-5">
              <Tarjeta tono="hoja" aria-label="Indicadores" className="flex min-w-0 flex-col gap-3">
                <h2 className="text-titulo-tarjeta">Indicadores</h2>
                <fieldset className="flex min-w-0 flex-wrap gap-2">
                  <legend className="sr-only">Filtrar por indicador</legend>
                  <Boton
                    variante={categoria === null ? "principal" : "borde"}
                    aria-pressed={categoria === null}
                    onClick={() => seleccionarCategoria(null)}
                  >
                    Total ({indicadores.total_tramos})
                  </Boton>
                  {CATEGORIAS.map(({ id, etiqueta }) => (
                    <Boton
                      key={id}
                      variante={categoria === id ? "principal" : "borde"}
                      aria-pressed={categoria === id}
                      onClick={() => seleccionarCategoria(id)}
                    >
                      {etiqueta} ({indicadores[id as keyof typeof indicadores]})
                    </Boton>
                  ))}
                </fieldset>
                <ul className="flex min-w-0 flex-col gap-1" aria-label="Gráfica de cumplimiento">
                  {CATEGORIAS.map(({ id, etiqueta, claseBarra }) => {
                    const valor = indicadores[id as keyof typeof indicadores];
                    const porcentaje =
                      indicadores.total_tramos > 0
                        ? Math.round((valor / indicadores.total_tramos) * 100)
                        : 0;
                    return (
                      <li key={id} className="flex min-w-0 items-center gap-3 text-cuerpo-chico">
                        <span className="w-28 shrink-0">{etiqueta}</span>
                        <span className="h-3 min-w-0 flex-1 overflow-hidden rounded-chip bg-control">
                          <span
                            className={cn("block h-full", claseBarra)}
                            style={{ width: `${porcentaje}%` }}
                          />
                        </span>
                        <span className="tabular-nums">
                          {valor} ({porcentaje} %)
                        </span>
                      </li>
                    );
                  })}
                </ul>
                <p className="text-cuerpo-chico text-texto-2 wrap-anywhere">
                  Incidencias: {indicadores.total_incidencias}.{" "}
                  {(informe.tipos_incidencia ?? [])
                    .map((t) => `${t.tipo}: ${t.cantidad}`)
                    .join(" · ")}
                </p>
                {referencia ? (
                  <p className="text-cuerpo-chico text-texto-2">
                    Referencia de cálculo: {formatearFechaHora(referencia)}
                  </p>
                ) : null}
              </Tarjeta>

              {desactualizado ? (
                <Aviso tono="info">
                  Cambiaste los filtros. Consulta de nuevo para actualizar los resultados.
                </Aviso>
              ) : null}
              {categoria !== null ? (
                <Aviso tono="info">
                  Hay un indicador seleccionado: vuelve a «Total» para guardar o descargar el
                  conjunto completo.
                </Aviso>
              ) : null}

              <div className="flex flex-wrap items-end gap-3">
                <Campo
                  tipo="texto"
                  etiqueta="Título del informe"
                  ayuda={
                    !titulo.trim() && !soloLecturaEfectiva && !esCliente
                      ? "Escribe un título para guardar"
                      : undefined
                  }
                  disabled={soloLecturaEfectiva || esCliente}
                  value={titulo}
                  onChange={(e) => setTitulo(e.currentTarget.value)}
                />
                <Boton
                  variante="borde"
                  disabled={
                    soloLecturaEfectiva ||
                    esCliente ||
                    categoria !== null ||
                    desactualizado ||
                    typeof consultados?.clienteId !== "number" ||
                    !titulo.trim() ||
                    guardando
                  }
                  cargando={guardando}
                  onClick={() => void guardar()}
                >
                  Guardar informe
                </Boton>
                <Boton
                  variante="borde"
                  disabled={
                    soloLecturaEfectiva ||
                    categoria !== null ||
                    desactualizado ||
                    !informe?.version_consulta
                  }
                  onClick={() => void descargarActual("pdf")}
                >
                  Descargar PDF
                </Boton>
                {modo === "informes" && !esCliente ? (
                  <Boton
                    variante="borde"
                    disabled={
                      soloLecturaEfectiva ||
                      categoria !== null ||
                      desactualizado ||
                      !informe?.version_consulta
                    }
                    onClick={() => void descargarActual("csv")}
                  >
                    Descargar CSV
                  </Boton>
                ) : null}
              </div>
              {falloDescarga ? (
                <Aviso
                  tono="error"
                  acciones={
                    falloDescarga.conflicto ? (
                      <Boton
                        variante="borde"
                        onClick={() => {
                          setFalloDescarga(null);
                          void consultar(pagina, categoria);
                        }}
                      >
                        Volver a consultar
                      </Boton>
                    ) : undefined
                  }
                >
                  {falloDescarga.mensaje}
                </Aviso>
              ) : null}
              {copiaGuardada ? (
                <Aviso tono="exito">
                  Informe guardado en Informes.{" "}
                  <Boton variante="enlace" onClick={() => void verCopia(copiaGuardada)}>
                    Ver copia
                  </Boton>
                </Aviso>
              ) : null}

              <TablaDeInforme
                titulo={modo === "kpis" ? "Viajes del periodo" : "Detalle del informe ejecutivo"}
                columnas={columnas}
                filas={filasTabla}
                tarjetas
                vacio="No hay tramos para estos filtros."
              />
              {filasTabla.length === 0 ? (
                <div>
                  <Boton variante="borde" onClick={enfocarPrimerFiltro}>
                    Cambiar filtros
                  </Boton>
                </div>
              ) : null}
              <div className="flex flex-wrap items-center justify-between gap-3">
                <Boton
                  variante="borde"
                  disabled={pagina <= 1 || cargando}
                  onClick={() => {
                    setPagina(pagina - 1);
                    void consultar(pagina - 1, categoria);
                  }}
                >
                  Anterior
                </Boton>
                <span className="text-cuerpo-chico text-texto-2" aria-live="polite">
                  Página {informe.detalle?.pagina ?? pagina} de {totalPaginas}
                </span>
                <Boton
                  variante="borde"
                  disabled={pagina >= totalPaginas || cargando}
                  onClick={() => {
                    setPagina(pagina + 1);
                    void consultar(pagina + 1, categoria);
                  }}
                >
                  Siguiente
                </Boton>
              </div>
            </div>
          ) : !cargando ? (
            <Vacio
              accion={
                <Boton variante="borde" onClick={enfocarPrimerFiltro}>
                  Cambiar filtros
                </Boton>
              }
            >
              No hay tramos para estos filtros.
            </Vacio>
          ) : null}
        </div>
      ) : null}

      {modo === "guardados" || modo === "informes" ? (
        <Tarjeta
          tono="hoja"
          aria-label="Informes guardados"
          className="flex min-w-0 flex-col gap-4"
        >
          <h2
            ref={tituloGuardadosRef}
            tabIndex={-1}
            className="text-titulo-tarjeta outline-none focus-visible:foco"
          >
            Informes guardados
          </h2>
          {guardados.length === 0 ? (
            <Vacio
              accion={
                <EnlaceBoton variante="borde" to="/informes">
                  Volver
                </EnlaceBoton>
              }
            >
              No hay informes guardados.
            </Vacio>
          ) : (
            <>
              <TablaDeInforme
                titulo="Informes guardados"
                apiladaEnMovil
                columnas={[
                  { id: "titulo", etiqueta: "Título" },
                  { id: "cliente", etiqueta: "Cliente" },
                  { id: "periodo", etiqueta: "Periodo" },
                  { id: "total", etiqueta: "Tramos", derecha: true },
                  { id: "acciones", etiqueta: "Acciones" },
                ]}
                filas={guardados.map((copia) => [
                  copia.titulo,
                  copia.cliente ?? "—",
                  periodoTexto(copia.desde, copia.hasta),
                  String(copia.totales?.total_tramos ?? "—"),
                  <span key="acciones" className="flex flex-wrap gap-2">
                    <Boton variante="borde" onClick={() => void verCopia(copia)}>
                      Ver copia
                    </Boton>
                    <Boton
                      variante="borde"
                      disabled={soloLecturaEfectiva}
                      onClick={() => void descargarCopia(copia, "pdf")}
                    >
                      PDF
                    </Boton>
                    {!esCliente ? (
                      <Boton
                        variante="borde"
                        disabled={soloLecturaEfectiva}
                        onClick={() => void descargarCopia(copia, "csv")}
                      >
                        CSV
                      </Boton>
                    ) : null}
                    {!esCliente && copia.puede_retirar ? (
                      <Boton
                        variante="destructivo"
                        disabled={soloLecturaEfectiva}
                        onClick={(evento) => {
                          botonRetirarRef.current = evento.currentTarget;
                          setRetirarId(copia);
                        }}
                      >
                        Retirar
                      </Boton>
                    ) : null}
                  </span>,
                ])}
              />
              <div className="flex flex-wrap items-center justify-between gap-3">
                <Boton
                  variante="borde"
                  disabled={paginaGuardados <= 1}
                  onClick={() => {
                    setPaginaGuardados(paginaGuardados - 1);
                    void cargarGuardados(paginaGuardados - 1);
                  }}
                >
                  Anterior
                </Boton>
                <span className="text-cuerpo-chico text-texto-2" aria-live="polite">
                  Página {paginaGuardados} de {Math.max(1, Math.ceil(totalGuardados / 25))}
                </span>
                <Boton
                  variante="borde"
                  disabled={paginaGuardados * 25 >= totalGuardados}
                  onClick={() => {
                    setPaginaGuardados(paginaGuardados + 1);
                    void cargarGuardados(paginaGuardados + 1);
                  }}
                >
                  Siguiente
                </Boton>
              </div>
            </>
          )}
        </Tarjeta>
      ) : null}

      {detalle ? (
        <Tarjeta
          tono="hoja"
          aria-label="Detalle de la copia"
          className="flex min-w-0 flex-col gap-3"
        >
          <h2 className="text-titulo-tarjeta wrap-anywhere">{detalle.titulo}</h2>
          {!detalle.detalle_disponible || !detalle.detalle ? (
            <Vacio>Detalle histórico no disponible.</Vacio>
          ) : (
            <TablaDeInforme
              titulo="Detalle de la copia guardada"
              tarjetas
              columnas={COLUMNAS_EJECUTIVO}
              filas={detalle.detalle.filas.map((fila) => [
                fila.folio,
                fila.economico,
                fila.tramo_numero != null ? String(fila.tramo_numero) : "—",
                fila.ruta ?? [fila.origen, fila.destino].filter(Boolean).join(" → "),
                horaCorta(fila.salida_patio),
                horaCorta(fila.cita_carga),
                horaCorta(fila.salida_carga),
                horaCorta(fila.descarga_programada),
                textoGps(fila, detalle.creado_en ?? null),
              ])}
              vacio="Esta copia no trae filas de detalle."
            />
          )}
        </Tarjeta>
      ) : null}

      <Dialogo
        titulo="Retirar informe"
        abierto={retirarId !== null}
        alCambiar={(abierto) => {
          if (!abierto) setRetirarId(null);
        }}
        focoInicial={cancelarRetiroRef}
        devolverFoco={botonRetirarRef}
      >
        {retirarId ? (
          <div className="flex min-w-0 flex-col gap-4">
            <p className="text-cuerpo wrap-anywhere">
              Se retirará «{retirarId.titulo}» ({periodoTexto(retirarId.desde, retirarId.hasta)}).
              Dejará de aparecer en Informes.
            </p>
            <div className="flex flex-wrap justify-end gap-3">
              <Boton ref={cancelarRetiroRef} variante="borde" onClick={() => setRetirarId(null)}>
                Cancelar
              </Boton>
              <Boton
                variante="destructivo"
                cargando={guardando}
                disabled={soloLecturaEfectiva}
                onClick={() => void confirmarRetiro()}
              >
                Retirar informe
              </Boton>
            </div>
          </div>
        ) : null}
      </Dialogo>
    </div>
  );
}
