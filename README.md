# tracker — Bitácora + Planificador unificados

Plataforma de monitoreo logístico de TRACKER MEXICO GPS. Reemplaza a la
**Bitácora** (centro de monitoreo) y al **Planificador de Flotas** (captura del
cliente) con una sola app: el cliente captura lo programado y monitoreo
registra lo real, sobre el mismo viaje.

## Probar Tracker en local

En la raíz del proyecto, con Docker en marcha y las herramientas del proyecto instaladas, ejecuta

```bash
bash scripts/tracker-local
```

Abre [Tracker local](http://127.0.0.1:5174/). Entra como **monitorista** para abrir Inicio, Despacho, Viajes y el detalle de cada viaje. En **Mi cuenta**, elige **Entrar como cliente** para abrir Mis viajes. El botón de cerrar sesión devuelve al selector. Se necesita almacenamiento de sesión en la pestaña.

scripts/tracker-local siembra el escenario de paridad directo en PostgreSQL y arranca la API y la web en local; la identidad local funciona sin claves de Clerk. Solo se escucha en el equipo local. Deja la terminal abierta. **Ctrl+C** detiene el servidor y elimina únicamente las bases temporales de esa ejecución. Al reiniciar se genera otra copia con las fechas del día.

### Probar cambios con datos sintéticos

Para usar la versión con escritura habilitada en otra copia temporal, ejecuta

```bash
bash scripts/tracker-local --monitoreo
```

Abre [Monitoreo local](http://127.0.0.1:5175/). El servidor usa los puertos 5175 y 8182. Las pruebas se pueden hacer en pestañas separadas.

- Entra como **monitorista**, abre Viajes y elige **LB-0202**. Guarda el seguimiento del tramo, registra la validación manual de GPS o añade una nota. Recarga el viaje para ver la bitácora.
- Entra como **editor de cliente**, abre Mis solicitudes y elige **LB-0701**. Su programación se capturó ayer. Propón un destino distinto y escribe el motivo.
- Entra como **administrador** para revisar el cambio en Solicitudes de edición. Comprueba el resultado desde Mis solicitudes.
- Entra como **cliente** para revisar los viajes de tu empresa sin los controles de monitoreo.

Los dos modos pueden coexistir. Los cambios de 5175 duran mientras esa instancia esté encendida. El servidor solo escucha en el equipo local. No lo expongas por un túnel ni le conectes datos reales.

## Dónde está cada cosa

| Archivo o carpeta                                              | Para qué sirve                                                                                                                                                                 |
| -------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------ |
| `AGENTS.md`                                                    | Punto de entrada para personas y agentes: mapa del harness y, en §9, dominio, regla de oro, stack, estructura, comandos y convenciones                                         |
| `CLAUDE.md`                                                    | Rol `leader` para Claude Code; importa `AGENTS.md`                                                                                                                             |
| `STATUS.md`, `feature_list.json`, `progress/`                  | Estado del proyecto y de cada feature (ciclo SDD)                                                                                                                              |
| `specs/<feature>/`                                             | Requisitos EARS, diseño, tareas y trazabilidad de cada feature                                                                                                                 |
| `docs/product.md`, `docs/stack.md`, `docs/visual-direction.md` | Producto, decisión de stack y plan de migración, dirección visual (requieren aprobación humana)                                                                                |
| `docs/PLAN.md`, `docs/DISENO.md`, `docs/PROMPTS.md`            | Plan del equipo, detalle de componentes visuales y prompts por fase                                                                                                            |
| `docs/referencia/`                                             | Prototipo navegable (`prototipo/TrackerMex-Prototipo.html`) y capturas de cada pantalla                                                                                        |
| `docs/api-legacy.md`                                           | Inventario histórico de los 84 endpoints PHP (la app heredada se retiró en `migracion-limpieza`; la etiqueta git `pre-limpieza-legacy` conserva el último árbol con `legacy/`) |

## Dónde nos quedamos

La migración quedó completa en local (24/24): todas las features están aprobadas, fusionadas a `main` y sin el stack heredado. El [estado del proyecto](STATUS.md) resume el cierre y la [checklist de producción](progress/pendiente-humano-final.md) marca lo único que falta: Clerk real, el proveedor GPS, la ventana del corte con datos reales y el apagado del PHP con el archivo de la MariaDB.

| #   | Feature                         | Qué es                                                                                        | Estado |
| --- | ------------------------------- | --------------------------------------------------------------------------------------------- | ------ |
| 1   | `migracion-preparacion`         | Monorepo `api/` (Rust) + `web/` (React), esquema en PostgreSQL, bases de desarrollo, CI       | ✅     |
| 2   | `migracion-importador`          | Copia de los datos heredados → PostgreSQL, completa e incremental, con verificación por tabla | ✅     |
| 3   | `migracion-inventario-legacy`   | Inventario de los 84 endpoints PHP y fotografías de sus respuestas para comparar              | ✅     |
| 3b  | `migracion-esquema-produccion`  | Alinear PostgreSQL y el importador con la estructura real de producción                       | ✅     |
| 4   | `migracion-auth-roles`          | Login con Clerk, roles, doble factor para monitoreo y RLS por cliente                         | ✅     |
| 5   | `migracion-lectura-viajes`      | API de lectura: viajes, tramos, incidencias, unidades y KPIs, igual que el PHP                | ✅     |
| 6   | `sistema-de-diseno`             | Tokens y componentes base de la web sobre shadcn/ui, con la estructura del prototipo nuevo    | ✅     |
| 7   | `pantalla-inicio`               | Inicio del centro de monitoreo                                                                | ✅     |
| 8   | `pantalla-despacho`             | Despacho en solo lectura                                                                      | ✅     |
| 9   | `pantalla-detalle-viaje`        | Detalle de viaje: programado contra real por tramo                                            | ✅     |
| 10  | `pantalla-mis-viajes`           | Mis viajes, portal del cliente                                                                | ✅     |
| 11  | `migracion-convivencia-lectura` | Lectura en local con dos perfiles y ensayo de sincronización                                  | ✅     |
| 12  | `migracion-notificaciones`      | Avisos de «planificación registrada» para monitoreo                                           | ✅     |
| 13  | `migracion-escritura-monitoreo` | Reales, estados, reaperturas, incidencias, papelera                                           | ✅     |
| 14  | `migracion-administracion`      | Usuarios, clientes y asignaciones                                                             | ✅     |
| 15  | `migracion-portal-cliente`      | El cliente crea y duplica viajes, unidades, operadores, contactos                             | ✅     |
| 16  | `migracion-importar-informes`   | Importar Excel, informes y PDF                                                                | ✅     |
| 17  | `migracion-corte`               | Corte: las escrituras pasan a la app nueva y el PHP queda en solo lectura                     | ✅     |
| 18  | `motor-reglas`                  | Reglas, alertas y acciones propuestas                                                         | ✅     |
| 19  | `enlace-publico-seguimiento`    | Enlace público de seguimiento de un viaje                                                     | ✅     |
| 20  | `mapa-en-vivo`                  | GPS, mapa y ETA (el acceso del proveedor queda en la checklist)                               | ✅     |
| 23  | `mensajes-viaje`                | Conversación por viaje monitoreo ↔ cliente y aviso al operador por WhatsApp                   | ✅     |
| 24  | `pantalla-bitacora`             | Página de bitácora de toda la operación para monitoreo                                        | ✅     |
| 21  | `migracion-limpieza`            | Cerrar la migración: respaldo archivado y retiro del stack heredado                           | ✅     |

**Cómo se verá:** el prototipo navegable está en `docs/referencia/prototipo/TrackerMex-Prototipo.html`
(ábrelo con doble clic) y hay una captura por pantalla en `docs/referencia/capturas/`. Los
componentes salen de [shadcn/ui](https://ui.shadcn.com), con los colores y reglas de
`docs/visual-direction.md`.

**Pendientes del equipo** (no son código; detalle en [`STATUS.md`](STATUS.md)):

- Crear la aplicación de Clerk (plan Pro) con la configuración de `docs/security.md`, poner
  sus variables en el entorno y probar el login real con un usuario; confirmar que los 27
  correos de producción son buzones reales y asignar el rol nuevo a las cuentas pendientes
  (`tracker-api accesos lista --pendientes`).
- Pedir al proveedor GPS el acceso a las posiciones (el receptor ya quedó implementado y
  apagado por omisión en la app nueva).
- Ejecutar la ventana del corte en producción (respaldo verificado de la MariaDB real,
  importación final y activación de escrituras), apagar el PHP y archivarla: el detalle
  paso a paso está en [`progress/pendiente-humano-final.md`](progress/pendiente-humano-final.md).

## Para empezar

```bash
git clone git@github.com:TrackerMex/sistema-viajes-monitoreo.git
cd sistema-viajes-monitoreo
bash scripts/setup-tools                                     # dice qué falta instalar y cómo
docker compose -f compose.dev.yml up -d --wait db       # PostgreSQL de desarrollo
./init.sh                                                    # compila y corre todas las pruebas
```

El arranque local de arriba es independiente de estos servicios de desarrollo. Para configurar una instancia real, consulta `.env.example` y [la guía de despliegue](docs/despliegue.md). Las claves nunca se suben al repo.

El trabajo sigue el harness SDD (`AlexisSM377/harness-ssd-template`): cada feature tiene una
spec aprobada antes de escribir código, con hasta 4 features en paralelo si son independientes.
Para trabajar con un agente de IA, empieza por [`AGENTS.md`](AGENTS.md).
