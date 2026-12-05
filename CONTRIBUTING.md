# Contribuir a Nova 3D

Antes de modificar una función, explica el objetivo y añade pruebas que comprueben el cambio y sus límites. Para cambios visuales, comprueba tanto CPU como GPU cuando sea posible, documenta el adaptador y distingue GPU física de renderizado software. No actualices una imagen de referencia solamente para que pase una prueba.

Comandos básicos:

```sh
cargo test --locked -j1
cargo test --locked -j1 --no-default-features
cargo test --locked -j1 --features gpu
```

La feature `audio` necesita las bibliotecas de desarrollo de audio de la plataforma. Hay pruebas ignoradas que requieren condiciones adicionales; ver [pruebas](docs/TESTING.md). No incluyas compilaciones, datos privados, credenciales ni archivos generados innecesarios en una contribución. Antes de incorporar contenido externo, verifica su licencia y procedencia.
