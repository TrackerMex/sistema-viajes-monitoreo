// Concordancia de conteos en los textos de la interfaz: «1 tramo nuevo»,
// «0 tramos nuevos», «2 tramos nuevos». Una sola función para todos los
// textos con contador (migracion-importar-informes, encargo 3h).
export function conConteo(cantidad: number, singular: string, plural: string): string {
  return `${cantidad} ${cantidad === 1 ? singular : plural}`;
}
