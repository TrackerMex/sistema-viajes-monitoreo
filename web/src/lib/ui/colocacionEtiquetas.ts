// Colocación de la etiqueta de una parada del mapa (mapa-en-vivo, 4g/1):
// elige el primer lado (derecha, izquierda, abajo, arriba) donde la etiqueta,
// ya medida con su tamaño real, cabe entera en el lienzo y no toca ningún
// obstáculo (marcador de la unidad, otras etiquetas, controles, leyenda ni
// atribución). Si ninguno cumple todo, el primero que no se corte.

export type LadoEtiqueta = "derecha" | "izquierda" | "abajo" | "arriba";

export interface Rect {
  x: number;
  y: number;
  width: number;
  height: number;
}

export const ORDEN_LADOS: readonly LadoEtiqueta[] = ["derecha", "izquierda", "abajo", "arriba"];

export function seEnciman(a: Rect, b: Rect): boolean {
  return a.x < b.x + b.width && a.x + a.width > b.x && a.y < b.y + b.height && a.y + a.height > b.y;
}

export function cabeEnLienzo(rect: Rect, lienzo: Rect): boolean {
  return (
    rect.x >= lienzo.x &&
    rect.y >= lienzo.y &&
    rect.x + rect.width <= lienzo.x + lienzo.width &&
    rect.y + rect.height <= lienzo.y + lienzo.height
  );
}

export function elegirLado(
  candidatos: ReadonlyMap<LadoEtiqueta, Rect>,
  lienzo: Rect,
  obstaculos: readonly Rect[],
): LadoEtiqueta {
  for (const lado of ORDEN_LADOS) {
    const rect = candidatos.get(lado);
    if (rect && cabeEnLienzo(rect, lienzo) && !obstaculos.some((o) => seEnciman(rect, o))) {
      return lado;
    }
  }
  for (const lado of ORDEN_LADOS) {
    const rect = candidatos.get(lado);
    if (rect && cabeEnLienzo(rect, lienzo)) return lado;
  }
  return "derecha";
}
