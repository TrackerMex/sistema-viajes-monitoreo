# Enmiendas técnicas 17 y 20 — salida

2026-12-16. Solo se editaron `specs/migracion-corte/` y `specs/mapa-en-vivo/` (requirements, design y tasks de cada una; `traceability.md` sin cambios). Sin código, sin commits, sin tocar casillas de aprobación ni reglas de negocio. Cada decisión lleva la nota «enmienda técnica del leader, 2026-12-16». Formato aplicado con `bash scripts/format`; `git diff --check` limpio.

Verificado con `git show` antes de citar: en la rama 14, los subcomandos `clerk invitar|vincular|reconciliar|correo` y `accesos` (`api/src/cli/clerk.rs`, `api/src/cli/accesos.rs`) y el envío de `password_digest` a Clerk (`api/src/clerk/backend.rs`); en este árbol, que el servicio `refresco` es hoy el único con `CLERK_SECRET_KEY` (`compose.produccion.yml:47-62`), que `useFase()` vive en `MarcoDeSesion` (`web/src/lib/auth/marco.tsx:32`) y no en `MarcoApp`, y que la función es `db::comando::tomar_para_comando` (`api/src/db/comando.rs:43`).

## 17 · corte

La 17 se construye y se ensaya en local después de la 16; el corte real lo fija el humano con sus accesos y su fecha — `requirements.md:11`.

- **17-C1 y C4** — `design.md:15,17`, `tasks.md:17`: fuera los conteos fijos (portados/pendientes y «190 fotografías»); los calcula la prueba de inventario al empezar la 17 y otra vez en la candidata.
- **17-C2** — `design.md:136`: `db::fase::tomar_para_comando` → `db::comando::tomar_para_comando`.
- **17-C3** — `design.md:256`: `useFase()` en el marco de sesión (`MarcoDeSesion`, `web/src/lib/auth/marco.tsx`), no en `MarcoApp`.
- **17-C5** — `requirements.md:42`, `design.md:131`, `tasks.md:94`: en T la sincronización se detiene con un `stop` explícito del servicio `refresco` (no una caída); después del cierre positivo se retira del compose.
- **17-C6** — `design.md:120`: una ruta de una feature no desplegada en la candidata se registra como ausencia en matriz y acta, no como interfaz disponible.
- **Nuevo, de la 14 (lugar de los trámites)** — `requirements.md:56`, `design.md:211`, `tasks.md:191`: tras el corte, `clerk invitar|vincular|reconciliar|correo` y `accesos` corren en el lugar que define la 17, con el rol dueño y `CLERK_SECRET_KEY` (hoy solo lo tiene `refresco`, que se retira).
- **Nuevo, de la 14 (contraseñas en la reversa)** — `requirements.md:64`, `design.md:241`, `tasks.md:190`: si se apaga la escritura nativa y corre `clerk sincronizar`, se reemplaza la contraseña nueva de las cuentas importadas con el digest local anterior; la reversa lo impide o lo avisa antes de reabrir PHP.
- **Nuevo, de la 14 (ensayo con Clerk real)** — `requirements.md:37`, `design.md:208`, `tasks.md:82`: el ensayo del trámite con una instancia real de Clerk entra en la lista previa al corte.
- **Nuevo, de la 12 (primera pasada del detector)** — `requirements.md:56`, `design.md:124`: después de la carga final, una primera pasada del detector fija la referencia (`planificacion_baseline_viaje_id`) antes de abrir las altas.
- **Migración prevista `0020`** — `design.md:271`.

## 20 · mapa en vivo

Va después de la 18 y la 19; su canal y su vista pública ya existirán — `requirements.md:55`.

- **20-C1** — `requirements.md:55`, `design.md:38`, `tasks.md:50`: el sondeo cada 30 s es la base; el canal SSE de la 18 lo acelera cuando esté disponible.
- **20-C2** — `requirements.md:70`, `design.md:36`, `tasks.md:74`: el modo Lista usa una tabla propia de unidades sobre las primitivas de `shadcn/table` (componente nuevo en `web/src/lib/ui/`); la `Tabla` de viajes no cambia.
- **20-C3** — `requirements.md:75`, `design.md:37`, `tasks.md:80`: la 20 incluye el mapa en el enlace público, sobre `s.$token.tsx` de la 19 y su permiso `mostrar_mapa`.
- **20-C4** — `requirements.md:40`, `design.md:22`, `tasks.md:20`: ni el receptor ni la purga usan `EscrituraNativa` ni `confirmar_escritura`.
- **20-C5** — `design.md:31`, `tasks.md:57`: `maplibre-gl` se agrega con pnpm en la versión de `docs/stack.md` §5 (6.22.0, verificado en `docs/stack.md:114`).
- **20-C6** — `design.md:28`, `tasks.md:32`: un solo umbral — con más de 10 km/h se usa la velocidad reciente; con 10 o menos, el promedio de 60 km/h.
- **20-C7** — `requirements.md:70`, `design.md:36`, `tasks.md:74`: en móvil, si el destino no cabe en la barra inferior, va bajo «Más», como dice `docs/visual-direction.md` §4 (línea 206, verificado).
- **Migración prevista `0021`** — `design.md:15,49`.

## Lo que quedó sin aplicar o con matiz

- **17-C1/C4 solo se quitaron los conteos de la matriz y de fotografías.** El «84 ids (45 + 39)» de `requirements.md:23` y `design.md:15` se conserva: es el tamaño del inventario vigente, no uno de los conteos señalados en el choque, y la prueba de inventario lo recalcula al empezar.
- **20-C2 contra DISENO:** `docs/DISENO.md` pide que ninguna pantalla importe de `lib/ui/shadcn/`; la decisión se escribió como «componente nuevo en `web/src/lib/ui/` sobre las primitivas de `shadcn/table`», que es el patrón existente (`Tabla.tsx` importa esas primitivas dentro de `lib/ui/`), no una importación directa desde la pantalla.
- **20-C3 invierte la corrección mínima del documento de choques** (que proponía dejar el enlace público fuera): se aplicó la decisión del encargo, que manda incluirlo sobre la 19, porque la 20 va después de la 19.
- Nada más quedó sin aplicar de los choques C1–C7 de cada feature ni de los cuatro puntos nuevos.
