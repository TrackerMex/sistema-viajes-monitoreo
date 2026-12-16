# Verificación antes del lanzamiento

El 16 de diciembre de 2026 el usuario pidió completar primero la experiencia local. Esta lista conserva la parte de producción de la [fase de lectura](../specs/migracion-convivencia-lectura/requirements.md). Cerrar el desarrollo local no autoriza publicar, conectar datos reales ni cambiar la fase. El despliegue requiere autorización explícita y las comprobaciones de la [guía del operador](../docs/despliegue.md). Registrar solo resultados, códigos, tiempos y conteos.

## Antes de desplegar

- [ ] Confirmar subdominio, DNS, arquitectura y configuración de Dokploy y Traefik.
- [ ] Comprobar acceso remoto de Hostinger con TLS y cuenta de solo lectura restringida a la IP de salida.
- [ ] Configurar la instancia real de Clerk, doble factor, registros de correo, roles y claves en sus gestores. Revisar Sentry y el tamaño de la base.
- [ ] Revisar exposición y dependencias de los PHP que siguen operando. Conseguir autorización para el entorno y la versión.
- [ ] Preparar imagen identificada por commit, verificar CI y ensayo aislado, y registrar el estado inicial de ambos PHP.

## Con la app en lectura y antes de anunciarla

- [ ] R27. Ejecutar `convivencia-verificar` con HTTPS y límite. Confirmar redirección, cabeceras, PostgreSQL sin exposición pública y límites de Traefik.
- [ ] Medir tiempo y memoria máxima de diez ciclos con Hostinger y memoria tras cinco minutos sin tráfico. Comprobar vigencia de la copia y alertas.
- [ ] Verificar inicio de sesión, doble factor, menú y una pantalla de cada grupo con Clerk real, sin violaciones de CSP. Medir el peso de Inicio.
- [ ] R28. Comparar Bitácora y Planificador antes, durante y después de retirar la aplicación. Verificar la retirada del subdominio, reactivar y repetir R27. Adjuntar evidencia en el [informe](impl_migracion-convivencia-lectura.md).

Conservar PHP como único escritor hasta la ventana que se acuerde para el corte. La retirada de convivencia solo aplica antes de la congelación y mientras nunca se haya activado la escritura nativa. A partir de entonces rige el [procedimiento de corte](../specs/migracion-corte/requirements.md).
