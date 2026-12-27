
# Gradiente

> [!abstract] Idea central
> Si hay muchas perillas, hay una derivada para cada una. El gradiente es la lista con todas ellas.

![[Excalidraw/mapa-13-gradiente.excalidraw|700]]

## Derivada parcial

El error de una red depende de miles de perillas a la vez. Para saber qué hace una, se mueve solo esa y se dejan **quietas las demás**. Eso es una derivada parcial: una derivada común, de una perilla por vez.

Al hacer la cuenta, las otras variables se tratan como si fueran números fijos. Por ejemplo:

$$
f(w_1, w_2) = w_1^2 + 3w_1w_2
$$

- Respecto de $w_1$ ($w_2$ es constante): $\frac{\partial f}{\partial w_1} = 2w_1 + 3w_2$
- Respecto de $w_2$ ($w_1$ es constante): $\frac{\partial f}{\partial w_2} = 3w_1$

El término $w_1^2$ desaparece en la segunda porque no contiene a $w_2$.

## El gradiente

Es la lista que reúne todas las parciales. El símbolo $\nabla$ se lee "gradiente de":

$$
\nabla f = \begin{bmatrix} 2w_1 + 3w_2 \\ 3w_1 \end{bmatrix}
$$

En el punto $(1, 2)$ vale $(8, 3)$. Allí, un pequeño cambio en $w_1$ afecta más al resultado que el mismo cambio en $w_2$.

## Cómo imaginarlo

Imagina que estás en una montaña con niebla. Solo puedes sentir la inclinación del suelo bajo tus pies:

- El **gradiente** apunta cuesta arriba, por la pendiente más empinada.
- El **gradiente cambiado de signo** apunta cuesta abajo.
- La altura es la pérdida y tu posición son los parámetros.

El dibujo muestra esa montaña desde arriba, como un mapa con curvas de nivel. Usa la función de los ejercicios de esta nota:

![[Excalidraw/descenso-en-el-mapa.excalidraw|600]]

> [!warning] El gradiente solo conoce el lugar donde estás
> Indica la inclinación bajo tus pies, no dónde queda el valle. Por eso se avanza con pasos pequeños y se recalcula en cada uno.

## Forma del gradiente

Hay una derivada por parámetro. Entonces el gradiente respecto de una matriz $W$ de $3 \times 2$ es otra matriz de $3 \times 2$.

**Siempre tiene la misma forma que aquello respecto de lo cual se deriva.** Es una comprobación muy útil al programar.

## Ejercicios

Usa $f(w_1, w_2) = (w_1 - 1)^2 + 2w_2^2$.

> [!question]- 1. Calcula el gradiente en $(3, 1)$
> Las parciales son $2(w_1 - 1)$ y $4w_2$. En $(3, 1)$: $\nabla f = (4, 4)$.

> [!question]- 2. Réstale al punto $0.1$ veces el gradiente. ¿Bajó $f$?
> El nuevo punto es $(3 - 0.4,\ 1 - 0.4) = (2.6,\ 0.6)$. Antes: $f = 4 + 2 = 6$. Ahora: $f = 2.56 + 0.72 = 3.28$. Sí, bajó.

> [!question]- 3. ¿En qué punto el gradiente es cero?
> En $(1, 0)$, que es el mínimo de esta función.

Related: [Derivadas](12-derivadas.md) · [Descenso de gradiente](../2-red/25-descenso-de-gradiente.md)
