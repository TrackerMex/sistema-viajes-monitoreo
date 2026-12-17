// Cómo cambian de línea los datos de los catálogos del portal (R65–R67): una
// palabra, un teléfono y un económico van enteros; una cadena larga sin
// espacios se parte. El texto queda tal cual vino.
import { Fragment, type ReactNode } from "react";

/** Ninguna palabra de un nombre, un cargo o un área llega a este largo. */
const LARGO = 20;

/** Solo lo que no tiene dónde cambiar de línea puede partirse en cualquier letra. */
export function partible(texto: string): ReactNode {
  const partes = texto.split(/(\s+)/);
  if (partes.every((parte) => parte.length <= LARGO)) return texto;
  return partes.map((parte, indice) =>
    parte.length > LARGO ? (
      <span key={indice} className="wrap-anywhere">
        {parte}
      </span>
    ) : (
      parte
    ),
  );
}

/** Un dato corto que no se lee partido, ni por sus espacios ni por sus guiones. */
export function Entero({ children: texto }: { children: string }) {
  if (texto.length > LARGO) return partible(texto);
  return <span className="inline-block min-w-max">{texto}</span>;
}

/** Cada teléfono en una línea; entre uno y otro sí cambia. */
export function Telefonos({ children: texto }: { children: string }) {
  return texto
    .split(/([,;/]\s*)/)
    .map((parte, indice) => (
      <Fragment key={indice}>{/\d/.test(parte) ? <Entero>{parte}</Entero> : parte}</Fragment>
    ));
}
