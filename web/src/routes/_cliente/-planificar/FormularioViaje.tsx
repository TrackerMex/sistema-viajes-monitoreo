// R50–R63: formulario de Planificar viaje (crear, duplicar, agregar tramo y
// corregir), con validación en vivo, resumen, empalmes y envío idempotente.
import { useForm, useStore } from "@tanstack/react-form";
import { useQuery, useQueryClient } from "@tanstack/react-query";
import { useBlocker } from "@tanstack/react-router";
import { Plus } from "lucide-react";
import {
  useContext,
  useEffect,
  useMemo,
  useRef,
  useState,
  type FormEvent,
  type RefObject,
} from "react";

import { entreComillas } from "../../../lib/api/portal";
import { ErrorDeApi, type ClienteApi } from "../../../lib/auth/api";
import { SalidaDeSesion } from "../../../lib/auth/salida";
import { consultaDeSesion } from "../../../lib/auth/sesion";
import { aRfc3339, diferenciaDias, esFechaValida } from "../../../lib/dominio/fechas";
import {
  CAMPOS_DE_HORARIO,
  esquemaProgramacion,
  tramoVacio,
  validarProgramacion,
  type DatosDeProgramacion,
  type HorarioCapturado,
  type OpcionesDeValidacion,
} from "../../../lib/dominio/programacion";
import { Aviso } from "../../../lib/ui/Aviso";
import { Boton } from "../../../lib/ui/Boton";
import { Dialogo } from "../../../lib/ui/Dialogo";
import { EnlaceBoton } from "../../../lib/ui/EnlaceBoton";
import { Tarjeta } from "../../../lib/ui/Tarjeta";
import { useConfirmacion } from "../../../lib/ui/Toast";
import {
  buscarRutasFrecuentes,
  consultarEmpalmes,
  listarOperadores,
  listarUnidades,
  ocultarRuta,
  type RutaFrecuente,
} from "./apiPlanificar";
import { claveDelFormulario, type ModoPlanificar } from "./busqueda";
import {
  datosDelViaje,
  describirChoques,
  moverFechasPropuestas,
  refrescarCaptura,
  tramosOrdenados,
} from "./captura";
import { DatosGenerales } from "./DatosGenerales";
import {
  cuerpoCorregir,
  cuerpoCrear,
  matrizDeCorreccion,
  tramoAPayload,
  type ViajeDetalle,
} from "./envio";
import { BuscadorRutaFrecuente } from "./BuscadorRutaFrecuente";
import { ListaValidaciones, ResumenViaje, type EstadoDisponibilidad } from "./ResumenViaje";
import { TarjetaTramo, type CampoDeTramo } from "./TarjetaTramo";

export interface TerminoDeEnvio {
  viajeId: number;
  folio: string;
  accion: "creado" | "tramo_agregado" | "corregido";
}

interface Props {
  api: ClienteApi;
  clientes: Array<{ id: number; nombre: string }>;
  hoy: string;
  modo: ModoPlanificar;
  escrituraHabilitada: boolean;
  viajePrecargado?: ViajeDetalle | null;
  alTerminar: (termino: TerminoDeEnvio) => void;
  /** Vuelve a pedir el viaje; resuelve con el error si la recarga falla. */
  alRecargarViaje?: () => Promise<Error | null>;
  alResponderSoloLectura?: () => void;
  /** El usuario dejó de ser editor: el formulario se quita, y antes pregunta. */
  permisoPerdido?: boolean;
  /** Sin permiso, ya no hay nada capturado o la persona aceptó perderlo. */
  alQuitar?: () => void;
}

interface PropsInternas extends Props {
  referenciaSalida?: {
    sucio: { current: boolean };
    permitir: { current: boolean };
  };
}

const TEXTO_SOLO_LECTURA =
  "No se pueden guardar cambios: la aplicación está en modo de solo lectura.";

const TEXTO_SOLO_CONSULTA =
  "Tu usuario solo puede consultar viajes. Pide a un usuario editor de tu empresa que programe el viaje. Lo que capturaste sigue aquí.";

const TEXTO_SIN_CAMBIOS =
  "No hay cambios que guardar: el viaje ya está como lo ves aquí. Corrige algo y vuelve a guardar.";

const TEXTO_SIN_CONEXION = "No se envió el viaje. Revisa tu conexión y vuelve a intentarlo.";

// Un envío sin respuesta tiene el mismo tope que los catálogos del portal:
// vencido, el resultado es incierto y se reintenta con la misma clave.
const TOPE_DEL_ENVIO_MS = 20_000;

async function conTope<T>(enviar: (signal: AbortSignal) => Promise<T>): Promise<T> {
  const controlador = new AbortController();
  let temporizador: ReturnType<typeof setTimeout> | undefined;
  const vencido = new Promise<never>((_, rechazar) => {
    temporizador = setTimeout(() => {
      controlador.abort();
      rechazar(new ErrorDeApi(0, "sin_conexion", "La API no respondió a tiempo."));
    }, TOPE_DEL_ENVIO_MS);
  });
  try {
    return await Promise.race([enviar(controlador.signal), vencido]);
  } finally {
    clearTimeout(temporizador);
  }
}

const versionDe = (viaje: ViajeDetalle) => `${viaje.id}:${viaje.version ?? ""}`;

/** Identifica cada tramo guardado aunque cambie de posición. */
const clavesDelViaje = (viaje: ViajeDetalle) => tramosOrdenados(viaje).map(({ id }) => `t${id}`);

interface AvisoDeEnvio {
  mensaje: string;
  /** Sin tono es un error. */
  tono?: "info";
  accion?: "reintentar" | "recargar" | "mis-viajes";
}

function instanteDe(horario: HorarioCapturado): string | null {
  return aRfc3339(horario.fecha, horario.hora);
}

export function FormularioViajeInterno(props: PropsInternas) {
  const { api, clientes, hoy, modo, escrituraHabilitada } = props;
  // El viaje con el que se está capturando. Solo cambia junto con los valores
  // del formulario (ver «Otra versión del viaje»), para que los dos digan lo mismo.
  const [viaje, setViaje] = useState(props.viajePrecargado ?? null);
  const anunciar = useConfirmacion();
  const queryClient = useQueryClient();

  const [valoresIniciales] = useState<DatosDeProgramacion>(() =>
    viaje && modo !== "crear"
      ? datosDelViaje(modo, viaje, hoy)
      : {
          cliente_id: clientes[0]?.id ?? "",
          folio: "",
          fecha_inicio: hoy,
          unidad_id: "",
          operador_id: "",
          tramos: [tramoVacio(hoy)],
        },
  );
  // Una clave por tramo: los errores, los campos tocados y las fechas cambiadas
  // a mano siguen a su tramo aunque se quite uno anterior.
  const [claves, setClaves] = useState<string[]>(() => [
    ...(viaje && modo !== "crear" ? clavesDelViaje(viaje) : []),
    ...(modo === "crear" || modo === "agregar-tramo" ? ["nuevo"] : []),
  ]);
  const claveDe = (indice: number) => claves[indice] ?? `sin-clave-${indice}`;
  const tramosAgregadosRef = useRef(0);

  const inicialesRef = useRef(valoresIniciales);
  const [tocados, setTocados] = useState<ReadonlySet<string>>(new Set());
  const [intento, setIntento] = useState(false);
  const [enviando, setEnviando] = useState(false);
  const [recargando, setRecargando] = useState(false);
  const [erroresServidor, setErroresServidor] = useState<Record<string, string>>({});
  const [avisoEnvio, setAvisoEnvio] = useState<AvisoDeEnvio | null>(null);
  const [avisoRecarga, setAvisoRecarga] = useState<string | null>(null);
  const [perdidos, setPerdidos] = useState<string[]>([]);
  const [choques, setChoques] = useState<ReadonlySet<string>>(new Set());
  const [avisoErrores, setAvisoErrores] = useState<string | null>(null);
  const [empalmeDelEnvio, setEmpalmeDelEnvio] = useState<{
    campo: "unidad_id" | "operador_id";
    mensaje: string;
    parametros: string | null;
  } | null>(null);
  const claveRef = useRef<{ huella: string; clave: string } | null>(null);
  const permitirPropioRef = useRef(false);
  const permitirSalirRef = props.referenciaSalida?.permitir ?? permitirPropioRef;
  const sucioExternoRef = props.referenciaSalida?.sucio;

  // Los tramos precargados se ordenan igual que en `datosDesdeViaje`, para que
  // índices, matrices e instantes guardados coincidan con los del formulario.
  const tramosDelViaje = useMemo(() => tramosOrdenados(viaje), [viaje]);
  // El número que se muestra es el `tramo_numero` real (hallazgo L): tras
  // borrar un tramo en monitoreo quedan huecos (1, 3, 4) y la posición no
  // sirve. En crear/duplicar se enumera desde 1, como al programar.
  const numerosVisibles = useMemo<readonly number[] | undefined>(() => {
    if (modo !== "corregir" && modo !== "agregar-tramo") return undefined;
    const reales = tramosDelViaje.map((tramo) => tramo.tramo_numero);
    if (modo === "agregar-tramo") {
      reales.push(reales.reduce((maximo, numero) => Math.max(maximo, numero), 0) + 1);
    }
    return reales;
  }, [modo, tramosDelViaje]);
  const indiceNuevo = modo === "agregar-tramo" && viaje ? tramosDelViaje.length : -1;
  const matrices = useMemo(
    () => tramosDelViaje.map((tramo) => matrizDeCorreccion(tramo, hoy)),
    [tramosDelViaje, hoy],
  );
  const indicesEditables = useMemo(
    () =>
      modo === "corregir"
        ? matrices.flatMap((matriz, i) => (matriz.editable ? [i] : []))
        : modo === "agregar-tramo"
          ? [indiceNuevo]
          : undefined,
    [modo, matrices, indiceNuevo],
  );
  const folioEditable =
    modo !== "agregar-tramo" &&
    (modo !== "corregir" || matrices.every((matriz) => matriz.editable));

  // La única validación (hallazgos 1/3/5/6): esquema, errores visibles, envío
  // y «Reintentar» comparten estas mismas opciones y su resultado.
  const opcionesValidacion = useMemo<OpcionesDeValidacion>(() => {
    const instantesOriginales = tramosDelViaje.map((tramo) => ({
      salida_patio: tramo.salida_patio ?? null,
      cita_carga: tramo.cita_carga ?? null,
      salida_carga: tramo.salida_carga ?? null,
      descarga: tramo.descarga_programada ?? null,
      regreso_origen: tramo.regreso_origen_programado ?? null,
    }));
    if (modo === "agregar-tramo") {
      const anterior = tramosDelViaje
        .map((tramo, i) => ({ i, estado: tramo.estado }))
        .filter(({ i, estado }) => i < indiceNuevo && estado !== "cancelado")
        .at(-1);
      return {
        indices: [indiceNuevo],
        vecinos: anterior ? [anterior.i] : [],
        camposGenerales: [],
        instantesOriginales,
      };
    }
    if (modo === "corregir") {
      return {
        indices: indicesEditables ?? [],
        vecinos: tramosDelViaje.flatMap((tramo, i) =>
          !matrices[i]?.editable && tramo.estado !== "cancelado" ? [i] : [],
        ),
        camposGenerales: folioEditable ? ["folio"] : [],
        instantesOriginales,
      };
    }
    return {};
  }, [modo, tramosDelViaje, matrices, indicesEditables, folioEditable, indiceNuevo]);

  const esquema = useMemo(
    () => esquemaProgramacion(hoy, opcionesValidacion),
    [hoy, opcionesValidacion],
  );

  const procesarRef = useRef<(datos: DatosDeProgramacion) => Promise<boolean>>(async () => false);

  const form = useForm({
    defaultValues: valoresIniciales,
    validators: { onChange: esquema, onBlur: esquema, onSubmit: esquema },
    onSubmit: async ({ value }) => {
      await procesarRef.current(value);
    },
  });

  const instantanea = useStore(form.store, (estado) => ({
    valores: estado.values,
    errores: estado.errors,
  }));
  const valores = instantanea.valores;

  const clienteId = Number(valores.cliente_id) || 0;
  const catalogosActivos = (modo === "crear" || modo === "duplicar") && clienteId > 0;
  const unidadesConsulta = useQuery({
    queryKey: ["planificar", "unidades", clienteId],
    enabled: catalogosActivos,
    queryFn: async ({ signal }) => (await listarUnidades(api, clienteId, signal)).unidades,
    retry: 1,
  });
  const operadoresConsulta = useQuery({
    queryKey: ["planificar", "operadores", clienteId],
    enabled: catalogosActivos,
    queryFn: async ({ signal }) => (await listarOperadores(api, clienteId, signal)).operadores,
    retry: 1,
  });
  const unidades = unidadesConsulta.data ?? [];
  const operadores = operadoresConsulta.data ?? [];
  const fallaronUnidades = unidadesConsulta.isError && unidades.length === 0;
  const fallaronOperadores = operadoresConsulta.isError && operadores.length === 0;

  // Al duplicar, el operador se resuelve desde la unidad precargada (R61).
  const operadorResueltoRef = useRef(false);
  useEffect(() => {
    if (operadorResueltoRef.current || modo !== "duplicar") return;
    if (valores.operador_id !== "" && valores.operador_id !== null) return;
    const unidad = unidades.find((u) => String(u.id) === String(valores.unidad_id));
    const porUnidad = unidad?.operador_id ?? null;
    const porNombre = operadores.find((o) => o.nombre === viaje?.operador)?.id ?? null;
    const resuelto = porUnidad ?? porNombre;
    if (resuelto) {
      operadorResueltoRef.current = true;
      // Lo completa la pantalla, no la persona: no cuenta como cambio sin enviar.
      inicialesRef.current = { ...inicialesRef.current, operador_id: resuelto };
      fijar("operador_id", resuelto);
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [modo, unidades, operadores, valores.unidad_id, valores.operador_id]);

  // ---- Empalmes en vivo (R56): 400 ms tras el último cambio; la clave de la
  // consulta lleva los parámetros, así que gana la última captura.
  const parametrosEmpalme = useMemo(() => {
    const indices =
      modo === "agregar-tramo"
        ? [indiceNuevo]
        : modo === "corregir"
          ? (indicesEditables ?? [])
          : valores.tramos.map((_, i) => i);
    const unidad =
      modo === "crear" || modo === "duplicar" ? Number(valores.unidad_id) : (viaje?.unidad_id ?? 0);
    const operador =
      modo === "crear" || modo === "duplicar"
        ? Number(valores.operador_id) || undefined
        : undefined;
    if (!unidad || indices.length === 0) return null;
    const inicios: string[] = [];
    const fines: string[] = [];
    for (const indice of indices) {
      const tramo = valores.tramos[indice];
      if (!tramo) return null;
      const salida = instanteDe(tramo.salida_patio);
      const cita = instanteDe(tramo.cita_carga);
      const salidaCarga = instanteDe(tramo.salida_carga);
      const descarga = instanteDe(tramo.descarga);
      if (!salida || !cita || !salidaCarga || !descarga) return null;
      inicios.push(salida);
      fines.push(descarga);
      if (tramo.requiere_regreso_origen) {
        const regreso = instanteDe(tramo.regreso_origen);
        if (regreso) fines.push(regreso);
      }
    }
    inicios.sort();
    fines.sort();
    return {
      unidad,
      operador,
      inicio: inicios[0]!,
      fin: fines.at(-1)!,
      excluirViaje: modo === "duplicar" ? undefined : viaje?.id,
      clave: "",
    };
  }, [valores, modo, viaje, indiceNuevo, indicesEditables]);

  const claveParametros = parametrosEmpalme ? JSON.stringify(parametrosEmpalme) : null;
  const [parametrosConfirmados, setParametrosConfirmados] =
    useState<typeof parametrosEmpalme>(null);
  useEffect(() => {
    if (claveParametros === null) {
      setParametrosConfirmados(null);
      return;
    }
    const temporizador = setTimeout(() => {
      setParametrosConfirmados(parametrosEmpalme);
    }, 400);
    return () => clearTimeout(temporizador);
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [claveParametros]);

  const empalmesConsulta = useQuery({
    queryKey: [
      "planificar",
      "empalmes",
      claveParametros && parametrosConfirmados ? JSON.stringify(parametrosConfirmados) : "",
    ],
    enabled: parametrosConfirmados !== null,
    retry: 1,
    queryFn: async ({ signal }) => {
      const parametros = parametrosConfirmados!;
      return (
        await consultarEmpalmes(
          api,
          {
            unidad: parametros.unidad,
            operador: parametros.operador,
            inicio: parametros.inicio,
            fin: parametros.fin,
            excluirViaje: parametros.excluirViaje,
          },
          signal,
        )
      ).empalmes;
    },
  });

  // REV-G/7 y REV-J/10: mientras la captura no coincida con lo consultado se
  // muestra «Comprobando…» (nunca el resultado anterior), y sin datos se dice
  // qué falta en vez de afirmar disponibilidad.
  const textoFaltaParaEmpalmes = ((): string => {
    const faltan: string[] = [];
    if ((modo === "crear" || modo === "duplicar") && !Number(valores.unidad_id))
      faltan.push("la unidad");
    if ((modo === "crear" || modo === "duplicar") && !Number(valores.operador_id))
      faltan.push("el operador");
    const indicesDeHorarios =
      modo === "agregar-tramo"
        ? [indiceNuevo]
        : modo === "corregir"
          ? (indicesEditables ?? [])
          : valores.tramos.map((_, i) => i);
    const horariosIncompletos = indicesDeHorarios.some((indice) => {
      const tramo = valores.tramos[indice];
      return !tramo || CAMPOS_DE_HORARIO.some((campo) => !instanteDe(tramo[campo]));
    });
    if (horariosIncompletos) faltan.push("los horarios completos");
    const lista =
      faltan.length <= 1
        ? (faltan[0] ?? "")
        : `${faltan.slice(0, -1).join(", ")} y ${faltan.at(-1)}`;
    return `Falta ${lista} para comprobar la disponibilidad.`;
  })();

  const claveConfirmada = parametrosConfirmados ? JSON.stringify(parametrosConfirmados) : null;
  // El empalme que respondió el envío vale para esa unidad, ese operador y esos
  // horarios: si algo de eso cambia, deja de mostrarse (R58).
  const empalmeVigente =
    empalmeDelEnvio && empalmeDelEnvio.parametros === claveParametros ? empalmeDelEnvio : null;
  const disponibilidad: EstadoDisponibilidad = empalmeVigente
    ? { estado: "comprobando" }
    : parametrosEmpalme === null
      ? { estado: "sin_datos", falta: textoFaltaParaEmpalmes }
      : claveConfirmada !== claveParametros || empalmesConsulta.isFetching
        ? { estado: "comprobando" }
        : empalmesConsulta.isError
          ? { estado: "error" }
          : empalmesConsulta.data === undefined
            ? { estado: "comprobando" }
            : empalmesConsulta.data.length > 0
              ? { estado: "empalme", empalme: empalmesConsulta.data[0]! }
              : { estado: "disponible" };

  // ---- Errores visibles: del servidor, o de la única validación al salir del campo.
  const erroresPuros = useMemo(
    () => validarProgramacion(valores, hoy, opcionesValidacion),
    [valores, hoy, opcionesValidacion],
  );

  function errorVisible(clave: string, campo: string, tramo?: number): string | undefined {
    if (erroresServidor[clave]) return erroresServidor[clave];
    if (empalmeVigente?.campo === clave) return empalmeVigente.mensaje;
    const visible = intento || tocados.has(clave);
    if (!visible) return undefined;
    const puro = erroresPuros.find(
      (error) => error.campo === campo && (tramo === undefined || error.tramo === tramo),
    );
    return puro?.mensaje;
  }

  function marcarTocado(clave: string) {
    setTocados((previos) => {
      if (previos.has(clave)) return previos;
      const siguientes = new Set(previos);
      siguientes.add(clave);
      return siguientes;
    });
  }

  /** El error del servidor de un campo se quita solo cuando su valor cambia. */
  function quitarErrorServidor(clave: string) {
    setErroresServidor((previos) => {
      if (!(clave in previos)) return previos;
      const siguientes = { ...previos };
      delete siguientes[clave];
      return siguientes;
    });
  }

  // ---- Fijadores con propuestas de fecha (R53) y desplazamiento (R61).
  function fijar(campo: string, valor: unknown) {
    (form.setFieldValue as (f: string, v: unknown) => void)(campo, valor);
  }

  // R53: la última fecha de inicio válida, de la que parten las propuestas, y
  // las fechas que la persona cambió a mano, que no se mueven con ella.
  const inicioDeHorariosRef = useRef(valoresIniciales.fecha_inicio);
  const fechasAManoRef = useRef<Set<string>>(new Set());

  const alCambiarFechaInicio = (valor: string) => {
    quitarErrorServidor("fecha_inicio");
    fijar("fecha_inicio", valor);
    // Al teclear el año pasan fechas como 0202-12-18: no mueven los horarios.
    if (!esFechaValida(valor) || valor < hoy) return;
    const previa = inicioDeHorariosRef.current;
    inicioDeHorariosRef.current = valor;
    const dias = esFechaValida(previa) ? diferenciaDias(previa, valor) : 0;
    if (dias !== 0)
      fijar(
        "tramos",
        moverFechasPropuestas(form.state.values.tramos, dias, (indice, campo) =>
          fechasAManoRef.current.has(`${claveDe(indice)}:${campo}`),
        ),
      );
    if (form.state.values.tramos[0]?.salida_patio.fecha === "")
      fijar("tramos[0].salida_patio.fecha", valor);
  };

  const alCambiarHorario = (
    indice: number,
    campo: CampoDeTramo,
    subcampo: "fecha" | "hora",
    valor: string,
  ) => {
    quitarErrorServidor(`${claveDe(indice)}:${campo}`);
    fijar(`tramos[${indice}].${campo}.${subcampo}`, valor);
    if (subcampo !== "fecha") return;
    const claveDeFecha = `${claveDe(indice)}:${campo}`;
    // Una fecha borrada vuelve a aceptar propuestas.
    if (valor === "") fechasAManoRef.current.delete(claveDeFecha);
    else fechasAManoRef.current.add(claveDeFecha);
    // Igual que en la fecha de inicio: un año a medio teclear no se propone.
    if (!esFechaValida(valor) || valor < hoy) return;
    const actuales = form.state.values;
    const tramo = actuales.tramos[indice];
    if (!tramo) return;
    const orden = ["salida_patio", "cita_carga", "salida_carga", "descarga"] as const;
    const posicion = (orden as readonly string[]).indexOf(campo);
    if (posicion >= 0 && posicion < orden.length - 1) {
      const siguiente = orden[posicion + 1]!;
      if (tramo[siguiente].fecha === "") fijar(`tramos[${indice}].${siguiente}.fecha`, valor);
    }
    if (campo === "descarga" && actuales.tramos[indice + 1]?.salida_patio.fecha === "")
      fijar(`tramos[${indice + 1}].salida_patio.fecha`, valor);
    if (campo === "salida_patio" && indice === 0 && actuales.fecha_inicio === "")
      alCambiarFechaInicio(valor);
  };

  const alCambiarRegreso = (indice: number, marcada: boolean) => {
    fijar(`tramos[${indice}].requiere_regreso_origen`, marcada);
    const tramo = form.state.values.tramos[indice];
    if (!tramo) return;
    if (!marcada) {
      fijar(`tramos[${indice}].regreso_origen`, { fecha: "", hora: "" });
      fechasAManoRef.current.delete(`${claveDe(indice)}:regreso_origen`);
    } else if (tramo.regreso_origen.fecha === "")
      fijar(`tramos[${indice}].regreso_origen.fecha`, tramo.descarga.fecha);
  };

  const alCambiarUnidad = (valor: string) => {
    quitarErrorServidor("unidad_id");
    fijar("unidad_id", valor === "" ? "" : Number(valor));
    const unidad = unidades.find((u) => String(u.id) === valor);
    if (!unidad) return;
    quitarErrorServidor("operador_id");
    fijar("operador_id", unidad.operador_id ?? "");
  };

  const alAgregarTramo = () => {
    const actuales = form.state.values;
    if (actuales.tramos.length >= 20) return;
    const fecha = actuales.tramos.at(-1)?.descarga.fecha || actuales.fecha_inicio || hoy;
    fijar("tramos", [...actuales.tramos, tramoVacio(fecha)]);
    tramosAgregadosRef.current += 1;
    const clave = `agregado-${tramosAgregadosRef.current}`;
    setClaves((previas) => [...previas, clave]);
  };

  // R63: al quitar un tramo, el foco va al anterior, o al que queda primero.
  const titulosRef = useRef(new Map<string, HTMLHeadingElement>());
  const tituloPorEnfocarRef = useRef<string | null>(null);
  useEffect(() => {
    if (tituloPorEnfocarRef.current === null) return;
    titulosRef.current.get(tituloPorEnfocarRef.current)?.focus();
    tituloPorEnfocarRef.current = null;
  }, [claves]);

  const alQuitarTramo = (indice: number) => {
    const actuales = form.state.values;
    if (actuales.tramos.length <= 1) return;
    fijar(
      "tramos",
      actuales.tramos.filter((_, i) => i !== indice),
    );
    tituloPorEnfocarRef.current = claveDe(indice === 0 ? 1 : indice - 1);
    const quitada = claveDe(indice);
    setClaves((previas) => previas.filter((clave) => clave !== quitada));
  };

  const alElegirRuta = (indice: number, ruta: RutaFrecuente) => {
    for (const campo of ["ruta", "origen", "lugar_carga", "destino", "instrucciones"])
      quitarErrorServidor(`${claveDe(indice)}:${campo}`);
    fijar(`tramos[${indice}].ruta`, ruta.ruta ?? "");
    fijar(`tramos[${indice}].origen`, ruta.origen ?? "");
    fijar(`tramos[${indice}].lugar_carga`, ruta.lugar_carga ?? "");
    fijar(`tramos[${indice}].destino`, ruta.destino ?? "");
    fijar(`tramos[${indice}].instrucciones`, ruta.instrucciones ?? "");
  };

  // ---- Envío (R57, R58, R61, R62).
  function clavePara(huella: string): string {
    if (claveRef.current && claveRef.current.huella === huella) return claveRef.current.clave;
    const clave = crypto.randomUUID();
    claveRef.current = { huella, clave };
    return clave;
  }

  /** El foco va al primer campo con error, en el orden del documento. */
  function enfocarPrimerCampoConError() {
    requestAnimationFrame(() => {
      document.querySelector<HTMLElement>('[aria-invalid="true"]:not(:disabled)')?.focus();
    });
  }

  const deCaptura = modo === "crear" || modo === "duplicar";

  /**
   * Lleva a la persona al campo que nombra la API (R58). Si ese campo no se
   * puede editar en este modo no recibe el foco: el mensaje va también arriba.
   */
  function llevarAlCampo(editable: boolean, mensaje: string) {
    if (editable) enfocarPrimerCampoConError();
    else setAvisoEnvio({ mensaje });
  }

  /** Portón único de envío (REV 1/3): con errores visibles no sale nada. */
  function bloquearPorErrores(total: number) {
    setIntento(true);
    setAvisoEnvio(null);
    setAvisoErrores(`Revisa el formulario: hay ${total} ${total === 1 ? "error" : "errores"}.`);
    enfocarPrimerCampoConError();
  }

  async function procesar(datos: DatosDeProgramacion): Promise<boolean> {
    if (!escrituraHabilitada || enviando || recargando) return false;
    const errores = validarProgramacion(datos, hoy, opcionesValidacion);
    if (errores.length > 0) {
      bloquearPorErrores(errores.length);
      return false;
    }
    if ((modo === "agregar-tramo" || modo === "corregir") && !viaje?.version) {
      setAvisoEnvio({
        mensaje: "No se pudo cargar la versión del viaje. Vuelve a cargarlo.",
        accion: "recargar",
      });
      return false;
    }
    const correccion = modo === "corregir" ? cuerpoCorregir(datos, viaje!) : null;
    if (correccion && Object.keys(correccion).length === 0) {
      setAvisoEnvio({ tono: "info", mensaje: TEXTO_SIN_CAMBIOS });
      return false;
    }
    setEnviando(true);
    setAvisoEnvio(null);
    setAvisoRecarga(null);
    setPerdidos([]);
    setChoques(new Set());
    setEmpalmeDelEnvio(null);
    try {
      const version = viaje?.version ?? null;
      let viajeRespuesta: ViajeDetalle | undefined;
      if (modo === "agregar-tramo") {
        const cuerpo = tramoAPayload(datos.tramos[indiceNuevo]!);
        const clave = clavePara(
          JSON.stringify({ ruta: "agregar-tramo", id: viaje!.id, cuerpo, version }),
        );
        const { data } = await conTope((signal) =>
          api.POST("/api/v2/viajes/{id}/tramos", {
            params: {
              header: { "Idempotency-Key": clave, "If-Match": entreComillas(version!) },
              path: { id: viaje!.id },
            },
            body: cuerpo,
            signal,
          }),
        );
        viajeRespuesta = data?.viaje;
      } else if (correccion) {
        const cuerpo = correccion;
        const clave = clavePara(
          JSON.stringify({ ruta: "corregir", id: viaje!.id, cuerpo, version }),
        );
        const { data } = await conTope((signal) =>
          api.PATCH("/api/v2/viajes/{id}", {
            params: {
              header: { "Idempotency-Key": clave, "If-Match": entreComillas(version!) },
              path: { id: viaje!.id },
            },
            body: cuerpo,
            signal,
          }),
        );
        viajeRespuesta = data?.viaje;
      } else {
        const cuerpo = cuerpoCrear(datos);
        const clave = clavePara(JSON.stringify({ ruta: "crear", cuerpo }));
        const { data } = await conTope((signal) =>
          api.POST("/api/v2/viajes", {
            params: { header: { "Idempotency-Key": clave } },
            body: cuerpo,
            signal,
          }),
        );
        viajeRespuesta = data?.viaje;
      }
      const folio = viajeRespuesta?.folio ?? datos.folio.trim();
      const viajeId = viajeRespuesta?.id ?? viaje?.id ?? 0;
      permitirSalirRef.current = true;
      if (modo === "crear" || modo === "duplicar")
        anunciar?.(`Viaje ${folio} enviado a monitoreo · aparece en Mis viajes y en Despacho`);
      else if (modo === "agregar-tramo") anunciar?.(`Tramo agregado al viaje ${folio}`);
      else anunciar?.(`Cambios guardados en el viaje ${folio}`);
      await queryClient.invalidateQueries({
        predicate: (consulta) =>
          consulta.queryKey[0] === "viajes" ||
          consulta.queryKey[0] === "viaje" ||
          consulta.queryKey[0] === "planificar",
      });
      props.alTerminar({
        viajeId,
        folio,
        accion:
          modo === "agregar-tramo"
            ? "tramo_agregado"
            : modo === "corregir"
              ? "corregido"
              : "creado",
      });
      return true;
    } catch (error) {
      await tratarErrorDeEnvio(error);
      return false;
    } finally {
      setEnviando(false);
    }
  }
  procesarRef.current = procesar;

  /**
   * R50/R58: con un 403 el rol pudo cambiar con el formulario abierto. Se vuelve
   * a consultar la sesión para decir qué pasó, sin tocar la captura; el resto
   * del portal toma el rol nuevo al navegar.
   */
  async function avisarSinPermiso(mensaje: string) {
    const sesion = await conTope(() =>
      queryClient.fetchQuery({ ...consultaDeSesion(api), staleTime: 0 }),
    ).catch(() => null);
    const soloConsulta = sesion !== null && sesion.rol !== "cliente_editor";
    setAvisoEnvio({ mensaje: soloConsulta ? TEXTO_SOLO_CONSULTA : mensaje });
  }

  async function tratarErrorDeEnvio(error: unknown) {
    if (!(error instanceof ErrorDeApi)) {
      // No vino de la API (el cliente ya envuelve la red en ErrorDeApi):
      // es un error al preparar el envío en la propia web, no la conexión.
      setAvisoEnvio({
        mensaje: "No se pudo preparar el envío. Revisa los datos capturados e inténtalo de nuevo.",
      });
      return;
    }
    const { codigo, estado, message } = error;
    if (codigo === "solo_lectura") {
      props.alResponderSoloLectura?.();
      setAvisoEnvio({ mensaje: message || TEXTO_SOLO_LECTURA });
      return;
    }
    if (codigo === "empalme") {
      setEmpalmeDelEnvio({
        campo: /^el operador/i.test(message) ? "operador_id" : "unidad_id",
        mensaje: message,
        parametros: claveParametros,
      });
      llevarAlCampo(deCaptura, message);
      return;
    }
    if (codigo === "folio_repetido") {
      setErroresServidor((previos) => ({ ...previos, folio: message }));
      llevarAlCampo(folioEditable, message);
      return;
    }
    if (estado === 400 && codigo === "datos_invalidos") {
      const campoApi = /«([^»]+)»/.exec(message)?.[1];
      if (campoApi) {
        const campo = campoDesdeApi(campoApi);
        if (campo) {
          setErroresServidor((previos) => ({ ...previos, [campo.clave]: message }));
          llevarAlCampo(campo.editable, message);
          return;
        }
      }
      setAvisoEnvio({ mensaje: message });
      return;
    }
    if (
      codigo === "conflicto" ||
      codigo === "estado_no_permite" ||
      codigo === "sin_despacho" ||
      codigo === "fuera_de_ventana" ||
      estado === 404
    ) {
      setAvisoEnvio({ mensaje: message, accion: "recargar" });
      return;
    }
    if (estado === 403) {
      // Sin acceso a Tracker, el cliente de la API ya lleva a «Sin acceso».
      if (codigo === "sin_permiso") await avisarSinPermiso(message);
      else setAvisoEnvio({ mensaje: message });
      return;
    }
    setAvisoEnvio({ mensaje: TEXTO_SIN_CONEXION, accion: "reintentar" });
  }

  /**
   * Campo del contrato → clave de error visible en el formulario, y si se
   * puede editar en este modo. La API identifica cada tramo por su número en el
   * viaje en las tres escrituras (crear enumera 1..n al programar; corregir usa
   * `tramo_numero` también para errores de formato, ver
   * `routes/programacion.rs`); si ese número no está en el formulario, no hay
   * campo al que pegarlo y el mensaje va arriba.
   * En agregar-tramo el campo viene sin prefijo y es del tramo nuevo.
   */
  function campoDesdeApi(campoApi: string): { clave: string; editable: boolean } | null {
    const enTramo = (indice: number, campo: string) => ({
      clave: `${claveDe(indice)}:${campo}`,
      editable: indicesEditables?.includes(indice) ?? true,
    });
    const normalizar = (campo: string) =>
      campo === "descarga_programada"
        ? "descarga"
        : campo === "regreso_origen_programado" || campo === "requiere_regreso_origen"
          ? "regreso_origen"
          : campo;
    const deTramo = /^tramos\[(\d+)\]\.(\w+)$/.exec(campoApi);
    if (deTramo) {
      const numero = Number(deTramo[1]);
      const campo = normalizar(deTramo[2]!);
      const numeros =
        modo === "corregir"
          ? tramosDelViaje.map((tramo) => tramo.tramo_numero)
          : valores.tramos.map((_, i) => i + 1);
      const indice = numeros.indexOf(numero);
      return indice >= 0 ? enTramo(indice, campo) : null;
    }
    if (modo === "agregar-tramo") {
      const camposDelTramo = [
        "ruta",
        "origen",
        "lugar_carga",
        "destino",
        "instrucciones",
        "salida_patio",
        "cita_carga",
        "salida_carga",
        "descarga_programada",
        "regreso_origen_programado",
        "requiere_regreso_origen",
      ];
      if (camposDelTramo.includes(campoApi)) return enTramo(indiceNuevo, normalizar(campoApi));
    }
    if (campoApi === "folio") return { clave: campoApi, editable: folioEditable };
    if (["unidad_id", "operador_id", "cliente_id", "fecha_inicio"].includes(campoApi))
      return { clave: campoApi, editable: deCaptura };
    return null;
  }

  const intentarEnviar = async (evento: FormEvent) => {
    evento.preventDefault();
    if (!escrituraHabilitada || enviando) return;
    // El mismo resultado que ve la pantalla: si hay errores, no se envía nada.
    const errores = validarProgramacion(valores, hoy, opcionesValidacion);
    if (errores.length > 0) {
      bloquearPorErrores(errores.length);
      return;
    }
    setAvisoErrores(null);
    // R9: nadie guarda encima de un cambio ajeno sin haberlo visto. Si llegó por
    // detrás, su aviso está arriba y el botón, al final de un formulario alto.
    if (datosEnChoque.length > 0 && !choquesVistosRef.current) {
      avisosRef.current?.focus();
      return;
    }
    await form.handleSubmit();
  };

  // ---- Salir sin enviar (R60): el bloqueo vive en el envoltorio; aquí solo
  // se avisa si hay cambios sin enviar (y se permite salir tras el envío).
  const sucioPropioRef = useRef(false);
  const sucioRef = sucioExternoRef ?? sucioPropioRef;
  useEffect(() => {
    sucioRef.current = JSON.stringify(valores) !== JSON.stringify(inicialesRef.current);
  }, [valores, sucioRef]);

  // Con otro cambio, «No hay cambios que guardar» deja de ser verdad.
  useEffect(() => {
    setAvisoEnvio((previo) => (previo?.tono === "info" ? null : previo));
  }, [valores]);

  // ---- Lo que cambió en los dos lados se dice con su valor guardado (R9).
  // `choquesVistosRef`: la persona ya tuvo ese aviso enfrente.
  const avisosRef = useRef<HTMLDivElement>(null);
  const choquesVistosRef = useRef(true);
  const datosEnChoque = useMemo(
    () => (viaje ? describirChoques(choques, viaje, valores) : []),
    [choques, viaje, valores],
  );

  // ---- Otra versión del viaje (R58, R62). Llega con «Volver a cargar», por un
  // 503 o porque la consulta se refresca sola. Nunca reinicia el formulario:
  // toma lo nuevo donde la persona no cambió nada y conserva lo demás. La copia
  // de un viaje no depende de su versión y no cambia. Con un envío incierto se
  // espera: «Reintentar» tiene que repetir la misma petición.
  const envioPendiente = enviando || avisoEnvio?.accion === "reintentar";
  const viajeRecibido = props.viajePrecargado ?? null;
  const diaDeLaCapturaRef = useRef(hoy);
  useEffect(() => {
    if (modo !== "agregar-tramo" && modo !== "corregir") return;
    if (!viaje || !viajeRecibido || envioPendiente) return;
    if (versionDe(viajeRecibido) === versionDe(viaje) && diaDeLaCapturaRef.current === hoy) return;
    diaDeLaCapturaRef.current = hoy;
    const refrescada = refrescarCaptura({
      modo,
      hoy,
      anterior: viaje,
      nuevo: viajeRecibido,
      capturado: form.state.values,
    });
    inicialesRef.current = refrescada.iniciales;
    for (const [campo, valor] of Object.entries(refrescada.datos)) fijar(campo, valor);
    setViaje(viajeRecibido);
    setClaves((previas) => [
      ...clavesDelViaje(viajeRecibido),
      ...(modo === "agregar-tramo" ? previas.slice(-1) : []),
    ]);
    setPerdidos((previos) => [...previos, ...refrescada.perdidos]);
    if (refrescada.choques.length > 0) {
      setChoques((previos) => new Set([...previos, ...refrescada.choques]));
      choquesVistosRef.current = avisosRef.current?.contains(document.activeElement) ?? false;
    }
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [viajeRecibido, hoy, envioPendiente]);

  /** Al crear y al duplicar, lo que pudo cambiar son los catálogos (R58). */
  async function recargarCatalogos(): Promise<Error | null> {
    const [nuevasUnidades, nuevosOperadores] = await Promise.all([
      unidadesConsulta.refetch(),
      operadoresConsulta.refetch(),
    ]);
    const error = nuevasUnidades.error ?? nuevosOperadores.error;
    if (error) return error;
    const { unidad_id, operador_id } = form.state.values;
    // Lo elegido que ya no está en el catálogo se tiene que elegir otra vez.
    for (const [campo, elegido, opciones] of [
      ["unidad_id", unidad_id, nuevasUnidades.data],
      ["operador_id", operador_id, nuevosOperadores.data],
    ] as const)
      if (elegido && !opciones?.some(({ id }) => String(id) === String(elegido))) {
        fijar(campo, "");
        marcarTocado(campo);
      }
    return null;
  }

  async function volverACargar() {
    if (recargando) return;
    setRecargando(true);
    const error = deCaptura ? await recargarCatalogos() : await props.alRecargarViaje?.();
    setRecargando(false);
    if (!deCaptura && error instanceof ErrorDeApi && error.estado === 404) {
      // Volver a pedirlo no lo va a traer: no se ofrece reintentar.
      setAvisoEnvio({
        mensaje: `${error.message} Lo que capturaste ya no se puede guardar; sigue aquí por si quieres copiarlo.`,
        accion: "mis-viajes",
      });
      return;
    }
    if (error) {
      const causa = deCaptura
        ? "No se pudieron volver a cargar las unidades y los operadores."
        : "No se pudo volver a cargar el viaje.";
      setAvisoEnvio({
        mensaje: `${causa} Lo que capturaste sigue aquí: revisa tu conexión y vuelve a intentarlo.`,
        accion: "recargar",
      });
      return;
    }
    setErroresServidor({});
    setAvisoEnvio(null);
    setAvisoRecarga(
      `${deCaptura ? "Unidades y operadores actualizados" : "Viaje actualizado"}. Lo que capturaste sigue aquí: revísalo y vuelve a enviarlo.`,
    );
  }

  // R50: el rol pudo cambiar sin que fallara ningún envío. El aviso dice por qué
  // se pregunta y, si la persona sigue, ahí vuelve el foco: el enlace que eligió
  // ya no está en el riel.
  useEffect(() => {
    if (props.permisoPerdido) setAvisoEnvio({ mensaje: TEXTO_SOLO_CONSULTA });
  }, [props.permisoPerdido]);

  // R58: el aviso de un envío o de una recarga recibe el foco, y con él queda a
  // la vista: el botón de enviar está al final de un formulario alto.
  const botonEnviarRef = useRef<HTMLButtonElement>(null);
  useEffect(() => {
    if (avisoEnvio || avisoRecarga) avisosRef.current?.focus();
  }, [avisoEnvio, avisoRecarga]);

  const unidadTexto =
    unidades.find((u) => String(u.id) === String(valores.unidad_id))?.economico ??
    (viaje && String(viaje.unidad_id) === String(valores.unidad_id) ? (viaje.economico ?? "") : "");
  // El detalle no trae `operador_id` (contrato): en agregar/corregir se muestra
  // el nombre que trae el viaje; al duplicar se resuelve desde la unidad.
  const operadorTexto =
    operadores.find((o) => String(o.id) === String(valores.operador_id))?.nombre ??
    (valores.operador_id === "" || valores.operador_id === null ? (viaje?.operador ?? "") : "");

  const erroresGenerales = {
    cliente_id:
      modo === "agregar-tramo" || modo === "corregir"
        ? undefined
        : errorVisible("cliente_id", "cliente_id"),
    folio: errorVisible("folio", "folio"),
    fecha_inicio:
      modo === "agregar-tramo" || modo === "corregir"
        ? undefined
        : errorVisible("fecha_inicio", "fecha_inicio"),
    unidad_id:
      modo === "agregar-tramo" || modo === "corregir"
        ? errorVisible("unidad_id", "unidad_id")
        : errorVisible("unidad_id", "unidad_id"),
    operador_id: errorVisible("operador_id", "operador_id"),
  };
  // En corregir, el folio solo se valida si es editable.
  if (modo === "corregir" && !folioEditable) erroresGenerales.folio = erroresServidor.folio;

  const horariosInvalidos = erroresPuros.filter(
    (error) =>
      (CAMPOS_DE_HORARIO as readonly string[]).includes(error.campo) ||
      error.campo === "regreso_origen",
  );
  const tramoIncompleto = valores.tramos.findIndex((tramo, indice) => {
    if (modo === "agregar-tramo" && indice !== indiceNuevo) return false;
    if (modo === "corregir" && !(indicesEditables ?? []).includes(indice)) return false;
    return CAMPOS_DE_HORARIO.some((campo) => {
      const horario = tramo[campo];
      return !esFechaValida(horario.fecha) || horario.hora.trim() === "";
    });
  });
  const primerTramoFueraDeOrden = horariosInvalidos.find((error) => error.tramo)?.tramo;
  // R56: la primera salida es la del primer tramo que cuenta en el viaje.
  const primeraSalida =
    valores.tramos.find((_, indice) => deCaptura || tramosDelViaje[indice]?.estado !== "cancelado")
      ?.salida_patio.fecha ?? "";
  const salidaFueraDeInicio =
    esFechaValida(primeraSalida) &&
    esFechaValida(valores.fecha_inicio) &&
    primeraSalida !== valores.fecha_inicio
      ? { salida: primeraSalida, inicio: valores.fecha_inicio }
      : undefined;

  const textoBoton = modo === "corregir" ? "Guardar correcciones" : "Enviar a monitoreo";

  return (
    <div className="grid min-w-0 grid-cols-1 items-start gap-5 lg:grid-cols-3">
      <form
        className="min-w-0 lg:col-span-2"
        noValidate
        onSubmit={(evento) => void intentarEnviar(evento)}
      >
        <div className="flex min-w-0 flex-col gap-4">
          {modo === "duplicar" && viaje ? (
            <Aviso tono="info">
              Copia del viaje {viaje.folio}. Escribe el folio nuevo y revisa la fecha.
            </Aviso>
          ) : null}
          {avisoErrores ? <Aviso tono="error">{avisoErrores}</Aviso> : null}
          {avisoEnvio || avisoRecarga || perdidos.length > 0 || datosEnChoque.length > 0 ? (
            <div
              ref={avisosRef}
              tabIndex={-1}
              onFocus={() => {
                choquesVistosRef.current = true;
              }}
              className="flex min-w-0 flex-col gap-3 rounded-chip outline-none focus-visible:foco"
            >
              {avisoEnvio ? (
                <Aviso
                  tono={avisoEnvio.tono ?? "error"}
                  acciones={
                    avisoEnvio.accion === "mis-viajes" ? (
                      <EnlaceBoton variante="borde" to="/mis-viajes">
                        Ir a Mis viajes
                      </EnlaceBoton>
                    ) : avisoEnvio.accion === "recargar" ? (
                      <Boton
                        variante="borde"
                        cargando={recargando}
                        onClick={() => void volverACargar()}
                      >
                        Volver a cargar
                      </Boton>
                    ) : avisoEnvio.accion === "reintentar" ? (
                      <Boton
                        variante="borde"
                        onClick={() => {
                          // El aviso se quita al reenviar: el foco va al botón que espera.
                          botonEnviarRef.current?.focus();
                          void procesar(form.state.values);
                        }}
                      >
                        Reintentar
                      </Boton>
                    ) : undefined
                  }
                >
                  {avisoEnvio.mensaje}
                </Aviso>
              ) : null}
              {perdidos.length > 0 ? (
                <Aviso tono="error">
                  <p>El viaje cambió y esto ya no se puede corregir. No se enviará:</p>
                  <ul className="list-disc pl-5">
                    {perdidos.map((perdido) => (
                      <li key={perdido}>{perdido}</li>
                    ))}
                  </ul>
                </Aviso>
              ) : null}
              {datosEnChoque.length > 0 ? (
                <Aviso tono="error">
                  <p>
                    Alguien cambió los mismos datos que tú. Lo que capturaste sigue aquí; si lo
                    guardas, reemplaza estos valores nuevos:
                  </p>
                  <ul className="list-disc pl-5">
                    {datosEnChoque.map((dato) => (
                      <li key={dato}>{dato}</li>
                    ))}
                  </ul>
                </Aviso>
              ) : null}
              {avisoRecarga && perdidos.length === 0 && datosEnChoque.length === 0 ? (
                <Aviso tono="info">{avisoRecarga}</Aviso>
              ) : null}
            </div>
          ) : null}

          <Tarjeta tono="hoja" como="div" className="flex min-w-0 flex-col gap-6">
            <DatosGenerales
              mostrarCliente={
                clientes.length > 1 && modo !== "agregar-tramo" && modo !== "corregir"
              }
              clienteId={valores.cliente_id}
              folio={valores.folio}
              fechaInicio={valores.fecha_inicio}
              hoy={hoy}
              unidadId={valores.unidad_id}
              operadorId={valores.operador_id}
              unidades={unidades}
              operadores={operadores}
              cargandoCatalogos={unidadesConsulta.isPending || operadoresConsulta.isPending}
              fallaronUnidades={fallaronUnidades}
              fallaronOperadores={fallaronOperadores}
              alReintentarCatalogos={() => {
                if (fallaronUnidades) void unidadesConsulta.refetch();
                if (fallaronOperadores) void operadoresConsulta.refetch();
              }}
              deshabilitado={enviando}
              soloLectura={!deCaptura}
              folioEditable={folioEditable}
              errores={erroresGenerales}
              clientes={clientes}
              alCambiarCliente={(valor) => {
                for (const campo of ["cliente_id", "unidad_id", "operador_id"])
                  quitarErrorServidor(campo);
                fijar("cliente_id", valor === "" ? "" : Number(valor));
                fijar("unidad_id", "");
                fijar("operador_id", "");
              }}
              alCambiarFolio={(valor) => {
                quitarErrorServidor("folio");
                fijar("folio", valor);
              }}
              alCambiarFechaInicio={alCambiarFechaInicio}
              alCambiarUnidad={alCambiarUnidad}
              alCambiarOperador={(valor) => {
                quitarErrorServidor("operador_id");
                fijar("operador_id", valor === "" ? "" : Number(valor));
              }}
              alSalir={marcarTocado}
            />

            {valores.tramos.map((tramo, indice) => {
              const clave = claveDe(indice);
              const esNuevo = modo === "agregar-tramo" && indice === indiceNuevo;
              const matriz = modo === "corregir" ? matrices[indice] : undefined;
              const soloLecturaTramo =
                (modo === "agregar-tramo" && !esNuevo) ||
                (modo === "corregir" && !(matriz?.editable ?? true));
              const erroresDeTramo = Object.fromEntries(
                (
                  [
                    "ruta",
                    "origen",
                    "lugar_carga",
                    "destino",
                    "instrucciones",
                    "salida_patio",
                    "cita_carga",
                    "salida_carga",
                    "descarga",
                    "regreso_origen",
                  ] as CampoDeTramo[]
                ).map((campo) => [campo, errorVisible(`${clave}:${campo}`, campo, indice + 1)]),
              ) as Partial<Record<CampoDeTramo, string>>;
              const clienteRuta = Number(valores.cliente_id) || (viaje?.cliente_id ?? 0);
              return (
                <TarjetaTramo
                  key={clave}
                  numero={numerosVisibles?.[indice] ?? indice + 1}
                  tituloRef={(titulo) => {
                    if (titulo) titulosRef.current.set(clave, titulo);
                    else titulosRef.current.delete(clave);
                  }}
                  tramo={tramo}
                  deshabilitado={enviando}
                  soloLectura={soloLecturaTramo}
                  causa={modo === "corregir" ? (matriz?.texto ?? null) : null}
                  mostrarSolicitud={matriz?.causa === "otro_dia"}
                  puedeQuitar={
                    (modo === "crear" || modo === "duplicar") &&
                    valores.tramos.length > 1 &&
                    !soloLecturaTramo
                  }
                  errores={erroresDeTramo}
                  buscador={
                    soloLecturaTramo ? undefined : (
                      <BuscadorRutaFrecuente
                        etiqueta="Ruta frecuente"
                        clienteId={clienteRuta}
                        deshabilitado={enviando}
                        soloLectura={!escrituraHabilitada}
                        alBuscar={async (q, signal) =>
                          (await buscarRutasFrecuentes(api, clienteRuta, q, signal)).rutas
                        }
                        alElegir={(ruta) => alElegirRuta(indice, ruta)}
                        alOcultar={async (ruta) => {
                          await ocultarRuta(
                            api,
                            {
                              cliente_id: clienteRuta,
                              origen: ruta.origen ?? "",
                              lugar_carga: ruta.lugar_carga ?? "",
                              destino: ruta.destino ?? "",
                            },
                            crypto.randomUUID(),
                          );
                        }}
                      />
                    )
                  }
                  alCambiarTexto={(campo, valor) => {
                    quitarErrorServidor(`${clave}:${campo}`);
                    fijar(`tramos[${indice}].${campo}`, valor);
                  }}
                  alCambiarHorario={(campo, subcampo, valor) =>
                    alCambiarHorario(indice, campo, subcampo, valor)
                  }
                  alCambiarRegreso={(marcada) => alCambiarRegreso(indice, marcada)}
                  alSalir={(campo) => marcarTocado(`${clave}:${campo}`)}
                  alQuitar={() => alQuitarTramo(indice)}
                />
              );
            })}

            <div className="flex min-w-0 flex-col gap-3">
              {modo === "crear" || modo === "duplicar" ? (
                <div>
                  <Boton
                    variante="borde"
                    icono={Plus}
                    disabled={enviando || valores.tramos.length >= 20}
                    onClick={alAgregarTramo}
                  >
                    Agregar tramo
                  </Boton>
                </div>
              ) : null}
              <div className="flex min-w-0 flex-wrap items-center gap-3">
                <Boton
                  ref={botonEnviarRef}
                  type="submit"
                  disabled={!escrituraHabilitada || enviando || recargando}
                  cargando={enviando}
                >
                  {textoBoton}
                </Boton>
                {!escrituraHabilitada ? (
                  <p className="min-w-0 text-cuerpo-chico text-texto-tenue wrap-break-word">
                    {TEXTO_SOLO_LECTURA}
                  </p>
                ) : null}
              </div>
            </div>
          </Tarjeta>
        </div>
      </form>

      <aside className="flex min-w-0 flex-col gap-5" aria-label="Resumen y validaciones">
        <ResumenViaje
          datos={valores}
          numeros={numerosVisibles}
          unidadTexto={unidadTexto}
          operadorTexto={operadorTexto}
        />
        <ListaValidaciones
          horariosEnOrden={primerTramoFueraDeOrden === undefined}
          tramoFueraDeOrden={primerTramoFueraDeOrden}
          tramoIncompleto={tramoIncompleto >= 0 ? tramoIncompleto + 1 : undefined}
          salidaFueraDeInicio={salidaFueraDeInicio}
          disponibilidad={disponibilidad}
          mensajeEmpalmeDelEnvio={empalmeVigente?.mensaje}
          alReintentarDisponibilidad={() => void empalmesConsulta.refetch()}
        />
      </aside>
    </div>
  );
}

/** A dónde lleva la aplicación, no la persona, al perder la sesión o el acceso. */
const SALIDAS_DE_LA_SESION: ReadonlySet<string> = new Set([
  "/entrar",
  "/sin-acceso",
  "/doble-factor",
]);

/** R60: pregunta antes de salir con cambios sin enviar; Esc equivale a seguir. */
export function FormularioViaje(props: Props) {
  const sucioRef = useRef(false);
  const permitirRef = useRef(false);
  const focoSeguirRef = useRef<HTMLElement | null>(null);
  const devolverFocoRef = useRef<HTMLElement | null>(null);
  const hayCambios = () => sucioRef.current && !permitirRef.current;
  const { permisoPerdido = false, alQuitar } = props;

  // La misma pregunta, cuando lo que quita el formulario no es una navegación.
  const [responder, setResponder] = useState<((salir: boolean) => void) | null>(null);
  const preguntar = () =>
    hayCambios()
      ? new Promise<boolean>((resolver) => setResponder(() => resolver))
      : Promise.resolve(true);

  // La persona elige «Cerrar sesión»: se pregunta antes, con la sesión abierta.
  const salidaDeSesion = useContext(SalidaDeSesion);
  useEffect(() => {
    if (!salidaDeSesion) return;
    salidaDeSesion.current = preguntar;
    return () => {
      salidaDeSesion.current = null;
    };
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [salidaDeSesion]);

  // Sin el permiso, elegir «Planificar viaje» lleva a la misma dirección: el
  // router no consulta al bloqueo y solo cambia el rol (R50).
  useEffect(() => {
    if (!permisoPerdido) return;
    void preguntar().then((salir) => {
      if (salir) alQuitar?.();
    });
    // eslint-disable-next-line react-hooks/exhaustive-deps
  }, [permisoPerdido]);

  const contestar = (salir: boolean) => {
    if (salir) permitirRef.current = true;
    if (responder) {
      setResponder(null);
      responder(salir);
    } else if (salir) blocker.proceed?.();
    else blocker.reset?.();
  };
  const blocker = useBlocker({
    withResolver: true,
    // Solo pregunta si al navegar se pierde el formulario: quedarse en el mismo
    // («Planificar viaje» en el riel, «Ir al contenido») no borra nada. Tampoco
    // frena a la aplicación cuando retira la pantalla porque la sesión ya no vale.
    shouldBlockFn: ({ current, next }) =>
      hayCambios() &&
      !SALIDAS_DE_LA_SESION.has(next.pathname) &&
      (current.pathname !== next.pathname ||
        claveDelFormulario(current.search) !== claveDelFormulario(next.search)),
    // Al recargar o cerrar la pestaña, el navegador frena solo si hay cambios.
    enableBeforeUnload: hayCambios,
  });

  return (
    <>
      <FormularioViajeInterno
        {...props}
        referenciaSalida={{ sucio: sucioRef, permitir: permitirRef }}
      />
      <Dialogo
        titulo="¿Salir sin enviar el viaje?"
        abierto={blocker.status === "blocked" || responder !== null}
        alCambiar={(abierto) => {
          if (!abierto) contestar(false);
        }}
        focoInicial={focoSeguirRef}
        devolverFoco={devolverFocoRef}
      >
        <div className="flex min-w-0 flex-col gap-4">
          <p className="text-cuerpo text-texto wrap-break-word">Lo que capturaste se perderá.</p>
          <div className="flex flex-wrap justify-end gap-3">
            <Boton
              ref={focoSeguirRef as RefObject<never>}
              variante="borde"
              onClick={() => contestar(false)}
            >
              Seguir capturando
            </Boton>
            <Boton variante="principal" onClick={() => contestar(true)}>
              Salir sin enviar
            </Boton>
          </div>
        </div>
      </Dialogo>
    </>
  );
}
