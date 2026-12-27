
# De fórmulas a arreglos

> [!abstract] Idea central
> Un arreglo es, en estas notas, una tabla de números en el código: tu tipo [Matriz](31-como-encarar-la-implementacion.md). Si sabes cuántas filas y columnas tiene cada una, pasar de la fórmula al programa es casi directo.

![[Excalidraw/mapa-32-formas.excalidraw|700]]

## Del ejemplo al lote

Las fórmulas vistas procesan un ejemplo. Para procesar $m$ a la vez, se colocan uno al lado del otro como **columnas** de una matriz $X$:

$$
X = \begin{bmatrix} | & | & & | \\ \mathbf{x}_1 & \mathbf{x}_2 & \cdots & \mathbf{x}_m \\ | & | & & | \end{bmatrix}
$$

La fórmula de la capa no cambia, y cada columna del resultado corresponde a un ejemplo:

$$
Z^{(l)} = W^{(l)}A^{(l-1)} + \mathbf{b}^{(l)} \qquad\qquad A^{(0)} = X
$$

El vector $\mathbf{b}$ se suma a **cada columna**.

![[Excalidraw/formas-de-un-lote.excalidraw|650]]

## Tabla de dimensiones

| Objeto | Un ejemplo | Lote de $m$ |
|---|---|---|
| Entrada | $n_0 \times 1$ | $n_0 \times m$ |
| $W^{(l)}$ | $n_l \times n_{l-1}$ | **igual** |
| $\mathbf{b}^{(l)}$ | $n_l \times 1$ | **igual** |
| $Z^{(l)}$, $A^{(l)}$, $\Delta^{(l)}$ | $n_l \times 1$ | $n_l \times m$ |
| Etiquetas | $n_L \times 1$ | $n_L \times m$ |

Los parámetros no dependen de cuántos ejemplos proceses. $\Delta$ es la matriz que reúne los deltas de todos los ejemplos.

## Retropropagación con lotes

Son las mismas cuatro fórmulas de [retropropagación](../2-red/26-retropropagacion.md). Lo único nuevo es que cada columna es un ejemplo y que al final se promedia entre todos:

$$
\begin{aligned}
\Delta^{(L)} &= \hat{Y} - Y \\
\Delta^{(l)} &= \left(W^{(l+1)\top}\Delta^{(l+1)}\right) \odot g'(Z^{(l)}) \\
\frac{\partial J}{\partial W^{(l)}} &= \frac{1}{m}\,\Delta^{(l)}A^{(l-1)\top} \\
\frac{\partial J}{\partial \mathbf{b}^{(l)}} &= \frac{1}{m}\sum_{\text{columnas}} \Delta^{(l)}
\end{aligned}
$$

El producto $\Delta A^\top$ ya suma los aportes de todos los ejemplos. El $\frac{1}{m}$ convierte esa suma en promedio, porque el costo es un promedio.

## Los bucles y la velocidad

En lenguajes como Python hay que evitar los bucles porque son lentos. **En Rust no:** se compilan y son rápidos. Puedes escribir las operaciones con bucles comunes, igual que en la fórmula.

Conviene que los bucles por **filas** y **columnas** queden dentro del tipo Matriz. Así, el resto del programa solo recorre **capas**, **lotes** y **épocas**, y se lee casi como las fórmulas.

Dos cosas cambian mucho la velocidad:

- **Compilar con `--release`.** Sin esa opción, Rust no optimiza y el programa puede tardar muchas veces más. Para XOR da igual; para los dígitos es imprescindible.
- **El orden de los bucles en el producto matricial.** Es más rápido recorrer los números en el orden en que están guardados, fila tras fila, que ir saltando. Déjalo para cuando ya funcione.

## Trampas habituales

> [!bug] Recorrer dos listas de distinto largo
> Al recorrer dos listas a la vez con `zip`, Rust se detiene cuando termina la más corta, **sin avisar**. El resultado queda incompleto y parece correcto. Comprueba antes que tengan el mismo tamaño.

> [!bug] Dividir enteros
> Entre enteros, `1 / 2` da `0`. Convierte a `f64` **antes** de dividir. Importa en el $\frac{1}{m}$ y al dividir los píxeles por 255.

> [!bug] Restar por debajo de cero
> `usize` no admite negativos. Al recorrer las capas hacia atrás, una resta como `0 - 1` detiene el programa, y con `--release` da por defecto un número gigantesco. Recorre el rango invertido en vez de restar a mano.

> [!bug] Los dos productos
> El producto matricial y el elemento a elemento son operaciones distintas con símbolos distintos. En matrices cuadradas, confundirlos no produce ningún error visible. Dales nombres bien distintos a los dos métodos.

> [!bug] Datos por filas
> Muchos conjuntos de datos traen un ejemplo por **fila**. Con la convención de estas notas hay que trasponerlos al cargarlos. No alcanza con intercambiar los números de filas y columnas: también hay que reordenar la lista.

## Estabilidad numérica

Dos casos en los que la matemática es correcta y la computadora falla:

- **Softmax con puntajes grandes.** $e^{1000}$ excede lo que se puede representar. Solución: restar primero el máximo a todos los puntajes del ejemplo. El resultado es idéntico, porque el factor común se cancela en la división.
- **Logaritmo de cero.** Es infinito negativo. Solución simple: limitar las probabilidades a un mínimo diminuto antes del logaritmo.

## Ejercicios

> [!question]- 1. Red 784-128-10 con lotes de 64. ¿Qué forma tienen $X$, $Z^{(1)}$, $A^{(2)}$ y el gradiente de $W^{(1)}$?
> $784 \times 64$, $128 \times 64$, $10 \times 64$ y $128 \times 784$.

> [!question]- 2. ¿Sobre qué eje debe sumar 1 el resultado de softmax con esta convención?
> Sobre las clases, es decir, cada **columna** debe sumar 1. Si suman 1 las filas, normalizaste entre ejemplos.

Related: [Vectores y matrices](../1-matematica/11-vectores-y-matrices.md) · [Retropropagación](../2-red/26-retropropagacion.md) · [Verificar y depurar](33-verificar-y-depurar.md)
