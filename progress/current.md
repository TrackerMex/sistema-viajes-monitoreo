# Sesión activa

> Este archivo describe el estado de la sesión en curso.
> Al cerrar la sesión, mueve este contenido a progress/history.md y deja solo esta plantilla.

---

## 2026-12-16 · migracion-convivencia-lectura (11)

Inicio a las 10:54 CDMX. Coordinación desde Codex mediante Herdr.
Estado en implementación en rama propia. Separar el rol de API, proteger el corte con una fase, servir la web y verificar el refresco en local. Sin despliegue real.
La 11 coordina Docker. La 7 trabaja con la web y evita tocar las bases.

---

A las 11:07 pasaron las pruebas específicas de corte, refresco y reconciliación,
incluidos los tres comandos bloqueados a mitad de corrida y la prueba de pánico.
El ensayo aislado pasó las 30 comprobaciones. Falta integrar la 7 y repetir
las verificaciones. La prueba de producción sigue pendiente de DNS, permisos,
Clerk y autorización del despliegue.

---

A las 11:12 la prueba de R13 reprodujo la separación de sesiones antes del
arreglo. En bf610b3 el trabajo y la protección del corte comparten la misma
conexión. Pasaron los tres comandos y las tres interrupciones de R18.
El ensayo de la rama usa tracker_dev_11 en el PostgreSQL local, sin aplicar
0006 a la base de desarrollo compartida.

A las 11:22 quedó integrada Inicio. Pasaron el ensayo de Docker, la batería
del proyecto, 28 pruebas de Inicio y 14 del binario con CSP. Se midieron
388 079 bytes de recursos en la carga fría local. La revisión independiente confirmó la verificación local. Ver el informe de implementación para el alcance comprobado.

A las 11:25 quedó en curso por las pruebas reales R27 y R28.
La revisión independiente de `a9121e6` con documentación en `a3d4d3f` registró
373 pruebas Rust, 255 web y la comprobación adicional del índice generado.
Para repetir la comprobación con el entorno local de esta rama, usa la base
vacía `tracker_dev_11` en la URL de desarrollo de la plantilla en lugar de
`tracker`. Tras recrear el contenedor, aplica primero las seis migraciones
en la base de esta rama. No se debe aplicar la 0006 en la base de otras ramas.
No publicar ni cambiar el origen real sin coordinar el despliegue.

A las 11:54 comenzó la integración de Despacho y Viajes desde `287461b`.
Se conserva la protección del refresco de R17 y el registro de filtros de
monitoreo en `docs/security.md`. La 11 sigue en curso. Se revisan las
consultas de fase y la navegación de la web con pruebas locales.

A las 11:55 la sincronización local pasó `pnpm build`, `pnpm typecheck`,
`pnpm lint`, las 312 pruebas de Vitest, el formato de web y el harness
(9/24). Se corrigieron las 25 pruebas de Despacho y Viajes que no simulaban
`GET /api/v2/fase`. R24 ahora comprueba que una nueva copia refresca la cola
una vez y retira el enlace del viaje que dejó de estar disponible. Se añadieron
los dos destinos a las pruebas CSP del servidor. Falta ejecutarlas, repetir
la verificación integral y completar R27–28 en el entorno real autorizado.
Grafo regenerado sin modelos. El extractor local omitió los 17 archivos SQL
por falta del módulo opcional `tree_sitter_sql`.

A las 12:01 empezó la integración del detalle de viaje de `c58aa90` con la
consulta de fase, la recarga por cambio de copia y las pruebas CSP locales.

A las 12:02 se completó la integración del detalle. La prueba de R24 confirma
que una nueva copia actualiza sus instrucciones una sola vez y conserva el
tramo elegido. Pasaron compilación, tipos, lint, 351 pruebas web (51 archivos)
y formato. Pasaron los 20 casos CSP con Chromium en escritorio y móvil,
incluidos Despacho, Viajes y el cambio de tramo del detalle. Se usó el
binario local de esta rama en 4180 con Clerk y API simulados, sin acceso a
bases de datos. Se regeneró el grafo con las mismas limitaciones de SQL.
La 11 sigue en curso. Falta la validación general con la 10, además de los
ensayos autorizados de producción.

A las 12:08 empezó la integración de Mis viajes desde `45bb95d`.
El marco de sesión conserva los proveedores de Clerk, la consulta de fase y
la guarda que retira el portal al cambiar de cuenta. La 11 sigue en curso.

A las 12:09 la integración de Mis viajes pasó compilación, tipos, lint,
formato y las 405 pruebas de Vitest en 55 archivos. R24 retira el detalle
del viaje que ya no aparece en la copia del cliente y se conserva el
aislamiento de empresa y fase al cambiar de cuenta. Pasaron los 20 casos
de CSP en el puerto 4180 con el binario de esta rama y datos sintéticos.
En el portal se verificaron la selección de viaje, el cambio de tramo y el
aviso de lectura en móvil y escritorio. Coordinación valida el conjunto,
actualiza el grafo y mantiene pendientes los ensayos reales autorizados.

A las 12:11 el usuario reservó infraestructura, servicios externos y GPS para el final. Se aprobó R30 para que la aplicación funcione en local con la API, las bases de ensayo y dos perfiles. Quedan pendientes las verificaciones reales, separadas del flujo local.

A las 12:18 quedó lista la versión local `2df1a78`. Se confirmó el cambio de rol en la misma sesión, la retirada tras 403, el cambio desde Mi cuenta y el aviso si se bloquea el almacenamiento. Pasaron 373 pruebas de Rust, 415 web, la comprobación de R7 con el índice de Vite, 20 pruebas de CSP, las 5 del emisor y las dos rondas locales de arranque, navegación y retirada. Continúan la revisión independiente y la última comprobación de Docker.

## Plantilla (sesión sin iniciar)

```
feature: —
inicio: —
agentes lanzados: —
estado: sin sesión activa
```

---

_Cuando inicies una sesión, reemplaza la plantilla con:_

```
feature: <nombre de la feature>
id: <id en feature_list.json>
inicio: <fecha y hora>
plan:
  - <paso 1>
  - <paso 2>
estado: pending / spec_ready / in_progress / done
bloqueos: —
spec_author: pendiente / en curso / done
implementer: pendiente / en curso / done
reviewer: pendiente / en curso / aprobado / rechazado
```
