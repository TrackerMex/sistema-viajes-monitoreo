# Convivencia en solo lectura

```mermaid
flowchart LR
    usuarios[Usuarios] -->|HTTPS| proxy[Traefik]
    usuarios -->|Inicio de sesión| clerk[Clerk]
    subgraph dokploy[Dokploy]
        proxy -->|Puerto interno 8080| api[Servidor Axum y web]
        api -->|Rol de API y RLS| pg[(PostgreSQL y PostGIS)]
        proceso[Refresco] -->|Migraciones y copia| pg
    end
    php[Bitácora y Planificador PHP] -->|Escrituras hasta el corte| maria[(MariaDB en Hostinger)]
    proceso -->|TLS y solo SELECT| maria
    proceso -->|Sincronización| clerk
    api -->|JWKS| clerk
    proceso -. Alertas .-> sentry[Sentry]
    api -. Alertas .-> sentry
```

El servidor y el refresco comparten imagen y usan credenciales distintas.
Solo el servidor recibe tráfico de Traefik. El refresco conserva el bloqueo
de fase durante cada importación o sincronización. La fase se consulta en
`GET /api/v2/fase`. Ver el [procedimiento de operación](../despliegue.md).
