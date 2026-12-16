// Las iniciales del Avatar (sistema-de-diseno, R42): la primera letra de cada
// una de las dos primeras palabras, en mayúsculas de es-MX.
export function iniciales(nombre: string): string {
  return nombre
    .normalize("NFC")
    .trim()
    .split(/\s+/)
    .filter(Boolean)
    .slice(0, 2)
    .map((palabra) => [...palabra][0] ?? "")
    .join("")
    .toLocaleUpperCase("es-MX");
}
