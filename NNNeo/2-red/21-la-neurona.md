
# La neurona

> [!abstract] Idea central
> Una neurona junta lo que recibe, dándole más importancia a unas cosas que a otras, y responde con un solo número.

![[Excalidraw/mapa-21-la-neurona.excalidraw|700]]

## Un ejemplo cotidiano

Decides si salir a caminar. Que haya sol suma mucho, que estés cansado resta y que sea feriado suma un poco. Además tienes una tendencia propia: hay gente que sale casi siempre y gente que casi nunca.

- Lo que miras (sol, cansancio, feriado) son las **entradas**.
- Cuánto te importa cada cosa son los **pesos**. Los que restan son negativos.
- Tu tendencia propia es el **sesgo**.

## Los dos pasos

$$
z = \mathbf{w} \cdot \mathbf{x} + b \qquad\qquad a = g(z)
$$

1. **Suma** $z$: cada entrada por su peso, todo sumado, más el sesgo.
2. **Activación** $a$: ese número pasa por una función $g$, que lo convierte en la respuesta de la neurona.

## Qué es cada símbolo

| Símbolo | Se llama | Qué es | De dónde sale |
|---|---|---|---|
| $\mathbf{x}$ | entradas | los números que recibe la neurona | de los datos o de la capa anterior |
| $\mathbf{w}$ | pesos | cuánto importa cada entrada; hay uno por conexión | los aprende la red |
| $b$ | sesgo | un número fijo que se suma siempre; hay uno por neurona | lo aprende la red |
| $z$ | suma | el total, antes de convertirlo en respuesta | se calcula |
| $g$ | función de activación | la regla que convierte $z$ en la respuesta | la eliges tú al diseñar la red |
| $a$ | activación | la respuesta de la neurona | se calcula |

La letra en negrita indica una **lista** de números. El punto de $\mathbf{w} \cdot \mathbf{x}$ quiere decir "multiplica cada entrada por su peso y suma todo". Con dos entradas, la fórmula completa es:

$$
z = w_1 x_1 + w_2 x_2 + b
$$

Este es su lugar en la red. Los círculos son neuronas y las líneas son pesos:

![[Excalidraw/partes-de-una-neurona.excalidraw|750]]

- **Dentro de cada círculo** está su activación $a$. En los de la entrada están los datos.
- **Sobre cada línea** hay un peso $w$. Verde si es positivo, rojo si es negativo, y más gruesa cuanto más influye.
- **$b$ y $z$ no se ven** al mirar la red desde afuera: están dentro de la neurona.
- **La $a$ de esta neurona es una $x$ para la siguiente.** Así se encadenan las capas.

## Ejemplo

Estas son las cuentas del dibujo. Con $\mathbf{w} = (2, -1)$, $b = 0.5$, $\mathbf{x} = (1, 3)$ y la función sigmoide $\sigma$, que lleva cualquier número al intervalo entre 0 y 1:

- $z = 2 \cdot 1 + (-1) \cdot 3 + 0.5 = -0.5$
- $a = \sigma(-0.5) \approx 0.378$

![[Excalidraw/neurona.excalidraw|700]]

Si la salida representa la probabilidad de "sí", esta neurona se inclina por el "no".

## Cómo afecta cada cosa a la red

Partimos del ejemplo, que da $z = -0.5$ y $a = 0.378$, y cambiamos **una sola cosa** por vez:

| Cambio                         | Nueva $z$ | Nueva $a$ | Qué pasó                                              |
| ------------------------------ | --------- | --------- | ----------------------------------------------------- |
| El peso $w_1$ sube de 2 a 3    | 0.5       | 0.622     | La primera entrada importa más y empuja hacia arriba  |
| El peso $w_2$ pasa de −1 a 0   | 2.5       | 0.924     | La segunda entrada se ignora y deja de frenar         |
| La entrada $x_2$ baja de 3 a 0 | 2.5       | 0.924     | Mismo efecto, pero porque cambió el dato              |
| El sesgo $b$ sube de 0.5 a 2.5 | 1.5       | 0.818     | Todo se corre hacia el "sí", sea cual sea la entrada  |
| $g$ pasa de sigmoide a ReLU    | −0.5      | 0         | La suma es la misma, pero se convierte de otra manera |

Como la salida $a$ alimenta a la capa siguiente, cualquiera de estos cambios se propaga hasta la respuesta final. Por eso un solo peso puede mejorar o empeorar toda la red.

Al **entrenar** solo se mueven $\mathbf{w}$ y $b$. Los datos no se tocan, $g$ queda fija, y $z$ y $a$ cambian como consecuencia.

En resumen:

- **Pesos:** definen qué entradas importan y en qué sentido.
- **Sesgo:** decide qué tan fácil es que la neurona diga "sí". Sin él, con todas las entradas en cero, $z$ sería siempre cero, sin importar los pesos.

## Qué puede decidir una neurona

Con dos entradas, $w_1x_1 + w_2x_2 + b = 0$ es la ecuación de una **recta**. De un lado $z$ es positivo y del otro, negativo. Los pesos fijan la orientación de la recta y el sesgo la desplaza.

Por lo tanto, una neurona solo separa grupos que se puedan dividir con una recta.

## El límite: XOR

XOR vale 1 cuando las entradas son **distintas**:

| $x_1$ | $x_2$ | XOR |
|---|---|---|
| 0 | 0 | 0 |
| 0 | 1 | 1 |
| 1 | 0 | 1 |
| 1 | 1 | 0 |

![[Excalidraw/or-y-xor.excalidraw|700]]

En XOR, los unos quedan en una diagonal y los ceros en la otra. Ninguna recta los separa, así que una sola neurona no puede resolverlo. Hacen falta más, organizadas en capas.

## Ejercicios

Considera que la respuesta es 1 si $z > 0$ y 0 en caso contrario.

> [!question]- 1. Encuentra pesos y sesgo para que la neurona calcule AND (1 solo si ambas entradas son 1)
> Una solución: $w_1 = w_2 = 1$, $b = -1.5$. Solo $(1, 1)$ da un valor positivo: $0.5$.

> [!question]- 2. Ahora para OR (1 si al menos una entrada es 1)
> Una solución: $w_1 = w_2 = 1$, $b = -0.5$. Lo único que cambió fue el umbral.

> [!question]- 3. ¿Cuántos parámetros tiene una neurona con 784 entradas?
> $784$ pesos y $1$ sesgo: $785$.

Related: [Vectores y matrices](../1-matematica/11-vectores-y-matrices.md) · [Funciones de activación](22-funciones-de-activacion.md) · [Proyecto 1](../3-codigo/34-proyecto-una-neurona.md)
