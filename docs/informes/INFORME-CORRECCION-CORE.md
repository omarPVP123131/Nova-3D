# Corrección del core — ECS y Arena

Esta entrega corresponde a los defectos P0 reproducidos en la auditoría. No soluciona todavía todos los puntos de GPU, assets o audio.

## ECS

- `has` y `remove` comprueban la generación y si la entidad está viva antes de consultar/modificar componentes; un handle anterior no puede modificar una entidad que reutiliza su ID.
- El campo `World::entities` ahora es privado, para que el usuario no pueda hacer `world.entities.despawn()` sin limpiar componentes.
- Añadidos `World::spawn_empty()` y `World::is_alive()`. La iteración pública `World::entities()` y `World::despawn()` siguen disponibles. `Prefab` usa `spawn_empty`.
- `get_mut` y `remove` ya no crean un storage vacío cuando el tipo no existe.
- El join mutable de dos tipos usa `HashMap::get_disjoint_mut` en vez del bloque `unsafe` anterior; se conserva el no-op para tipos idénticos. No se ha ejecutado Miri ni auditado todo el proyecto en busca de UB por otros medios.

### Compatibilidad

`world.entities.spawn()` se sustituye por `world.spawn_empty()` y `world.entities.despawn(e)` por `world.despawn(e)`. Consultar si una entidad existe: `world.is_alive(e)`; iterar: `world.entities()`.

## Arena

- Alinea la dirección absoluta del slice devuelto y cuenta el padding dentro de la capacidad real.
- Acepta exclusivamente alineación distinta de cero y potencia de dos. Solicitudes inválidas, desbordadas o que no caben devuelven `None` sin modificar el offset. Antes `align=0` se trataba como 1; esto es un cambio intencional de contrato.
- La arena devuelve bytes inicializados; alineamiento no autoriza automáticamente a reinterpretarlos como tipos arbitrarios.

## Comprobaciones locales

- `cargo test --locked -j1`: 277 pruebas aprobadas (incluye 3 doctests), 3 pesadas ignoradas, Linux con Rust 1.100.1.
- `cargo test --doc`: prueba compile-fail demuestra que el campo privado no puede usarse para eludir el ciclo de vida.
- El prototipo Zombies Nova se compiló y sus 5 pruebas pasaron en un consumidor temporal que apunta a esta versión. No se modificó el ZIP anterior del juego.
- `cargo build --locked --release --bin nova3d`: aprobado; render CPU 256×192 generado. SHA-256 del PNG igual al de la captura anterior.
- 3/3 shaders validados con Naga. Esto no prueba la GPU ni la compilación GPU, que siguen pendientes. No se ha probado la ventana interactiva, ni Windows/macOS en este entorno.

## Próximos pasos

Priorizar la demo GPU real y la validación de recursos, según `AUDITORIA_Y_ROADMAP.md`. El informe anterior describe el estado anterior a estas correcciones y sirve como histórico.
