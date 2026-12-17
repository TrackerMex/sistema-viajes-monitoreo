// Bitácora global de monitoreo (pantalla-bitacora, R5–R13): filtros
// sincronizados con la URL, tabla de solo lectura con texto seguro y
// paginación. No permite crear notas ni editar eventos.
import { useEffect, useRef, useState } from "react";

import { ErrorDeApi } from "../auth/api";
import {
  autorDeEvento,
  etiquetaDeAccion,
  resumenDeCambios,
  type EventoBitacora,
  type FacetasBitacora,
  type PaginaBitacora,
} from "../dominio/bitacora";
import { formatearFechaHora } from "../dominio/fechas";
import { Avatar } from "./Avatar";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Campo } from "./Campo";
import { EnlaceBoton } from "./EnlaceBoton";
import { ErrorDeConsulta } from "./ErrorDeConsulta";
import { Esqueleto } from "./Esqueleto";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "./shadcn/table";
import { Vacio } from "./Vacio";

export interface FiltrosBitacora {
  desde?: string | undefined;
  hasta?: string | undefined;
  folio?: string | number | undefined;
  cliente?: number | undefined;
  usuario?: number | undefined;
  tipo?: string | number | undefined;
  pagina?: number | undefined;
}

export interface PropsDeBitacoraGeneral {
  datos?: PaginaBitacora | undefined;
  facetas?: FacetasBitacora | undefined;
  cargando: boolean;
  consultando?: boolean | undefined;
  error: Error | null;
  filtros: FiltrosBitacora;
  alCambiarFiltros: (siguiente: FiltrosBitacora, reemplazar?: boolean) => void;
  alLimpiarFiltros: () => void;
  alReintentar: () => void;
  claveNavegacion?: string | number | undefined;
}

export function hayFiltrosActivos(filtros: FiltrosBitacora): boolean {
  return Boolean(
    filtros.desde ||
    filtros.hasta ||
    (filtros.folio !== undefined && String(filtros.folio).trim()) ||
    filtros.cliente !== undefined ||
    filtros.usuario !== undefined ||
    (filtros.tipo !== undefined && String(filtros.tipo).trim()),
  );
}

function CeldaCambios({ evento }: { evento: EventoBitacora }) {
  const { nota, cambios, motivo } = resumenDeCambios(evento);
  if (nota === undefined && cambios.length === 0 && motivo === undefined) {
    return <span className="text-texto-tenue">—</span>;
  }
  return (
    <div className="flex min-w-0 flex-col gap-1">
      {nota !== undefined ? (
        <p className="min-w-0 font-medium text-texto wrap-anywhere">{nota}</p>
      ) : null}
      {cambios.map((cambio, indice) => (
        <p key={`${indice}-${cambio}`} className="min-w-0 text-texto-2 wrap-anywhere">
          {cambio}
        </p>
      ))}
      {motivo !== undefined ? (
        <p className="min-w-0 text-texto-tenue wrap-anywhere">Motivo: {motivo}</p>
      ) : null}
    </div>
  );
}

export function BitacoraGeneral({
  datos,
  facetas,
  cargando,
  consultando = false,
  error,
  filtros,
  alCambiarFiltros,
  alLimpiarFiltros,
  alReintentar,
  claveNavegacion,
}: PropsDeBitacoraGeneral) {
  const folioUrl = filtros.folio !== undefined ? String(filtros.folio) : "";
  const tipoUrl = filtros.tipo !== undefined ? String(filtros.tipo) : "";

  const [folioLocal, setFolioLocal] = useState(folioUrl);
  const [ultimoFolioUrl, setUltimoFolioUrl] = useState(folioUrl);
  // Lo último que el debounce mandó a la URL sin que la navegación aterrice:
  // mientras tanto la URL vieja no debe pisar lo escrito (N3).
  const folioPendienteRef = useRef<string | null>(null);
  const temporizadorFolio = useRef<ReturnType<typeof setTimeout> | null>(null);
  const navegacionPropiaRef = useRef(false);
  const [ultimaClaveNav, setUltimaClaveNav] = useState(claveNavegacion);
  const filtrosRef = useRef(filtros);
  filtrosRef.current = filtros;
  const alCambiarRef = useRef(alCambiarFiltros);
  alCambiarRef.current = alCambiarFiltros;

  const cambioClaveExterna = claveNavegacion !== ultimaClaveNav;
  if (folioUrl !== ultimoFolioUrl || cambioClaveExterna) {
    const pendiente = folioPendienteRef.current;
    const fuePropia = navegacionPropiaRef.current;
    navegacionPropiaRef.current = false;
    if (cambioClaveExterna) setUltimaClaveNav(claveNavegacion);
    if (folioUrl !== ultimoFolioUrl) setUltimoFolioUrl(folioUrl);
    if (folioUrl !== ultimoFolioUrl && pendiente !== null && folioUrl === pendiente.trim()) {
      // Es nuestra navegación: el campo conserva exactamente lo escrito.
      folioPendienteRef.current = null;
    } else if (folioUrl !== ultimoFolioUrl || !fuePropia) {
      // «Atrás», «Limpiar filtros» u otro enlace: cancela espera y manda la URL.
      if (temporizadorFolio.current) {
        clearTimeout(temporizadorFolio.current);
        temporizadorFolio.current = null;
      }
      folioPendienteRef.current = null;
      setFolioLocal(folioUrl);
    }
  }

  useEffect(() => {
    return () => {
      if (temporizadorFolio.current) clearTimeout(temporizadorFolio.current);
    };
  }, []);

  const activos = hayFiltrosActivos(filtros);
  // El esqueleto completo es solo de la primera carga: tras un error (o datos),
  // los filtros quedan montados aunque la consulta siga en curso (B3).
  const [yaConsulto, setYaConsulto] = useState(false);
  if ((error || datos) && !yaConsulto) setYaConsulto(true);
  const rangoInvalido = Boolean(filtros.desde && filtros.hasta && filtros.desde > filtros.hasta);

  if (error instanceof ErrorDeApi && (error.estado === 401 || error.estado === 403)) {
    return <ErrorDeConsulta error={error} mensaje="" reintentar={alReintentar} />;
  }

  if (cargando && !datos && !error && !rangoInvalido && !yaConsulto) {
    return (
      <div aria-busy="true" className="flex min-w-0 flex-col gap-4">
        <Esqueleto etiqueta="Cargando filtros de la bitácora" className="min-h-24" />
        <Esqueleto etiqueta="Cargando eventos de la bitácora" className="min-h-144" />
      </div>
    );
  }

  const eventos = datos?.eventos ?? [];
  const total = datos?.total ?? 0;
  const limite = Math.max(1, datos?.limite ?? 50);
  const totalPaginasReales = Math.max(1, Math.ceil(total / limite));
  const totalPaginas = Math.min(totalPaginasReales, 10_000);
  const paginaActual = Math.min(Math.max(1, datos?.pagina ?? filtros.pagina ?? 1), totalPaginas);

  const clientes = facetas?.clientes ?? datos?.facetas?.clientes ?? [];
  const usuarios = facetas?.usuarios ?? datos?.facetas?.usuarios ?? [];
  const tipos = facetas?.tipos ?? datos?.facetas?.tipos ?? [];

  const actualizar = (parcial: Partial<FiltrosBitacora>, reemplazar = false) => {
    const siguiente = { ...filtrosRef.current, ...parcial, pagina: undefined };
    navegacionPropiaRef.current = true;
    if (reemplazar) alCambiarRef.current(siguiente, true);
    else alCambiarRef.current(siguiente);
  };

  const limpiar = () => {
    if (temporizadorFolio.current) {
      clearTimeout(temporizadorFolio.current);
      temporizadorFolio.current = null;
    }
    folioPendienteRef.current = null;
    navegacionPropiaRef.current = true;
    setFolioLocal("");
    alLimpiarFiltros();
  };

  return (
    <section aria-label="Registro de eventos" className="flex min-w-0 flex-col gap-4">
      <div className="rounded-tarjeta border border-borde bg-tarjeta p-4 lg:p-5">
        <div className="grid min-w-0 grid-cols-1 gap-4 sm:grid-cols-2 lg:grid-cols-3 xl:grid-cols-6">
          <Campo
            tipo="fecha"
            etiqueta="Desde"
            name="desde"
            value={filtros.desde ?? ""}
            {...(filtros.hasta ? { max: filtros.hasta } : {})}
            onChange={(e) => actualizar({ desde: e.currentTarget.value || undefined })}
          />
          <Campo
            tipo="fecha"
            etiqueta="Hasta"
            name="hasta"
            value={filtros.hasta ?? ""}
            {...(filtros.desde ? { min: filtros.desde } : {})}
            {...(rangoInvalido
              ? { error: "La fecha hasta debe ser igual o posterior a desde." }
              : {})}
            onChange={(e) => actualizar({ hasta: e.currentTarget.value || undefined })}
          />
          <Campo
            tipo="busqueda"
            etiqueta="Folio"
            name="folio"
            autoComplete="off"
            spellCheck={false}
            maxLength={100}
            placeholder="Buscar folio"
            value={folioLocal}
            onChange={(e) => {
              const valor = e.currentTarget.value;
              setFolioLocal(valor);
              if (temporizadorFolio.current) clearTimeout(temporizadorFolio.current);
              temporizadorFolio.current = setTimeout(() => {
                temporizadorFolio.current = null;
                folioPendienteRef.current = valor;
                actualizar({ folio: valor.trim() || undefined }, true);
              }, 300);
            }}
          />
          <Campo
            tipo="seleccion"
            etiqueta="Cliente"
            name="cliente"
            value={filtros.cliente !== undefined ? String(filtros.cliente) : ""}
            onChange={(e) => {
              const v = e.currentTarget.value;
              actualizar({ cliente: v ? Number(v) : undefined });
            }}
          >
            <option value="">Todos los clientes</option>
            {clientes.map((c) => (
              <option key={c.id} value={String(c.id)}>
                {c.nombre}
              </option>
            ))}
            {filtros.cliente !== undefined && !clientes.some((c) => c.id === filtros.cliente) ? (
              <option value={String(filtros.cliente)}>Cliente #{filtros.cliente}</option>
            ) : null}
          </Campo>
          <Campo
            tipo="seleccion"
            etiqueta="Usuario"
            name="usuario"
            value={filtros.usuario !== undefined ? String(filtros.usuario) : ""}
            onChange={(e) => {
              const v = e.currentTarget.value;
              actualizar({ usuario: v ? Number(v) : undefined });
            }}
          >
            <option value="">Todos los usuarios</option>
            {usuarios.map((u) => (
              <option key={u.id} value={String(u.id)}>
                {u.nombre}
              </option>
            ))}
            {filtros.usuario !== undefined && !usuarios.some((u) => u.id === filtros.usuario) ? (
              <option value={String(filtros.usuario)}>Usuario #{filtros.usuario}</option>
            ) : null}
          </Campo>
          <Campo
            tipo="seleccion"
            etiqueta="Tipo"
            name="tipo"
            value={tipoUrl}
            onChange={(e) => actualizar({ tipo: e.currentTarget.value || undefined })}
          >
            <option value="">Todos los tipos</option>
            {tipos.map((t) => (
              <option key={t} value={t}>
                {etiquetaDeAccion(t)}
              </option>
            ))}
            {tipoUrl && !tipos.includes(tipoUrl) ? (
              <option value={tipoUrl}>{etiquetaDeAccion(tipoUrl)}</option>
            ) : null}
          </Campo>
        </div>

        <div className="mt-4 flex min-w-0 flex-wrap items-center justify-between gap-3">
          {datos && !error ? (
            <output aria-live="polite" className="text-cuerpo-chico text-texto-2 tabular-nums">
              {total} {total === 1 ? "evento" : "eventos"}
            </output>
          ) : (
            <span />
          )}
          {activos ? (
            <Boton variante="borde" onClick={limpiar}>
              Limpiar filtros
            </Boton>
          ) : null}
        </div>
      </div>

      {error ? (
        <Aviso
          tono="error"
          acciones={
            <Boton variante="borde" onClick={alReintentar}>
              Reintentar
            </Boton>
          }
        >
          No pudimos cargar la bitácora. Revisa tu conexión o vuelve a intentarlo.
        </Aviso>
      ) : datos ? (
        eventos.length === 0 ? (
          total > 0 ? (
            <Vacio
              accion={
                <Boton
                  variante="borde"
                  onClick={() =>
                    alCambiarFiltros({
                      ...filtros,
                      pagina: totalPaginas > 1 ? totalPaginas : undefined,
                    })
                  }
                >
                  Volver a la última página
                </Boton>
              }
            >
              No hay eventos en esta página.
            </Vacio>
          ) : activos ? (
            <Vacio
              accion={
                <Boton variante="borde" onClick={limpiar}>
                  Limpiar filtros
                </Boton>
              }
            >
              No hay eventos que coincidan con estos filtros.
            </Vacio>
          ) : (
            <Vacio>Aún no hay eventos registrados en la bitácora.</Vacio>
          )
        ) : (
          <div
            aria-busy={consultando || undefined}
            className="w-full min-w-0 overflow-hidden rounded-tarjeta border border-borde bg-fondo"
          >
            <Table aria-label="Tabla de eventos de bitácora">
              <TableHeader>
                <TableRow className="hover:bg-tarjeta">
                  <TableHead>Hora</TableHead>
                  <TableHead>Folio</TableHead>
                  <TableHead>Cliente</TableHead>
                  <TableHead>Evento</TableHead>
                  <TableHead>Usuario</TableHead>
                  <TableHead>Cambios</TableHead>
                </TableRow>
              </TableHeader>
              <TableBody>
                {eventos.map((evento) => (
                  <TableRow key={evento.id}>
                    <TableCell className="min-w-36 whitespace-normal tabular-nums text-texto">
                      <time dateTime={evento.instante} className="tabular-nums">
                        {formatearFechaHora(evento.instante)}
                      </time>
                    </TableCell>
                    <TableCell className="min-w-28 whitespace-normal">
                      {evento.viaje_id !== null &&
                      evento.viaje_id !== undefined &&
                      evento.folio?.trim() ? (
                        <EnlaceBoton
                          variante="enlace"
                          className="min-w-11 justify-start px-0 wrap-anywhere"
                          to={"/viajes/" + evento.viaje_id}
                        >
                          {evento.folio}
                        </EnlaceBoton>
                      ) : (
                        <span className="text-texto-tenue">—</span>
                      )}
                    </TableCell>
                    <TableCell className="min-w-36 whitespace-normal text-texto">
                      {evento.cliente_nombre?.trim() ? (
                        <span className="wrap-anywhere">{evento.cliente_nombre}</span>
                      ) : (
                        <span className="text-texto-tenue">—</span>
                      )}
                    </TableCell>
                    <TableCell className="min-w-44 whitespace-normal">
                      <div className="flex min-w-0 flex-col gap-1">
                        <p className="min-w-0 font-medium text-texto wrap-anywhere">
                          {etiquetaDeAccion(evento.accion)}
                          {evento.entidad_nombre ? (
                            <span className="font-normal text-texto-2">
                              {" "}
                              · {evento.entidad_nombre}
                            </span>
                          ) : null}
                          {evento.tramo_numero !== null && evento.tramo_numero !== undefined ? (
                            <span className="font-normal text-texto-2">
                              {" "}
                              · Tramo {evento.tramo_numero}
                            </span>
                          ) : null}
                        </p>
                        {evento.regla_proponente?.trim() ? (
                          <p className="min-w-0 text-etiqueta text-texto-tenue wrap-anywhere">
                            Regla: {evento.regla_proponente}
                          </p>
                        ) : null}
                      </div>
                    </TableCell>
                    <TableCell className="min-w-48 whitespace-normal">
                      <div className="flex min-w-0 items-center gap-2">
                        <Avatar nombre={autorDeEvento(evento)} decorativo />
                        <span className="min-w-0 break-words text-texto">
                          {autorDeEvento(evento)}
                        </span>
                      </div>
                    </TableCell>
                    <TableCell className="min-w-64 whitespace-normal">
                      <CeldaCambios evento={evento} />
                    </TableCell>
                  </TableRow>
                ))}
              </TableBody>
            </Table>
          </div>
        )
      ) : cargando && !rangoInvalido ? (
        <Esqueleto etiqueta="Cargando eventos de la bitácora" className="min-h-144" />
      ) : null}

      {!error && datos && totalPaginas > 1 ? (
        <nav
          aria-label="Paginación de la bitácora"
          className="flex flex-wrap items-center justify-between gap-3"
        >
          <Boton
            variante="borde"
            disabled={paginaActual <= 1}
            onClick={() =>
              alCambiarFiltros({
                ...filtros,
                pagina: paginaActual - 1 > 1 ? paginaActual - 1 : undefined,
              })
            }
          >
            Página anterior
          </Boton>
          <output aria-live="polite" className="text-cuerpo-chico text-texto-2 tabular-nums">
            Página {paginaActual} de {totalPaginas}
          </output>
          <Boton
            variante="borde"
            disabled={paginaActual >= totalPaginas}
            onClick={() => alCambiarFiltros({ ...filtros, pagina: paginaActual + 1 })}
          >
            Página siguiente
          </Boton>
        </nav>
      ) : null}
      {!error && datos && totalPaginasReales > 10_000 ? (
        <p className="text-cuerpo-chico text-texto-tenue">
          Hay más de 10 000 páginas. Acota los filtros para ver eventos más antiguos.
        </p>
      ) : null}
    </section>
  );
}
