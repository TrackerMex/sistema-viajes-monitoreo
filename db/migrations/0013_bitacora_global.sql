-- pantalla-bitacora R14. El desempate por id es el mismo en todas las páginas.
CREATE INDEX idx_bitacora_eventos_instante
    ON bitacora_eventos (instante DESC, id DESC);
CREATE INDEX idx_bitacora_eventos_cliente
    ON bitacora_eventos (cliente_id, instante DESC, id DESC);
CREATE INDEX idx_bitacora_eventos_actor
    ON bitacora_eventos (actor_id, instante DESC, id DESC);
CREATE INDEX idx_bitacora_eventos_accion
    ON bitacora_eventos (accion, instante DESC, id DESC);

-- LIKE '%…%' no tiene prefijo fijo. Se filtra sobre las claves de la página
-- con el folio incluido, sin cargar los JSON ni recorrer eventos sin folio.
CREATE INDEX idx_bitacora_eventos_folio
    ON bitacora_eventos (instante DESC, id DESC) INCLUDE (folio)
    WHERE folio IS NOT NULL;
