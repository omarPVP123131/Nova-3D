# Controlador plano experimental

`nova3d::flat_controller` proporciona desplazamiento horizontal independiente del backend gráfico. Es una API experimental, no sustituye ni integra el sistema general de física/ECS.

```rust
use nova3d::{flat_controller::{FlatWorld, walk_delta}, math::Vec3};

fn main() -> Result<(), &'static str> {
    let cajas = [[-1.0, 1.0, -1.0, 1.0]]; // min X, max X, min Z, max Z
    let mundo = FlatWorld::new([-4.7, 4.7, -4.7, 4.7], &cajas, 0.3)?;
    let pos = Vec3::new(0.0, 1.55, 3.0);
    let movimiento = walk_delta(0.0, 1.0, 0.0, 2.4, 1.0 / 60.0)?;
    let pos = mundo.move_center(pos, movimiento)?;
    println!("{pos:?}");
    Ok(())
}
```

El radio describe una huella **cuadrada**. Los límites son los permitidos para el centro; deben incluir la separación deseada de las paredes. Los obstáculos son rectángulos estáticos alineados con los ejes X y Z. El algoritmo barre primero X y luego Z, por lo que permite deslizarse pero no equivale a un barrido diagonal continuo. Se conserva la altura Y. El contacto exacto se admite.

Se rechazan datos no finitos, configuración inválida y posiciones iniciales fuera de los límites o dentro de un obstáculo expandido; no hay recuperación de solapamientos. No implementa gravedad, salto, pendientes ni objetos móviles. La demo limita su delta de tiempo a 0.1 segundos; `walk_delta` deja esa política al llamador. La validación recorre los obstáculos linealmente y no se ha medido la escalabilidad.
