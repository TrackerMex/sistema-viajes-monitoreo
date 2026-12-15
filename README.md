# tracker — Bitácora + Planificador unificados

Plataforma de monitoreo logístico de TRACKER MEXICO GPS. Reemplaza a la
**Bitácora** (centro de monitoreo) y al **Planificador de Flotas** (captura del
cliente) con una sola app: el cliente captura lo programado y monitoreo
registra lo real, sobre el mismo viaje.

**Avance: 5 de 24 features terminadas** (al 2026-12-15). Abajo, en «Dónde nos quedamos», está
qué falta; el detalle vive en [`STATUS.md`](STATUS.md).

## Dónde está cada cosa

| Archivo o carpeta                                              | Para qué sirve                                                                                                                         |
| -------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------- |
| `AGENTS.md`                                                    | Punto de entrada para personas y agentes: mapa del harness y, en §9, dominio, regla de oro, stack, estructura, comandos y convenciones |
| `CLAUDE.md`                                                    | Rol `leader` para Claude Code; importa `AGENTS.md`                                                                                     |
| `STATUS.md`, `feature_list.json`, `progress/`                  | Estado del proyecto y de cada feature (ciclo SDD)                                                                                      |
| `specs/<feature>/`                                             | Requisitos EARS, diseño, tareas y trazabilidad de cada feature                                                                         |
| `docs/product.md`, `docs/stack.md`, `docs/visual-direction.md` | Producto, decisión de stack y plan de migración, dirección visual (requieren aprobación humana)                                        |
| `docs/PLAN.md`, `docs/DISENO.md`, `docs/PROMPTS.md`            | Plan del equipo, detalle de componentes visuales y prompts por fase                                                                    |
| `docs/referencia/`                                             | Prototipo navegable (`prototipo/TrackerMex-Prototipo.html`) y capturas de cada pantalla                                                |
| `legacy/bitacora`, `legacy/planificador`                       | Los repos PHP como submódulos de solo lectura                                                                                          |

## Dónde nos quedamos

Estados: ✅ terminada · 📝 spec aprobada, lista para implementar · ⏳ pendiente (falta escribir su spec).
El orden de la tabla es el orden de trabajo (`docs/stack.md` §6).

| #   | Feature                         | Qué es                                                                                     | Estado                                  |
| --- | ------------------------------- | ------------------------------------------------------------------------------------------ | --------------------------------------- |
| 1   | `migracion-preparacion`         | Monorepo `api/` (Rust) + `web/` (React), esquema en PostgreSQL, bases de desarrollo, CI    | ✅                                      |
| 2   | `migracion-importador`          | Copia MariaDB → PostgreSQL, completa e incremental, con verificación por tabla             | ✅                                      |
| 3   | `migracion-inventario-legacy`   | Inventario de los 84 endpoints PHP y fotografías de sus respuestas para comparar           | ✅                                      |
| 3b  | `migracion-esquema-produccion`  | Alinear PostgreSQL y el importador con la estructura real de producción                    | ✅                                      |
| 4   | `migracion-auth-roles`          | Login con Clerk, roles, doble factor para monitoreo y RLS por cliente                      | ✅                                      |
| 5   | `migracion-lectura-viajes`      | API de lectura: viajes, tramos, incidencias, unidades y KPIs, igual que el PHP             | 📝 **siguiente**                        |
| 6   | `sistema-de-diseno`             | Tokens y componentes base de la web sobre shadcn/ui, con la estructura del prototipo nuevo | 📝 **siguiente** (en paralelo con la 5) |
| 7   | `pantalla-inicio`               | Inicio del centro de monitoreo                                                             | ⏳                                      |
| 8   | `pantalla-despacho`             | Despacho en solo lectura                                                                   | ⏳                                      |
| 9   | `pantalla-detalle-viaje`        | Detalle de viaje: programado contra real por tramo                                         | ⏳                                      |
| 10  | `pantalla-mis-viajes`           | Mis viajes, portal del cliente                                                             | ⏳                                      |
| 11  | `migracion-convivencia-lectura` | La app nueva en producción en solo lectura, sincronizada desde MariaDB                     | ⏳                                      |
| 12  | `migracion-notificaciones`      | Avisos de «planificación registrada» para monitoreo                                        | 📝                                      |
| 13  | `migracion-escritura-monitoreo` | Reales, estados, reaperturas, incidencias, papelera                                        | ⏳                                      |
| 14  | `migracion-administracion`      | Usuarios, clientes y asignaciones                                                          | 📝                                      |
| 15  | `migracion-portal-cliente`      | El cliente crea y duplica viajes, unidades, operadores, contactos                          | ⏳                                      |
| 16  | `migracion-importar-informes`   | Importar Excel, informes y PDF                                                             | ⏳                                      |
| 17  | `migracion-corte`               | Corte: las escrituras pasan a la app nueva y el PHP queda en solo lectura                  | ⏳                                      |
| 18  | `motor-reglas`                  | Reglas, alertas y acciones propuestas                                                      | ⏳                                      |
| 19  | `enlace-publico-seguimiento`    | Enlace público de seguimiento de un viaje                                                  | ⏳                                      |
| 20  | `mapa-en-vivo`                  | GPS, mapa y ETA (depende del proveedor GPS)                                                | ⏳                                      |
| 23  | `mensajes-viaje`                | Conversación por viaje monitoreo ↔ cliente y aviso al operador por WhatsApp                | ⏳                                      |
| 24  | `pantalla-bitacora`             | Página de bitácora de toda la operación para monitoreo                                     | ⏳                                      |
| 21  | `migracion-limpieza`            | Apagar el PHP, archivar MariaDB y quitar `legacy/`                                         | ⏳                                      |

**Lo que sigue:** implementar la 5 (API) y la 6 (web) en paralelo, cada una en su rama. Después,
escribir las specs de las pantallas 7–10.

**Cómo se verá:** el prototipo navegable está en `docs/referencia/prototipo/TrackerMex-Prototipo.html`
(ábrelo con doble clic) y hay una captura por pantalla en `docs/referencia/capturas/`. Los
componentes salen de [shadcn/ui](https://ui.shadcn.com), con los colores y reglas de
`docs/visual-direction.md`.

**Pendientes del equipo** (no son código; detalle en [`STATUS.md`](STATUS.md)):

- Crear la aplicación de Clerk (plan Pro) con la configuración de `docs/security.md` y probar
  el login real (`bash scripts/clerk-prueba-real`).
- Confirmar que los 27 correos de producción son buzones reales.
- Asignar su rol nuevo a las cuentas pendientes (`tracker-api accesos lista --pendientes`).
- Las 7 fallas de seguridad del PHP en producción (`docs/security.md`): la app nueva las
  resuelve por diseño, pero el PHP sigue expuesto hasta el corte.
- Una decisión pendiente del prototipo nuevo: si las incidencias tienen estados (se pregunta
  en la spec de `migracion-escritura-monitoreo`).

## Para empezar

```bash
git clone --recurse-submodules git@github.com:TrackerMex/sistema-viajes-monitoreo.git
cd sistema-viajes-monitoreo
bash scripts/setup-tools                                     # dice qué falta instalar y cómo
docker compose -f compose.dev.yml up -d --wait db legacy-db  # Postgres + MariaDB de desarrollo
./init.sh                                                    # compila y corre todas las pruebas
```

Las variables locales salen de `.env.example`. Las claves de Clerk se ponen a mano y nunca se
suben al repo.

El trabajo sigue el harness SDD (`AlexisSM377/harness-ssd-template`): cada feature tiene una
spec aprobada antes de escribir código, con hasta 2 features en paralelo si son independientes.
Para trabajar con un agente de IA, empieza por [`AGENTS.md`](AGENTS.md).
