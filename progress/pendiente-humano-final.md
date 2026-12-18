# Lo que falta por Francisco (producción y datos suyos)

Este documento es la lista para el cierre: lo local ya está probado con datos sintéticos; esto es lo que solo puede hacer la persona dueña del proyecto. Sigue los pasos en orden. No hay valores inventados: lo que falta lo llena Francisco.

## Lo que ya está probado en local (no lo repitas)

- La API y la web compilan y sus pruebas pasan; el ensayo de convivencia y el corte/reversa corren en local con datos sintéticos (`compose.ensayo.yml`, reloj simulado, servicios externos simulados).
- El receptor GPS, el mapa y el enlace público, con un proveedor falso.
- Clerk contra la instancia de desarrollo, con el doble/instancia de pruebas, y `bash scripts/clerk-prueba-real` listo para correr.
- La configuración de Sentry con transporte falso y los filtros de confidencialidad.

## 1. Clerk (plan Pro)

Fuentes: `docs/security.md` §«Configuración de Clerk» y `STATUS.md` §«Pendientes fuera de este repo».

1. Crear la cuenta/organización en Clerk con el **plan Pro** y una aplicación nueva para Tracker (dato tuyo: nombre y dominio).
2. Configurar la aplicación exactamente como la tabla de `docs/security.md`:
   - Registro en **Restricted** (nadie se da de alta solo).
   - Identificador y factor: **correo + contraseña**; sin teléfono, sin códigos por correo y sin proveedores sociales.
   - Doble factor: **TOTP** (app de autenticación) con códigos de respaldo.
   - Protección contra contraseñas filtradas y bloqueo por intentos.
   - **Device Trust** activo (código por correo en navegador nuevo).
   - Sesión: duración máxima 12 h; token de sesión de 60 s.
   - Ruta de inicio de sesión de la app: `/entrar`. Orígenes: el de desarrollo (`http://localhost:5173`) y el de producción (`https://<subdominio>`).
   - Sin webhooks ni plantillas de JWT propias.
3. Guardar las claves **en los gestores, nunca en el chat ni en el repo**: `CLERK_ISSUER` (no secreta) y `VITE_CLERK_PUBLISHABLE_KEY` (no secreta) para la API y la web; `CLERK_SECRET_KEY` (secreta) solo en el entorno del proceso de operador y en Dokploy.
4. Correr `bash scripts/clerk-prueba-real` con un usuario de prueba y confirmar que entra.
5. Confirmar que los **27 correos de producción son buzones reales** (Device Trust y recuperación dependen de ello) y revisar a mano foco y teclado en `/entrar`, `/sin-acceso` y `/doble-factor`.

Solo Francisco: crear la app, el plan Pro, las claves reales, los buzones y los orígenes del dominio real.

## 2. Proveedor GPS

Fuente: `docs/security.md` (receptor de ingesta) y la spec del mapa (§«Dato pendiente»).

Pedirle al proveedor, por escrito:

- El **nombre del proveedor** y si ya hay contrato o hay que firmarlo, y si el servicio tiene costo adicional.
- Un canal de **envío de posiciones**: webhook HTTP a `POST /api/v2/gps/ingesta` o, si solo expone consulta, la API REST con su protocolo.
- El **formato exacto** de cada reporte: identificador de la unidad (número económico o equipo), latitud, longitud, velocidad, rumbo y **marca de tiempo con zona**.
- La **frecuencia** de reporte y el rango horario.
- Las **credenciales** y el **secreto compartido** (`GPS_INGESTA_SECRETO`, mínimo 32 caracteres en producción) que se configura en Dokploy.
- Acceso de prueba a las posiciones de un vehículo antes de activar el receptor.

Solo Francisco: hablar con el proveedor y entregar credenciales y protocolo. El receptor ya está probado con el proveedor falso.

## 3. Ventana del corte

Fuente: `docs/corte/procedimiento-ventana.md` y `docs/corte/acta-en-blanco.md` (se llenan en la implementación de la 17).

1. Fijar la **fecha**: el segundo domingo después de que el ensayo completo esté aprobado, a las **02:00 de Ciudad de México** (dato tuyo).
2. Nombrar **titular** y **suplente** de la ventana y los **canales de aviso** para el aviso a T−48 h.
3. Reservar el orden de la ventana: congelar PHP, importación final, activar la escritura nativa, observación T+30/T+40/A+60 y cierre (positivo o vuelta con reversa). La reversa ya está probada en local con datos sintéticos.
4. Antes de la ventana, confirmar que el ensayo completo y la reversa local corrieron sin cambios y que la restauración de respaldos está comprobada.

Solo Francisco: la fecha, las personas y la decisión de ejecutar. La ventana real no se ejecuta hasta tener los pasos 1, 2 y 5.

## 4. Apagar PHP y archivar MariaDB (solo después del corte)

Fuente: `docs/stack.md` §6.6 y la spec de la 21.

1. Después del **cierre positivo** del corte (nunca antes), retirar los servicios PHP y el sincronizador de Clerk de producción, y detener `refresco` en Dokploy (el `stop` explícito del procedimiento).
2. Archivar la base MariaDB de Hostinger según la spec de limpieza (21): volcado cifrado, custodia fuera del dominio de fallo primario y réplica si aplica. No borrar hasta que el respaldo esté verificado.
3. Retirar `legacy/`, hashes y credenciales viejas cuando la 21 lo autorice; los criterios de terminado de `docs/stack.md` §6.6 lo exigen (PHP apagado, MariaDB archivada, sin sincronización).

Solo Francisco (o quien opere la base con sus accesos): el acceso a Hostinger y la custodia de las copias. El procedimiento local del ensayo ya está probado.

## 5. Dominio, DNS, Dokploy y accesos

- **Dominio y DNS**: elegir el **subdominio de la app** (decisión N58: subdominio propio, no una ruta de Bitácora), sus registros (app, Clerk si aplica y correo) y el dominio que use Clerk. Dato tuyo.
- **Dokploy**: crear el proyecto y el servicio con la imagen de Tracker (GHCR), configurar las variables de entorno (`DATABASE_URL` del dueño y de la API, `CLERK_ISSUER`, `CLERK_AUTHORIZED_PARTIES`, `SENTRY_DSN`, `GPS_INGESTA_SECRETO`, `GPS_PROVEEDOR=http`, `API_PROXIES_DE_CONFIANZA` con la red de Traefik), el certificado de Let's Encrypt, la redirección a HTTPS y el límite de peticiones.
- **PostgreSQL de producción** (Dokploy): aplicar las migraciones del worktree que se despliegue, con el rol dueño; crear los roles de `db/produccion/arranque.sql` y `db/produccion/rol-api.sql` si no existen.
- **Acceso remoto a la MariaDB de Hostinger**: cuenta de **solo `SELECT`**, restringida a la IP de salida de Dokploy y con TLS verificado (`ssl-mode=required` o `verify_identity`).
- **Cuentas y roles**: con `tracker-api accesos lista --pendientes`, asignar su rol nuevo a los `admin`, `editor` y `lector` sin clientes (dato tuyo: quién es quién).
- **Copias de respaldo**: custodia cifrada fuera del dominio de fallo primario y réplica síncrona WAL del PostgreSQL de alojamiento (si se contrata).
- Puntos de `STATUS.md` que siguen abiertos en el PHP: CORS `*` de la Bitácora, `api/test.php` del Planificador expuesto, PHP 8.2 sin parches desde el 31-12-2026 y la clave con forma de API key de Google que encontró gitleaks (verificar si es real y rotarla).

## Lo que necesita una decisión tuya además de datos

- Las 5 operaciones con `retiro-propuesto` del inventario (`docs/api-legacy.md`): aprobar su retiro por id o dejarlas vivas.
- El retiro de `actualizar_fecha_sheets.php` (Sheets) en el acta del corte.
- Si el mapa (20) se fusiona antes del corte o se corta sin él.
