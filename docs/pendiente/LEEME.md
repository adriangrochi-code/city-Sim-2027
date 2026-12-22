# Trabajo pausado (2026-12-22)

Parches sobre el commit `2b5b791` (v0.13.1). **Sin verificar y sin unir a la build.**

- `epoca3.patch`: resto de la época 3 (tranvías y trenes como agentes, servicios, puerto por
  fases, acontecimientos, paso a la época 4). El último commit es un guardado a medias.
  Va a chocar con la época 4 en `city/epocas/mod.rs` y `tests.rs`.
- `chicos.patch`: pendientes chicos (delito y reclamos, lavanderas, rejas, cancel, rampas,
  postas y diligencias, paisaje por períodos, escala del reloj). Falta su informe final.

Para retomar: `git worktree add ../wip 2b5b791 && cd ../wip && git am ../city-Sim-2027/docs/pendiente/epoca3.patch`
