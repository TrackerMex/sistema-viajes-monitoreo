// Administración de reglas (motor-reglas, R22/R24): tabla de regla,
// condición, umbral editable por fila e interruptor de activa. El rango se
// valida junto al campo; en solo lectura todo queda deshabilitado.
import { useEffect, useState } from "react";

import { useFase } from "../api/fase";
import { RANGOS_UMBRAL, type Regla, useActualizarRegla, useReglas } from "../api/reglas";
import type { ClienteApi } from "../auth/api";
import { ErrorDeApi } from "../api/cliente";
import { Aviso } from "./Aviso";
import { Boton } from "./Boton";
import { Campo } from "./Campo";
import { Esqueleto } from "./Esqueleto";
import { Interruptor } from "./Interruptor";
import { Table, TableBody, TableCell, TableHead, TableHeader, TableRow } from "./shadcn/table";
import { useConfirmacion } from "./Toast";

interface EdicionFila {
  umbralTexto: string;
  activa: boolean;
}

export function ReglasAdmin({ api }: { api: ClienteApi }) {
  const fase = useFase(api);
  const { reglas, cargando, error, reintentar } = useReglas(api);
  const actualizar = useActualizarRegla(api);
  const confirmar = useConfirmacion();
  const [ediciones, setEdiciones] = useState<Record<string, EdicionFila>>({});
  const [errores, setErrores] = useState<Record<string, string>>({});
  const [guardandoClave, setGuardandoClave] = useState<string | null>(null);

  // Cada fila se siembra una vez desde el servidor; lo capturado no se pisa.
  useEffect(() => {
    setEdiciones((previas) => {
      const siguientes = { ...previas };
      let cambio = false;
      for (const regla of reglas) {
        if (!(regla.clave in siguientes)) {
          siguientes[regla.clave] = {
            umbralTexto: String(regla.umbral),
            activa: regla.activa,
          };
          cambio = true;
        }
      }
      return cambio ? siguientes : previas;
    });
  }, [reglas]);

  const soloLectura = fase.soloLectura;

  async function guardar(regla: Regla) {
    const edicion = ediciones[regla.clave];
    if (!edicion) return;
    const rango = RANGOS_UMBRAL[regla.clave];
    const umbral = Number(edicion.umbralTexto.trim());
    if (!Number.isInteger(umbral) || (rango && (umbral < rango.minimo || umbral > rango.maximo))) {
      setErrores((previos) => ({
        ...previos,
        [regla.clave]: rango
          ? `El umbral debe estar entre ${rango.minimo} y ${rango.maximo}.`
          : "El umbral no es válido.",
      }));
      return;
    }
    setErrores((previos) => ({ ...previos, [regla.clave]: "" }));
    setGuardandoClave(regla.clave);
    try {
      const guardada = await actualizar.mutateAsync({
        clave: regla.clave,
        edicion: { umbral, activa: edicion.activa },
      });
      setEdiciones((previas) => ({
        ...previas,
        [regla.clave]: { umbralTexto: String(guardada.umbral), activa: guardada.activa },
      }));
      confirmar?.("Regla guardada.");
    } catch (error) {
      setErrores((previos) => ({
        ...previos,
        [regla.clave]:
          error instanceof ErrorDeApi
            ? error.message
            : "No se pudo guardar la regla. Revisa tu conexión e inténtalo de nuevo.",
      }));
    } finally {
      setGuardandoClave(null);
    }
  }

  if (cargando) {
    return <Esqueleto etiqueta="Cargando reglas" className="min-h-96 w-full" />;
  }

  if (error) {
    return (
      <Aviso
        tono="error"
        acciones={
          <Boton variante="borde" onClick={() => void reintentar()}>
            Reintentar
          </Boton>
        }
      >
        No se pudieron cargar las reglas.
      </Aviso>
    );
  }

  return (
    <div className="flex min-w-0 flex-col gap-4">
      {soloLectura ? (
        <Aviso tono="info">
          Modo solo lectura: las reglas se ajustarán cuando la aplicación tenga la escritura nativa.
        </Aviso>
      ) : null}
      <div className="w-full min-w-0 overflow-hidden rounded-tarjeta border border-borde bg-fondo">
        <Table>
          <TableHeader>
            <TableRow>
              <TableHead>Regla</TableHead>
              <TableHead>Condición</TableHead>
              <TableHead>Umbral</TableHead>
              <TableHead>Activa</TableHead>
              <TableHead>Guardar</TableHead>
            </TableRow>
          </TableHeader>
          <TableBody>
            {reglas.map((regla) => {
              const edicion = ediciones[regla.clave] ?? {
                umbralTexto: String(regla.umbral),
                activa: regla.activa,
              };
              const errorFila = errores[regla.clave] ?? "";
              const guardando = guardandoClave === regla.clave;
              return (
                <TableRow key={regla.clave}>
                  <TableCell>
                    <div className="flex min-w-0 flex-col">
                      <span className="font-medium wrap-break-word">{regla.nombre}</span>
                      <span className="text-cuerpo-chico text-texto-tenue">{regla.clave}</span>
                    </div>
                  </TableCell>
                  <TableCell>
                    <span className="wrap-break-word">{regla.condicion}</span>
                  </TableCell>
                  <TableCell>
                    <div className="flex min-w-40 items-start gap-2">
                      <Campo
                        tipo="texto"
                        etiqueta={"Umbral de " + regla.nombre}
                        etiquetaOculta
                        name={"umbral-" + regla.clave}
                        inputMode="numeric"
                        value={edicion.umbralTexto}
                        disabled={soloLectura || guardando}
                        error={errorFila || undefined}
                        onChange={(evento) => {
                          const umbralTexto = evento.currentTarget.value;
                          setEdiciones((previas) => ({
                            ...previas,
                            [regla.clave]: { ...edicion, umbralTexto },
                          }));
                        }}
                      />
                      <span className="pt-3 text-cuerpo-chico text-texto-tenue">
                        {regla.unidad}
                      </span>
                    </div>
                  </TableCell>
                  <TableCell>
                    <Interruptor
                      etiqueta={"Activar " + regla.nombre}
                      marcada={edicion.activa}
                      deshabilitado={soloLectura || guardando}
                      alCambiar={(activa) =>
                        setEdiciones((previas) => ({
                          ...previas,
                          [regla.clave]: { ...edicion, activa },
                        }))
                      }
                    />
                  </TableCell>
                  <TableCell>
                    <div className="flex flex-wrap items-center gap-2">
                      <Boton
                        variante="borde"
                        disabled={soloLectura || guardando}
                        cargando={guardando}
                        onClick={() => void guardar(regla)}
                      >
                        Guardar
                      </Boton>
                      {errorFila ? (
                        <Boton
                          variante="enlace"
                          disabled={soloLectura || guardando}
                          onClick={() => void guardar(regla)}
                        >
                          Reintentar
                        </Boton>
                      ) : null}
                    </div>
                  </TableCell>
                </TableRow>
              );
            })}
          </TableBody>
        </Table>
      </div>
    </div>
  );
}
