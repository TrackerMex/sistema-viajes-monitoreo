# Unión de la 15 en la 23: lista

- Commit: `5330f8a08a2f07ce6c456aafbdae7a04205b7f59` (une `1dfa716` de la 15 sobre `799a813`).
- Chocó solo `web/src/lib/auth/marco.tsx`; se quedaron las dos partes.
- Comprobado: `cargo check --tests`, `pnpm typecheck`, `pnpm lint` y 324 pruebas de Vitest de marco, campana, conversación, portal y cliente.
- La API ya se puede editar en este worktree. La web (`web/src/**`, menos `lib/api/{openapi.json,tipos.ts}`, y `web/e2e/**`) la edita el otro agente.
