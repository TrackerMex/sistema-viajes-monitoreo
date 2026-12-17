# Informe 3j — horas partidas y tarjetas sin borde (tracker-oc3)

Origen: `encargo-3j-oc3.md`. Solo `TablaDeInforme.tsx` y sus pruebas
(`TablaDeInformeMovil.test.tsx`, `InformesPeriodo.test.tsx`); la
primitiva `shadcn/table` no se tocó. Sin commit. Mutaciones en la
copia de `/home/pakotako/.cache/tracker-copias/importar16-3i/`.

## Prueba primero (roja)

`importar-estados.spec.ts::R37 (3j)` en Playwright, en los cuatro
anchos (1440, 1024, 768, 390): recorre los nodos de texto de cada
celda de las tablas de la página y, con `Range.getClientRects` por
carácter, marca todo token corto (≤20 caracteres: fecha, hora,
número, folio, estado) que ocupe dos líneas. A 390 además compara el
`borderTopWidth`/`borderBottomWidth` computado de la primera y la
última tarjeta. Antes del arreglo cayó en 1440 y en 390, como pedía
el encargo.

## Qué se corrigió

1. **Ningún dato corto se parte por dentro.** Las celdas y los
   encabezados de `TablaDeInforme` (y el `dd` de la versión apilada de
   Mis informes) pasan de `wrap-anywhere` a `wrap-break-word` en
   todas las columnas: una fecha con hora solo se parte en el
   espacio («16/12/2026» / «08:40» si no cabe), nunca a la mitad de
   un número. Un texto que no cabe entero en su celda sí se parte,
   como el folio de 40 caracteres de `folio-largo-390.png`. La
   expectativa vieja de `InformesPeriodo.test.tsx` (r37_textos_largos)
   se actualizó a `wrap-break-word`.
2. **Todas las tarjetas con el mismo borde.** La primitiva quita el
   borde de la última fila (`[&_tr:last-child]:border-0` en
   `shadcn/table`), y en modo tarjetas ese borde es el marco de la
   tarjeta. El `TableBody` de `TablaDeInforme` restaura el borde de
   la última fila bajo `md` con un doble pseudo
   (`max-md:[&_tr:last-child:nth-child(n)]:border`), que le gana en
   especificidad solo en celular; en escritorio la tabla conserva la
   regla de la primitiva.

## Mutaciones (una por punto, en la copia)

| # | Punto | Qué se rompió en la copia | Prueba que cayó |
|---|---|---|---|
| 1 | Dato corto partido | Volver a `wrap-anywhere` en celdas y encabezados | E2E `R37 (3j)` a 1440 |
| 2 | Última tarjeta sin borde | Quitar la restauración del borde de la última fila | E2E `R37 (3j)` a 390 |

## Capturas (abiertas leyendo cada celda, con su hora)

Regeneradas el 2026-12-17 entre 04:53:09 y 04:54:14
(`E2E_PUERTO=4186`, 35 pasan y 3 omitidas por diseño; ninguna PNG de
otra feature cambió):

- `informes-1440.png` (04:53:37): cada hora en una línea —
  «16/12/2026 08:40», «16/12/2026 09:00», «16/12/2026 10:00»,
  «16/12/2026 18:00» y «17/12/2026 08:40» / «17/12/2026 18:00»—;
  la celda GPS se parte por los espacios («Validado · 16/12/2026
  17:48 / (hace 12 min al / 16/12/2026 18:00)»), sin cortar ningún
  número. «Informes guardados»: periodo «01/12/2026 a 16/12/2026» en
  una línea y 5 tramos.
- `kpis-1440.png` (04:53:40): folios `TN-48340`/`TN-48341`,
  económicos 101/102, cliente, tramo 1 y estados «En curso» /
  «Programado», todos enteros en una línea.
- `mis-informes-1440.png` (04:53:40): título, cliente, periodo
  «01/12/2026 a 16/12/2026», 5 tramos, «Ver copia» y «PDF», sin
  partir nada. La copia usa el mismo `TablaDeInforme` en tarjetas.
- `informes-390.png` (04:54:09): las dos tarjetas con borde completo
  (la última ya no desaparece); fechas con hora en una línea por
  tarjeta («16/12/2026 08:40»…); GPS partido por espacios.
- `folio-largo-390.png` (04:54:11): el folio de 40 caracteres sí se
  parte dentro de su tarjeta, completo; el resto de los datos,
  enteros.
- `mis-informes-390.png` (04:54:14): versión apilada con periodo
  «01/12/2026 a 16/12/2026» en una línea y acciones a la vista.
- El resto de la carpeta (`importar-*`, `informes-sin-*`,
  `informes-cargando-*`, `informes-error-red-*`, `kpis-390.png`) se
  regeneró en la misma corrida sin cambios de datos.

## Resultados

- Prueba nueva en verde en 1440, 1024, 768 y 390.
- `pnpm --dir web test`: **1060 pasan, ninguna falla** (103 archivos).
- `typecheck` y `lint` limpios; `build` en verde.
- Playwright de informes e importar a 1440 y 390: 35 pasan, 3
  omitidas por diseño.
