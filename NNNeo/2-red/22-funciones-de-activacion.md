
# Funciones de activación

> [!abstract] Idea central
> Es una regla que convierte el total de la neurona en su respuesta. Entra un número, sale otro.

![[Excalidraw/mapa-22-funciones-de-activacion.excalidraw|700]]

## Qué hace, paso a paso

Una neurona trabaja en dos tiempos:

1. **Suma** todo lo que le llega. El total, $z$, puede ser cualquier número: $-50$, $0.3$, $200$.
2. **Pasa ese total por la activación**, que le dice qué responder. La respuesta es $a$.

La activación no aprende ni tiene pesos. Es siempre la misma regla, como una tabla de conversión:

| Si el total $z$ es... | Sigmoide responde | ReLU responde |
|---|---|---|
| −2 | 0.12 | 0 |
| 0 | 0.5 | 0 |
| 2 | 0.88 | 2 |
| 4 | 0.98 | 4 |

- **Sigmoide** contesta "¿qué tan seguro estás?" con un número entre 0 y 1. Total muy negativo: casi 0. Total muy positivo: casi 1.
- **ReLU** es más simple todavía: si el total es negativo responde 0, y si no, lo deja como está.

El gráfico de una activación es esa misma tabla, dibujada:

![[Excalidraw/como-leer-una-activacion.excalidraw|750]]

## Para qué sirve

Supón que quieres medir qué tan incómoda es una temperatura. A 20° estás bien; a 10° tienes frío y a 30°, calor. El resultado tiene forma de V: baja y después sube.

Multiplicar y sumar solo produce líneas rectas, y una recta no puede bajar y después subir. Pero dos neuronas con ReLU sí pueden:

- **Neurona calor:** su total es temperatura − 20.
- **Neurona frío:** su total es 20 − temperatura.

| Temperatura | Calor: total → ReLU | Frío: total → ReLU | Suma |
|---|---|---|---|
| 10° | −10 → 0 | 10 → 10 | **10** |
| 20° | 0 → 0 | 0 → 0 | **0** |
| 30° | 10 → 10 | −10 → 0 | **10** |

![[Excalidraw/por-que-hace-falta-la-activacion.excalidraw|750]]

Ahora quita ReLU y suma los totales directamente: $-10 + 10 = 0$, $0 + 0 = 0$, $10 - 10 = 0$. Siempre da 0 y la red no distingue nada.

**La clave es que cada neurona puede callarse cuando no le toca.** Con muchas neuronas se arman muchos quiebres, y con ellos cualquier forma complicada.

A esto se le llama **no linealidad**: que el gráfico no sea una sola línea recta.

> [!info]- La misma idea con matrices: por qué cien capas sin activación valen como una
> Dos capas seguidas, sin activación en el medio:
>
> $$W_2(W_1\mathbf{x} + \mathbf{b}_1) + \mathbf{b}_2 = (W_2W_1)\mathbf{x} + (W_2\mathbf{b}_1 + \mathbf{b}_2)$$
>
> El resultado es otra vez "matriz por $\mathbf{x}$ más vector", es decir, una sola capa. Es como multiplicar por 2 y después por 3: da lo mismo multiplicar una vez por 6.

## Las principales

La primera fórmula se usa en la ida. La derivada se usa en la vuelta: dice **cuánto cambia la respuesta si el total se mueve un poquito**, o sea, qué tan empinada es la curva en ese punto.

| Nombre | Fórmula | Rango | Derivada |
|---|---|---|---|
| Sigmoide | $\sigma(z) = \frac{1}{1+e^{-z}}$ | 0 a 1 | $\sigma(z)(1-\sigma(z))$ |
| Tanh | $\frac{e^z - e^{-z}}{e^z + e^{-z}}$ | −1 a 1 | $1 - \tanh^2(z)$ |
| ReLU | $\max(0, z)$ | 0 a infinito | 1 si $z>0$; 0 si $z<0$ |

![[Excalidraw/funciones-de-activacion.excalidraw|750]]

En $z = 0$, ReLU no tiene derivada. En la práctica se elige un valor, normalmente 0, y funciona bien.

> [!tip] Un atajo útil
> La derivada de la sigmoide se escribe con su propia salida. Si ya calculaste $a = \sigma(z)$, la derivada es $a(1-a)$, sin volver a usar exponenciales.

## El gradiente que se desvanece

En un teléfono descompuesto, el mensaje se debilita un poco en cada persona. Con los avisos de error que viajan hacia atrás puede pasar lo mismo: a las primeras capas les llega casi nada.

Con números: la derivada de la sigmoide vale como máximo $0.25$, en $z = 0$, y se acerca a cero cuando $z$ es muy grande o muy negativo.

Al retroceder por la red, esas derivadas se multiplican. Tras 5 capas, queda como mucho $0.25^5 \approx 0.001$, una milésima del aviso original. Si los pesos no lo compensan, las primeras capas casi no aprenden.

ReLU alivia el problema porque su derivada es 1 en toda la zona positiva. Su defecto es otro: si $z$ es negativo para todos los datos, la derivada es siempre 0 y la neurona deja de aprender. Se la llama **neurona muerta**.

## Cuál usar

| Lugar | Tarea | Elección inicial |
|---|---|---|
| Capas ocultas | Cualquiera | ReLU |
| Salida | Sí o no | Sigmoide |
| Salida | Una entre varias clases | [Softmax](../1-matematica/15-probabilidad-y-logaritmos.md) |
| Salida | Predecir una cantidad | Ninguna |

Para los primeros ejemplos pequeños se usa sigmoide también en la capa oculta: es suave y fácil de seguir a mano.

## Ejercicios

> [!question]- 1. ¿Cuánto vale la derivada de la sigmoide en $z = 0$?
> $\sigma(0) = 0.5$, entonces $0.5 \cdot 0.5 = 0.25$.

> [!question]- 2. Aplica ReLU a $(-2, 0.5, 3)$ y da también sus derivadas
> Salida: $(0, 0.5, 3)$. Derivadas: $(0, 1, 1)$.

> [!question]- 3. ¿Por qué no conviene ReLU en la salida si quieres una probabilidad?
> Porque puede dar valores mayores que 1.

Related: [La neurona](21-la-neurona.md) · [Regla de la cadena](../1-matematica/14-regla-de-la-cadena.md) · [Inicialización](28-inicializacion.md)
