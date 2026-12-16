// Bitácora del viaje de tracker (migracion-escritura-monitoreo, R8, R9, R31
// y R34-R42): hoja paginada del más reciente al más antiguo con autor, hora,
// acción, tramo, cambios antes→después, motivo y regla de cada evento, más
// el diálogo reutilizable «Añadir nota». La nota es el propio evento
// `nota_agregada` (su texto va en el después) y no se puede editar ni
// borrar. La API ya filtró lo que cada rol puede ver (R9): aquí no se
// vuelve a ocultar nada. Sin fase válida o en convivencia, `deshabilitado`
// impide añadir notas (R34); `guardando` bloquea el reenvío sin perder el
// foco (R36).
import { History, NotebookPen } from "lucide-react";
import { useId, useRef, useState, type ReactNode, type FormEvent } from "react";

import { formatearFechaHora } from "../dominio/fechas";
import { cn } from "../utils";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Dialogo } from "./Dialogo";
import { Tarjeta } from "./Tarjeta";
import { Vacio } from "./Vacio";

export interface EventoViaje {
  id: number;
  instante: string;
  actor_nombre: string;
  accion: string;
  entidad: string;
  tramo_numero?: number | null;
  antes?: unknown;
  despues?: unknown;
  motivo?: string | null;
  regla_proponente?: string | null;
}

export interface PropsDeBitacoraViaje {
  folio: string;
  eventos: { pagina: number; limite: number; total: number; eventos: EventoViaje[] };
  /** Solo lectura (convivencia o fase desconocida): sin «Añadir nota» (R34). */
  deshabilitado: boolean;
  /** Hay un guardado en curso: el diálogo no permite un segundo envío (R36). */
  guardando: boolean;
  /** Guarda la nota; `true` confirma y cierra, `false` conserva la captura (R37). */
  aviso?: ReactNode;
  alGuardar: (texto: string) => Promise<boolean>;
  alPaginar: (pagina: number) => void;
}

function esRegistro(valor: unknown): valor is Record<string, unknown> {
  return typeof valor === "object" && valor !== null && !Array.isArray(valor);
}

function legible(clave: string): string {
  const texto = clave.replace(/_/g, " ");
  return texto.charAt(0).toUpperCase() + texto.slice(1);
}

function textoValor(valor: unknown): string {
  if (valor === null || valor === undefined) return "—";
  if (typeof valor === "boolean") return valor ? "Sí" : "No";
  if (typeof valor === "string") {
    if (/^\d{4}-\d{2}-\d{2}T/.test(valor)) {
      try {
        return formatearFechaHora(valor);
      } catch {
        return valor;
      }
    }
    return valor;
  }
  if (typeof valor === "number" || typeof valor === "bigint") return String(valor);
  return JSON.stringify(valor);
}

/** Texto publicado de una nota: el evento lleva `{texto}` en el después (R8). */
function textoDeNota(evento: EventoViaje): string | undefined {
  if (evento.accion !== "nota_agregada" || !esRegistro(evento.despues)) return undefined;
  const texto = evento.despues.texto;
  return typeof texto === "string" && texto.trim() ? texto : undefined;
}

/** Líneas «campo: antes → después» de un evento; la nota ya se muestra aparte. */
function cambiosDe(evento: EventoViaje): string[] {
  if (textoDeNota(evento) !== undefined) return [];
  const { antes, despues } = evento;
  if (esRegistro(antes) || esRegistro(despues)) {
    const claves = [
      ...new Set([
        ...Object.keys(esRegistro(antes) ? antes : {}),
        ...Object.keys(esRegistro(despues) ? despues : {}),
      ]),
    ];
    return claves
      .filter(
        (clave) =>
          JSON.stringify(esRegistro(antes) ? antes[clave] : undefined) !==
          JSON.stringify(esRegistro(despues) ? despues[clave] : undefined),
      )
      .map(
        (clave) =>
          `${legible(clave)}: ${textoValor(esRegistro(antes) ? antes[clave] : undefined)} → ${textoValor(esRegistro(despues) ? despues[clave] : undefined)}`,
      );
  }
  if (despues !== undefined && despues !== null) return [`Después: ${textoValor(despues)}`];
  return [];
}

export function BitacoraViaje({
  folio,
  eventos: pagina,
  deshabilitado,
  guardando,
  aviso,
  alGuardar,
  alPaginar,
}: PropsDeBitacoraViaje) {
  const [abierto, setAbierto] = useState(false);
  const [texto, setTexto] = useState("");
  const [error, setError] = useState<string | undefined>(undefined);
  const disparador = useRef<HTMLButtonElement>(null);
  const idTexto = useId();
  const idError = `${idTexto}error`;

  const totalPaginas = Math.max(1, Math.ceil(pagina.total / Math.max(1, pagina.limite)));
  const paginaActual = Math.min(Math.max(1, pagina.pagina), totalPaginas);

  const cerrar = (siguiente: boolean) => {
    setAbierto(siguiente);
    if (!siguiente) {
      setTexto("");
      setError(undefined);
    }
  };

  const alEnviar = async (ev: FormEvent) => {
    ev.preventDefault();
    if (deshabilitado || guardando) return;
    const nota = texto.trim();
    if (!nota) {
      setError("Escribe la nota antes de guardar.");
      return;
    }
    let guardada = false;
    try {
      guardada = await alGuardar(nota);
    } catch {
      guardada = false;
    }
    if (guardada) {
      cerrar(false);
    } else {
      setError("No se pudo guardar la nota. Revisa el aviso e inténtalo de nuevo.");
    }
  };

  const botonNota = deshabilitado ? null : (
    <Boton ref={disparador} variante="borde" onClick={() => cerrar(true)}>
      Añadir nota
    </Boton>
  );

  return (
    <Tarjeta
      tono="hoja"
      como="section"
      aria-label="Bitácora del viaje"
      className="min-w-0 wrap-break-word"
    >
      <div className="flex flex-wrap items-center justify-between gap-3">
        <h2 className="text-titulo-tarjeta text-texto">Bitácora del viaje</h2>
        {pagina.total > 0 && botonNota}
      </div>
      <p className="mt-1 min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">Folio {folio}</p>

      {pagina.total === 0 ? (
        <Vacio
          accion={
            deshabilitado ? undefined : (
              <Boton variante="borde" onClick={() => cerrar(true)}>
                Añadir nota
              </Boton>
            )
          }
        >
          Aún no hay eventos en este viaje.
        </Vacio>
      ) : (
        <ul className="mt-2 divide-y divide-separador">
          {pagina.eventos.map((evento) => {
            const nota = textoDeNota(evento);
            const Icono = nota !== undefined ? NotebookPen : History;
            return (
              <li key={evento.id} className="flex min-w-0 gap-3 py-3">
                <Icono aria-hidden="true" className="mt-1 size-4 shrink-0 text-texto-2" />
                <div className="flex min-w-0 flex-1 flex-col gap-1">
                  <p className="min-w-0 text-cuerpo text-texto wrap-break-word">
                    <strong>{legible(evento.accion)}</strong>
                    {evento.tramo_numero !== null && evento.tramo_numero !== undefined ? (
                      <span className="text-texto-2"> · Tramo {evento.tramo_numero}</span>
                    ) : null}
                  </p>
                  <p className="min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
                    {evento.actor_nombre}
                    {" · "}
                    <time dateTime={evento.instante} className="tabular-nums">
                      {formatearFechaHora(evento.instante)}
                    </time>
                  </p>
                  {nota !== undefined ? (
                    <p className="min-w-0 font-medium text-texto wrap-break-word">{nota}</p>
                  ) : null}
                  {cambiosDe(evento).map((cambio) => (
                    <p
                      key={cambio}
                      className="min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word"
                    >
                      {cambio}
                    </p>
                  ))}
                  {evento.motivo?.trim() ? (
                    <p className="min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
                      Motivo: {evento.motivo}
                    </p>
                  ) : null}
                  {evento.regla_proponente?.trim() ? (
                    <p className="min-w-0 text-cuerpo-chico text-texto-tenue wrap-break-word">
                      Regla: {evento.regla_proponente}
                    </p>
                  ) : null}
                </div>
              </li>
            );
          })}
        </ul>
      )}

      {totalPaginas > 1 ? (
        <nav
          aria-label="Paginación de la bitácora"
          className="mt-4 flex flex-wrap items-center justify-between gap-3"
        >
          <Boton
            variante="borde"
            disabled={paginaActual <= 1}
            onClick={() => alPaginar(paginaActual - 1)}
          >
            Anterior
          </Boton>
          <output aria-live="polite" className="text-cuerpo-chico text-texto-2 tabular-nums">
            Página {paginaActual} de {totalPaginas}
          </output>
          <Boton
            variante="borde"
            disabled={paginaActual >= totalPaginas}
            onClick={() => alPaginar(paginaActual + 1)}
          >
            Siguiente
          </Boton>
        </nav>
      ) : null}

      <Dialogo titulo="Añadir nota" abierto={abierto} alCambiar={cerrar} devolverFoco={disparador}>
        <form onSubmit={alEnviar} className="flex min-w-0 flex-col gap-4" noValidate>
          <p className="min-w-0 text-cuerpo-chico text-texto-2 wrap-break-word">
            Folio {folio}. La nota quedará en la bitácora del viaje. No podrás editarla ni borrarla
          </p>
          {aviso ??
            (error ? (
              <Aviso tono="error">
                <span id={idError}>{error}</span>
              </Aviso>
            ) : null)}
          <div className="flex min-w-0 flex-col gap-1">
            <label htmlFor={idTexto} className="font-semibold text-texto">
              Nota
            </label>
            <textarea
              id={idTexto}
              name="nota"
              value={texto}
              disabled={deshabilitado || guardando}
              aria-invalid={error ? true : undefined}
              aria-describedby={error ? idError : undefined}
              onChange={(ev) => {
                setTexto(ev.target.value);
                if (error) setError(undefined);
              }}
              className={cn(
                "min-h-24 w-full min-w-0 rounded-campo border border-borde-control bg-control px-3 py-2",
                "text-cuerpo text-texto wrap-break-word focus-visible:foco",
              )}
            />
          </div>
          <div className="flex flex-wrap justify-end gap-2">
            <Boton variante="texto" disabled={guardando} onClick={() => cerrar(false)}>
              Cancelar
            </Boton>
            <Boton type="submit" variante="principal" cargando={guardando} disabled={deshabilitado}>
              Guardar nota
            </Boton>
          </div>
        </form>
      </Dialogo>
    </Tarjeta>
  );
}
