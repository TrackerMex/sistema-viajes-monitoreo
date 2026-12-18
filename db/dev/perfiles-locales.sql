-- R30. El escenario de paridad ya calcula sus viajes con CURDATE() en CDMX.
-- Solo añadimos la identidad y la decisión de rol que usa la API de lectura.
BEGIN;

DO $$
BEGIN
    IF current_database() <> 'tracker_local' THEN
        RAISE EXCEPTION 'Los perfiles de prueba solo se crean en tracker_local';
    END IF;

    IF NOT EXISTS (
        SELECT FROM usuario_clientes uc
        JOIN viajes v ON v.cliente_id = uc.cliente_id
        WHERE uc.usuario_id = 4 AND uc.cliente_id = 2
          AND v.fecha_inicio = (now() AT TIME ZONE 'America/Mexico_City')::date
          AND v.eliminado_at IS NULL
    ) THEN
        RAISE EXCEPTION 'Faltan los viajes de hoy para el cliente de prueba';
    END IF;
END
$$;

INSERT INTO vinculos_clerk (usuario_id, clerk_user_id)
VALUES (2, 'user_escenario2'), (4, 'user_escenario4')
ON CONFLICT (usuario_id) DO NOTHING;

INSERT INTO decisiones_rol (usuario_id, rol, rol_legacy_al_decidir, decidido_por)
SELECT id, 'monitorista'::rol_usuario, role, 'Entorno local'
FROM usuarios
WHERE id = 2
ON CONFLICT (usuario_id) DO NOTHING;

COMMIT;
