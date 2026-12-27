
# Cómo encarar la implementación

> [!abstract] Idea central
> Construye piezas pequeñas, comprueba cada una con un resultado que ya conozcas y recién entonces únelas.

![[Excalidraw/mapa-31-piezas-del-programa.excalidraw|700]]

## Herramientas

Estas notas usan **Rust**. No trae matrices incorporadas, así que también construirás esa pieza. Es más trabajo que en otros lenguajes, pero al terminar no quedará nada escondido.

| Para qué                             | Qué usar                                                                                                     |
| ------------------------------------ | ------------------------------------------------------------------------------------------------------------ |
| Crear, ejecutar y probar el proyecto | Cargo, que se instala junto con Rust                                                                         |
| Matrices                             | un tipo propio, hecho por ti                                                                                 |
| Números al azar                      | [rand](https://docs.rs/rand) y [rand_distr](https://docs.rs/rand_distr) (agrega la distribución normal)      |
| Gráficos                             | guardar los valores en un archivo CSV y abrirlo en una planilla, o usar [plotters](https://docs.rs/plotters) |

En Rust, las librerías se llaman *crates* y se agregan como dependencias del proyecto.

**No uses todavía** crates de aprendizaje automático, como `burn`, `candle` o `tch`: calculan los gradientes por ti, y eso es justo lo que quieres aprender.

> [!tip] ¿Y `ndarray`?
> [ndarray](https://docs.rs/ndarray) es una librería de matrices ya hecha. Puedes pasarte a ella cuando la tuya funcione. Al principio conviene la propia: es corta y te obliga a entender las dimensiones.

### Qué necesitas saber de Rust

Los capítulos son los del [libro de Rust en español](https://book.rustlang-es.org/):

- [ ] Instalarlo y crear un proyecto con Cargo (capítulo 1)
- [ ] Variables, `mut`, tipos numéricos, funciones y bucles (capítulo 3)
- [ ] Propiedad y préstamos: cuándo un valor se entrega y cuándo solo se presta (capítulo 4)
- [ ] Structs y métodos (capítulo 5). Recién para el Proyecto 2
- [ ] Vectores: `Vec<f64>` (sección 8.1)
- [ ] Pruebas automáticas (capítulo 11)

Con los capítulos 1, 3 y 4, la sección 8.1 y lo básico de pruebas ya puedes hacer el Proyecto 1. No hacen falta traits propios, tiempos de vida explícitos, hilos ni macros.

### Tu tipo Matriz

Lo necesitas a partir del Proyecto 2. Guarda tres cosas: la cantidad de filas, la de columnas y todos los números seguidos en una sola lista, fila tras fila.

Como la lista es una sola, hay que saber dónde quedó cada número: **posición = fila × cantidad de columnas + columna**, contando desde cero.

Estas son las operaciones que necesita:

- [ ] Crear una matriz de ceros y otra a partir de una lista de valores
- [ ] Leer y modificar un elemento
- [ ] Producto matricial
- [ ] Producto elemento a elemento
- [ ] Trasponer
- [ ] Sumar y restar matrices del mismo tamaño
- [ ] Multiplicar todo por un número
- [ ] Aplicar una función a cada elemento (para las activaciones)
- [ ] Sumarle una columna a todas las columnas (para el sesgo)
- [ ] Sumar las columnas entre sí (para el gradiente del sesgo)

Prueba cada una con los ejemplos de [vectores y matrices](../1-matematica/11-vectores-y-matrices.md).

> [!important] Que la matriz se defienda sola
> Cada operación debe comprobar primero que las dimensiones encajen y, si no, detener el programa con un mensaje que muestre ambos tamaños. Rust no lo hará por ti: para el compilador, una matriz de $3 \times 2$ y otra de $2 \times 3$ son del mismo tipo.

## Las piezas

Cada una puede ser una función:

| Pieza | Recibe | Devuelve | Teoría |
|---|---|---|---|
| Inicializar | tamaños de las capas | pesos y sesgos | [Inicialización](../2-red/28-inicializacion.md) |
| Activación | $z$ | $a$ | [Activaciones](../2-red/22-funciones-de-activacion.md) |
| Derivada de la activación | $z$ o $a$ | $g'(z)$ | [Activaciones](../2-red/22-funciones-de-activacion.md) |
| Adelante | entradas, parámetros | predicción y valores intermedios | [Propagación](../2-red/23-propagacion-hacia-adelante.md) |
| Pérdida | predicción, etiqueta | un número | [Pérdida](../2-red/24-funcion-de-perdida.md) |
| Atrás | valores intermedios, etiqueta, parámetros | gradientes | [Retropropagación](../2-red/26-retropropagacion.md) |
| Actualizar | parámetros, gradientes, $\eta$ | parámetros nuevos | [Descenso](../2-red/25-descenso-de-gradiente.md) |

El **entrenamiento** es un bucle que llama a adelante, pérdida, atrás y actualizar, en ese orden.

```mermaid
flowchart LR
    I[Inicializar] -->|"parámetros"| A[Adelante]
    X[(Datos)] -->|"entradas"| A
    A -->|"predicción"| P[Pérdida]
    X -->|"etiquetas"| P
    X -->|"etiquetas"| T[Atrás]
    A -->|"valores guardados"| T
    T -->|"gradientes"| U[Actualizar]
    U -->|"parámetros nuevos"| A
    class X azul
    class I naranja
    class A amarillo
    class P,T rojo
    class U verde
```

## Método de trabajo

Para cada pieza:

1. Escribe en papel qué recibe, qué devuelve y con qué dimensiones.
2. Resuelve un caso pequeño a mano.
3. Prográmala.
4. Compárala con tu resultado en una prueba automática, que se ejecuta con `cargo test`.
5. Avanza solo cuando coincida.

> [!warning] El error más costoso
> Escribir todo de una vez y ejecutarlo al final. Una red con un error a menudo **no falla**: funciona, pero aprende mal. Encontrar la causa entre cien líneas sin probar es muy difícil.

> [!tip] Comparar decimales
> No compruebes si dos `f64` son exactamente iguales: los redondeos los hacen diferir en los últimos dígitos. Comprueba que la diferencia, sin signo, sea menor que un margen, por ejemplo $0.0001$.

## Si el compilador no te deja

Al principio Rust rechaza muchos programas. Lee el mensaje completo: suele señalar el lugar y sugerir un arreglo. Los casos más comunes aquí:

- **Usaste un valor que ya habías entregado.** Haz que la función lo reciba prestado (`&`) si solo necesita leerlo.
- **Quieres modificar algo mientras otra parte lo lee.** Calcula primero todos los gradientes, guárdalos y recién después corrige los pesos. Es justo el orden que pide la [retropropagación](../2-red/26-retropropagacion.md).
- **Mezclaste tipos de números.** Las cantidades suelen ser `usize` y los cálculos, `f64`. Hay que convertir de forma explícita.

Copiar una matriz con `clone` para salir del paso está bien. Primero que funcione, después que sea rápido.

## Cómo pedir ayuda sin perder el aprendizaje

Cuando te trabes, describe qué esperabas, qué obtuviste y qué comprobaste. Pide primero una pista o una pregunta que te oriente, no la solución.

Related: [De fórmulas a arreglos](32-de-formulas-a-arreglos.md) · [Verificar y depurar](33-verificar-y-depurar.md) · [Proyecto 1](34-proyecto-una-neurona.md)
