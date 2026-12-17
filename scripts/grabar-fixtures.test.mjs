// Sin Docker. La frontera de la prueba son el SQL del escenario y el HTTP del PHP.
import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import * as grabador from "./grabar-fixtures.mjs";

const id = "POST bitacora:src/api/viajes.php?action=guardar_gps";
const gps = {
  caso: "admin-gps",
  usuario: "admin",
  cuerpo: { tramo_id: 12, gps_estado: [{ key: "camara", status: "ok", ok: true }] },
  tablas: ["viaje_tramos"],
};
const anonimo = { ...gps, caso: "sin-sesion", usuario: null };
const endpoint = { id, casos: [gps, anonimo] };
const usuarios = { admin: { login: "bitacora" } };
const casos = { usuarios, escrituras: [endpoint] };

test("R43: el inventario de lecturas sigue funcionando sin escrituras", () => {
  const lecturas = JSON.parse(
    readFileSync(new URL("../api/tests/fixtures/paridad/casos.json", import.meta.url), "utf8"),
  );
  delete lecturas.escrituras;
  const plan = grabador.seleccionar(lecturas, {});
  assert.deepEqual(plan.lecturas, lecturas.endpoints);
  assert.deepEqual(plan.noEndpoints, lecturas.no_endpoints);
  assert.deepEqual(plan.escrituras, []);
  assert.throws(() => grabador.seleccionar(lecturas, { modo: "escrituras" }), /sin escrituras/);
});

test("R43: selecciona un solo caso de escritura sin ejecutar lecturas ni otros archivos", () => {
  const plan = grabador.seleccionar(casos, { solo: id, caso: gps.caso });
  assert.deepEqual(plan.escrituras, [{ id, casos: [gps] }]);
  assert.deepEqual(plan.lecturas, []);
  assert.equal(plan.noEndpoints, undefined);
  assert.throws(() => grabador.seleccionar(casos, { solo: id, caso: "ausente" }), /ausente/);
  assert.throws(() => grabador.seleccionar(casos, { caso: gps.caso }), /--solo/);
});

test("R43: rechaza entradas ambiguas o inseguras antes de levantar el escenario", () => {
  for (const invalido of [
    { ...endpoint, id: "GET bitacora:health.php" },
    { ...endpoint, id: "POST bitacora:../otra.php" },
    { ...endpoint, casos: [gps, gps] },
    ...[
      { caso: "../otro" },
      { usuario: "desconocido" },
      { tablas: [] },
      { tablas: ["usuarios"] },
      { tablas: ["viajes; DROP TABLE viajes"] },
      { consulta: { action: "otra" } },
      { consulta: { _method: "DELETE" } },
      { cuerpo: { token: "no guardar" } },
    ].map((cambio) => ({ id, casos: [{ ...gps, ...cambio }] })),
  ]) {
    assert.throws(() => grabador.seleccionar({ usuarios, escrituras: [invalido] }, {}), /R43/);
  }
});

function escenario(aplicar) {
  let estado;
  const pasos = [];
  return {
    pasos,
    restaurar() {
      pasos.push("restaurar");
      estado = { viaje_tramos: [{ id: 12, gps_estado: null }], viajes: [] };
    },
    async iniciarSesion(_, nombre) {
      pasos.push(nombre);
      return "sesion-local";
    },
    sumas() {
      return Object.fromEntries(
        Object.entries(estado).map(([t, filas]) => [t, JSON.stringify(filas)]),
      );
    },
    filas(tablas) {
      pasos.push("filas");
      return Object.fromEntries(tablas.map((t) => [t, structuredClone(estado[t])]));
    },
    async grabarCaso(_, caso, { tokens }) {
      pasos.push("peticion");
      if (aplicar) aplicar(estado);
      else if (tokens.admin)
        estado.viaje_tramos[0].gps_estado = JSON.stringify(caso.cuerpo.gps_estado);
      return { respuesta: { estado: tokens.admin ? 200 : 401 }, efectos: [] };
    },
  };
}

const planificadorGPS = "PUT planificador:src/api/viajes.php?action=guardar_gps";
const horaPrevia = "2026-12-11 11:45:00";

function grabarGps(
  hora,
  { accion = planificadorGPS, cuerpo = gps.cuerpo, devuelta = hora, estado = 200 } = {},
) {
  const db = escenario();
  const fila = { id: 12, gps_timestamp: horaPrevia, updated_at: horaPrevia };
  // El tramo afectado no está en la posición de su id. La otra fila comparte
  // la misma marca anterior, que se debe seguir comparando literalmente.
  db.filas = () => ({ viaje_tramos: [{ id: 8, gps_timestamp: horaPrevia }, { ...fila }] });
  db.sumas = () => ({ viaje_tramos: JSON.stringify(fila) });
  db.grabarCaso = async () => {
    if (estado === 200) fila.gps_timestamp = hora;
    return {
      respuesta: {
        estado,
        cuerpo:
          estado === 200
            ? { ok: true, tramo: { ...fila, gps_timestamp: devuelta } }
            : { ok: false },
      },
      normalizado: [],
    };
  };
  return grabador.grabarEscritura({ id: accion }, { ...gps, cuerpo }, usuarios, db);
}

test("R43/R19: dos relojes PHP dan la misma foto solo para el GPS del tramo solicitado", async () => {
  const a = await grabarGps("2026-12-16 12:58:17");
  const b = await grabarGps("2026-12-17 00:00:02");
  assert.equal(grabador.primeraDiferencia(a, b, "$", []), null);
  assert.equal(a.respuesta.cuerpo.tramo.gps_timestamp, "<hora-php>");
  assert.equal(a.despues.viaje_tramos[1].gps_timestamp, "<hora-php>");
  assert.equal(a.antes.viaje_tramos[1].gps_timestamp, horaPrevia);
  assert.equal(a.despues.viaje_tramos[0].gps_timestamp, horaPrevia);
  assert.equal(a.despues.viaje_tramos[1].updated_at, horaPrevia);
  assert.deepEqual(a.normalizado, [
    { ruta: "$.tramo.gps_timestamp", regla: "hora-php" },
    { ruta: "$.despues.viaje_tramos[1].gps_timestamp", regla: "hora-php" },
  ]);
  b.despues.viaje_tramos[0].gps_timestamp = null;
  assert.equal(
    grabador.primeraDiferencia(a, b, "$", []),
    "$.despues.viaje_tramos[0].gps_timestamp",
  );
});

test("R43/R19: conserva NOW() de Bitácora, el sello explícito de P y los rechazos", async () => {
  const hora = "2026-12-11 12:00:00";
  for (const opciones of [{ accion: id }, { cuerpo: { ...gps.cuerpo, gps_timestamp: hora } }]) {
    const f = await grabarGps(hora, opciones);
    assert.equal(f.respuesta.cuerpo.tramo.gps_timestamp, hora);
    assert.equal(f.despues.viaje_tramos[1].gps_timestamp, hora);
    assert.deepEqual(f.normalizado, []);
  }
  const rechazo = await grabarGps(hora, { estado: 403 });
  assert.deepEqual(rechazo.despues, rechazo.antes);
  assert.deepEqual(rechazo.normalizado, []);
});

test("R43/R19: no oculta un GPS ausente, mal formado o distinto al persistido", async () => {
  await assert.rejects(grabarGps(null), /gps_timestamp/);
  await assert.rejects(grabarGps("no es una fecha"), /gps_timestamp/);
  await assert.rejects(grabarGps("2026-12-16 12:58:17", { devuelta: horaPrevia }), /gps_timestamp/);
});

test("R43: restaura y autentica por caso, registra la respuesta y las dos imágenes incluso ante rechazo", async () => {
  const db = escenario();
  const grabar = (caso) => grabador.grabarEscritura(endpoint, caso, usuarios, db);
  const primera = await grabar(gps);
  const rechazo = await grabar(anonimo);
  assert.deepEqual(db.pasos, [
    "restaurar",
    "admin",
    "filas",
    "peticion",
    "filas",
    "restaurar",
    "filas",
    "peticion",
    "filas",
  ]);
  assert.deepEqual(primera.efectos, ["viaje_tramos"]);
  assert.equal(primera.antes.viaje_tramos[0].gps_estado, null);
  assert.equal(primera.despues.viaje_tramos[0].gps_estado, JSON.stringify(gps.cuerpo.gps_estado));
  assert.equal(rechazo.respuesta.estado, 401);
  assert.deepEqual(rechazo.efectos, []);
  assert.deepEqual(rechazo.antes, primera.antes);
  assert.deepEqual(rechazo.despues, rechazo.antes);
  assert.deepEqual(await grabar(gps), primera);
  assert.equal(
    grabador.primeraDiferencia(primera, { ...primera, despues: rechazo.despues }, "$", []),
    "$.despues.viaje_tramos[0].gps_estado",
  );
});

test("R43: una tabla modificada fuera de la foto hace fallar el caso por nombre", async () => {
  await assert.rejects(
    grabador.grabarEscritura(endpoint, { ...gps, tablas: ["viajes"] }, usuarios, escenario()),
    /admin-gps.*viaje_tramos/,
  );
});

test("R43: una respuesta perdida no arrastra altas ni bajas al siguiente intento", async () => {
  let primera = true;
  const db = escenario((estado) => {
    estado.viaje_tramos.pop();
    estado.viajes.push({ id: 99 });
    if (primera) {
      primera = false;
      throw new Error("respuesta perdida");
    }
  });
  const caso = { ...gps, tablas: ["viajes", "viaje_tramos"] };
  const intentar = () => grabador.grabarEscritura(endpoint, caso, usuarios, db);
  await assert.rejects(intentar(), /respuesta perdida/);
  const foto = await intentar();
  assert.deepEqual(foto.antes, { viajes: [], viaje_tramos: [{ id: 12, gps_estado: null }] });
  assert.deepEqual(foto.despues, { viajes: [{ id: 99 }], viaje_tramos: [] });
  assert.deepEqual(foto.efectos, ["viaje_tramos", "viajes"]);
});

test("R43: extrae filas tipadas por clave compuesta sin romper texto ni confundir NULL", () => {
  const fila = { despacho_id: 12, usuario_id: 3, nota: "México\t\n\\N", vacio: null };
  const consultar = (sql, base) => {
    assert.equal(base, "bitacora_fixtures");
    if (sql.startsWith("SHOW COLUMNS")) {
      return Object.keys(fila)
        .map((k, i) => [k, "tipo", "NO", i < 2 ? "PRI" : ""].join("\t"))
        .join("\n");
    }
    assert.match(sql, /HEX\(JSON_OBJECT\(/);
    assert.match(sql, /ORDER BY `despacho_id`, `usuario_id`/);
    return Buffer.from(JSON.stringify(fila)).toString("hex") + "\n";
  };
  assert.deepEqual(grabador.filas(["despacho_lectores"], consultar), { despacho_lectores: [fila] });
  assert.throws(() => grabador.filas(["sesiones"], consultar), /R43/);
});

// migracion-administracion, R15. Las tres escrituras de src/admin/ tocan la
// tabla de credenciales: sus fotografías no llevan ni la clave ni el hash.
const alta = "POST bitacora:src/admin/cliente_usuario.php";
const casoAlta = {
  caso: "admin-alta",
  usuario: "admin",
  clave_temporal: true,
  cuerpo: { clienteNombre: "Nuevo", email: "nueva@example.com" },
  tablas: ["usuarios"],
};

test("R15 (administración): la tabla usuarios solo se fotografía en src/admin/ y sin leer el hash", () => {
  const plan = grabador.seleccionar(
    { usuarios, escrituras: [{ id: alta, casos: [casoAlta] }] },
    {},
  );
  assert.deepEqual(plan.escrituras, [{ id: alta, casos: [casoAlta] }]);
  const consultas = [];
  const consultar = (sql) => {
    consultas.push(sql);
    if (sql.startsWith("SHOW COLUMNS")) {
      return "id\tint\tNO\tPRI\npassword_hash\tvarchar\tNO\t\nnombre\tvarchar\tNO\t";
    }
    return Buffer.from(JSON.stringify({ id: 1, nombre: "Uno" })).toString("hex");
  };
  assert.deepEqual(grabador.filas(["usuarios"], consultar), {
    usuarios: [{ id: 1, nombre: "Uno" }],
  });
  assert.equal(consultas.length, 2);
  assert.ok(consultas.every((sql) => !sql.includes("password_hash")));
});

test("R15 (administración): la clave temporal no se escribe en casos.json", () => {
  for (const cuerpo of [{ passwordTemporal: "x" }, { password: "x" }]) {
    const caso = { ...casoAlta, cuerpo: { ...casoAlta.cuerpo, ...cuerpo } };
    assert.throws(
      () => grabador.seleccionar({ usuarios, escrituras: [{ id: alta, casos: [caso] }] }, {}),
      /credenciales/,
    );
  }
  // Solo las altas de src/admin/ la aceptan.
  assert.throws(
    () =>
      grabador.seleccionar(
        { usuarios, escrituras: [{ id, casos: [{ ...gps, clave_temporal: true }] }] },
        {},
      ),
    /credenciales/,
  );
});

test("R15 (administración): se envía una clave al azar y la fotografía solo dice <clave>", () => {
  const cuerpo = { clienteNombre: "Nuevo" };
  const a = grabador.conClaveTemporal(cuerpo);
  const b = grabador.conClaveTemporal(cuerpo);
  assert.deepEqual(a.registrado, { clienteNombre: "Nuevo", passwordTemporal: "<clave>" });
  assert.equal(a.enviado.clienteNombre, "Nuevo");
  assert.ok(a.enviado.passwordTemporal.length >= 20);
  assert.notEqual(a.enviado.passwordTemporal, b.enviado.passwordTemporal);
  assert.deepEqual(cuerpo, { clienteNombre: "Nuevo" });
});

test("R15 (administración): un hash en la fotografía detiene la grabación", async () => {
  const hash = ["$2y$10$", "abcdefghijklmnopqrstuv"].join("");
  const db = escenario((estado) => {
    estado.viaje_tramos[0].gps_estado = hash;
  });
  await assert.rejects(grabador.grabarEscritura(endpoint, gps, usuarios, db), (error) => {
    assert.match(error.message, /hash/);
    assert.ok(!error.message.includes(hash));
    return true;
  });
});

test("R43: reconoce las 22 escrituras de monitoreo y conserva las variantes de ambas apps", () => {
  const inventario = readFileSync(new URL("../docs/api-legacy.md", import.meta.url), "utf8");
  const escrituras = inventario
    .split("\n")
    .filter(
      (linea) =>
        linea.includes("| escritura |") && linea.includes("| migracion-escritura-monitoreo |"),
    )
    .map((linea) => ({ id: linea.split("`")[1], casos: [anonimo] }));
  assert.equal(escrituras.length, 22);
  const plan = grabador.seleccionar({ escrituras }, { modo: "escrituras" });
  assert.equal(new Set(plan.escrituras.map((e) => grabador.carpeta(e.id))).size, 22);
  assert.throws(
    () => grabador.seleccionar({ endpoints: [{ ...endpoint, tipo: "lectura" }] }, {}),
    /R43/,
  );
});

test("R43: --verificar acota los faltantes al caso o endpoint seleccionado", () => {
  const raiz = fileURLToPath(new URL("../api/tests/fixtures/paridad/", import.meta.url));
  const vacia = raiz + "sin-fotografias";
  const solo = "GET bitacora:health.php";
  assert.deepEqual(grabador.comparar(raiz, vacia, { solo, caso: "admin" }), [
    "bitacora/health/GET/admin.json: no se regrabó",
  ]);
  const todas = grabador.comparar(vacia, raiz, { solo });
  assert.ok(todas.length > 1);
  assert.ok(
    todas.every((d) => d.startsWith("bitacora/health/GET/") && d.endsWith(": no está versionada")),
  );
});

test("R43: falla sin grabar si las sumas faltan o un campo puede filtrar un JWT", async () => {
  const db = escenario();
  db.sumas = () => ({ viaje_tramos: "NULL" });
  await assert.rejects(grabador.grabarEscritura(endpoint, gps, usuarios, db), /CHECKSUM/);
  assert.ok(!db.pasos.includes("peticion"));
  const conToken = { ...gps, cuerpo: { nota: "eyJabc.def.ghi" } };
  assert.throws(
    () => grabador.seleccionar({ usuarios, escrituras: [{ id, casos: [conToken] }] }, {}),
    /R43/,
  );
});

const corregir = "PUT planificador:src/api/viajes.php?action=actualizar_despacho";
const correccion = {
  caso: "editor-corrige",
  usuario: "admin",
  cuerpo: { despacho_id: 14, destino: "Patio nuevo" },
  tablas: ["despachos"],
  capturado_hoy: 14,
};

test("R45: capturado_hoy exige un despacho y la tabla que lo muestra", () => {
  const elegir = (cambio) => ({
    usuarios,
    escrituras: [{ id: corregir, casos: [{ ...correccion, ...cambio }] }],
  });
  assert.equal(grabador.seleccionar(elegir({}), {}).escrituras.length, 1);
  for (const cambio of [
    { capturado_hoy: 0 },
    { capturado_hoy: "14; DROP TABLE despachos" },
    { tablas: ["viajes"] },
  ]) {
    assert.throws(() => grabador.seleccionar(elegir(cambio), {}), /R43.*capturado_hoy/);
  }
});

test("R45: marca el despacho con el día de PHP en Ciudad de México, sin tocar updated_at", () => {
  const consultas = [];
  grabador.marcarCapturadoHoy(14, new Date("2026-12-17T05:30:00Z"), (texto, base) =>
    consultas.push([texto, base]),
  );
  assert.deepEqual(consultas, [
    [
      "UPDATE despachos SET planificador_creado_at = '2026-12-16 10:00:00', " +
        "updated_at = updated_at WHERE id = 14;",
      "bitacora_fixtures",
    ],
  ]);
});

test("R45: la marca se aplica antes de la primera imagen y no cambia la foto entre días", async () => {
  const grabarEn = (dia) => {
    const pasos = [];
    const filas = [
      { id: 12, planificador_creado_at: null },
      { id: 14, planificador_creado_at: "2026-12-11 10:00:00" },
    ];
    const db = {
      restaurar: () => pasos.push("restaurar"),
      marcarCapturadoHoy: (id) => {
        pasos.push(`marcar-${id}`);
        filas[1].planificador_creado_at = `${dia} 10:00:00`;
      },
      iniciarSesion: async () => "sesion-local",
      sumas: () => ({ despachos: JSON.stringify(filas) }),
      filas: () => {
        pasos.push("filas");
        return { despachos: structuredClone(filas) };
      },
      grabarCaso: async () => {
        filas[1].destino = "Patio nuevo";
        return { respuesta: { estado: 200 }, normalizado: [] };
      },
    };
    return grabador
      .grabarEscritura({ id: corregir }, correccion, usuarios, db)
      .then((foto) => ({ foto, pasos }));
  };
  const a = await grabarEn("2026-12-16");
  const b = await grabarEn("2027-01-04");
  assert.deepEqual(a.pasos, ["restaurar", "marcar-14", "filas", "filas"]);
  assert.deepEqual(a.foto, b.foto);
  assert.equal(a.foto.antes.despachos[1].planificador_creado_at, "<hora-php>");
  assert.equal(a.foto.despues.despachos[1].planificador_creado_at, "<hora-php>");
  assert.equal(a.foto.despues.despachos[0].planificador_creado_at, null);
  assert.equal(a.foto.despues.despachos[1].destino, "Patio nuevo");
  assert.deepEqual(
    a.foto.normalizado.map((n) => n.ruta),
    [
      "$.antes.despachos[1].planificador_creado_at",
      "$.despues.despachos[1].planificador_creado_at",
    ],
  );
});

test("R45: el uniqid() de una ruta oculta nueva no cambia la foto; las demás se conservan", async () => {
  const id = "DELETE planificador:src/api/viajes.php?action=ocultar_ruta_historial";
  const grabarCon = (sufijo) => {
    const filas = [{ id: 3, etiqueta: "AGS-LEO (oculta)" }];
    return grabador.grabarEscritura(
      { id },
      { caso: "editor", usuario: "admin", cuerpo: {}, tablas: ["tramos_catalogo"] },
      usuarios,
      {
        restaurar() {},
        iniciarSesion: async () => "sesion-local",
        sumas: () => ({ tramos_catalogo: JSON.stringify(filas) }),
        filas: () => ({ tramos_catalogo: structuredClone(filas) }),
        grabarCaso: async () => {
          filas.push({ id: 5, etiqueta: `A -> B${sufijo}` });
          return { respuesta: { estado: 200 }, normalizado: [] };
        },
      },
    );
  };
  const a = await grabarCon(" (oculta 6941f0a1b2c3d)");
  assert.deepEqual(a, await grabarCon(" (oculta 0123456789abc)"));
  assert.equal(a.despues.tramos_catalogo[0].etiqueta, "AGS-LEO (oculta)");
  assert.equal(a.despues.tramos_catalogo[1].etiqueta, "A -> B (oculta <uniqid>)");
  assert.deepEqual(a.normalizado, [
    { ruta: "$.despues.tramos_catalogo[1].etiqueta", regla: "uniqid" },
  ]);
  await assert.rejects(grabarCon(""), /R45/);
});
