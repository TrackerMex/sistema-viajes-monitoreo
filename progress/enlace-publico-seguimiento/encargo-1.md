# Encargo: enlace con sesión (19, parte 1)

Reglas: `encargo-comun.md`. Archivos y orden: `reparto.md`. Puedes hacer commit de tus archivos, en español, con los R-ids y la línea `Co-Authored-By` de este repositorio.

- **Publica primero el contrato y la migración.** Frenan a las otras tres partes.
- El envío usa `EnvioDeAlta`, que ya está en `api/src/routes/envio.rs`.
- La unión con la 24, la 12 y la 15 la hace el leader. Tu migración es la `0016`, aunque falten las anteriores.
- El token no aparece en eventos, recibos, trazas ni errores. R1 pide que un reintento devuelva el mismo enlace: resuelve cómo sin guardar el token en claro fuera de lo que diga el diseño, y déjalo escrito.
- R19: enviar a la papelera revoca el enlace en la misma transacción, también cuando lo hace la ruta de la 13.
- Prueba el aislamiento con clientes A y B por la API y con SQL directo como `tracker_app`, y que ningún rol de la API lea `token_hash`.

Informe: `informe-1.md`, con la tabla R-id → prueba → commit.
