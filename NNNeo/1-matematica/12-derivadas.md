
# Derivadas

> [!abstract] Idea central
> La derivada responde: si muevo un poquito la entrada, ¿cuánto y hacia dónde se mueve el resultado?

![[Excalidraw/mapa-12-derivadas.excalidraw|700]]

## Por qué la necesitamos

Piensa en la perilla de la ducha: la giras un poco, sientes si el agua sale más caliente o más fría, y así sabes hacia dónde seguir. La derivada es esa prueba, hecha con números.

Para corregir un peso hay que saber si conviene subirlo o bajarlo. La derivada de la pérdida respecto de ese peso da esa información.

## La idea con números

Sea $f(x) = x^2$, en $x = 3$:

- $f(3) = 9$
- $f(3.01) = 9.0601$

La entrada subió $0.01$ y la salida subió $0.0601$, unas **6 veces** más. La derivada de $x^2$ en $x = 3$ es exactamente 6. La pequeña diferencia desaparece cuanto más chico es el movimiento. Con símbolos se escribe así:

$$
\frac{df}{dx} = \lim_{h \to 0} \frac{f(x+h) - f(x)}{h}
$$

En palabras: **cuánto cambió el resultado, dividido por cuánto moví la entrada**, con un movimiento diminuto. El "lim" solo dice eso último: que $h$ es casi cero.

## Cómo leer el resultado

| Derivada | Si aumento $x$ un poco... | Para reducir $f$ conviene... |
|---|---|---|
| Positiva | $f$ sube | bajar $x$ |
| Negativa | $f$ baja | subir $x$ |
| Cero | $f$ casi no cambia | nada: el terreno es plano ahí |

![[Excalidraw/derivada-como-pendiente.excalidraw|600]]

Para reducir $f$ siempre hay que moverse **en contra del signo de la derivada**. De ahí sale el [descenso de gradiente](../2-red/25-descenso-de-gradiente.md).

## Reglas que vas a usar

| Función | Derivada |
|---|---|
| constante $c$ | $0$ |
| $x$ | $1$ |
| $x^n$ | $n\,x^{n-1}$ |
| $c \cdot f(x)$ | $c \cdot f'(x)$ |
| $f(x) + h(x)$ | $f'(x) + h'(x)$ |
| $e^x$ | $e^x$ |
| $\ln x$ | $\frac{1}{x}$ |

Falta una, la [regla de la cadena](14-regla-de-la-cadena.md), que tiene su propia nota.

**Ejemplo:** la derivada de $3x^2 + 5x + 7$ es $6x + 5$. El 7 desaparece porque una constante no cambia.

> [!tip] Comprobar una derivada sin saber derivar
> Mueve la entrada un poco hacia cada lado y divide:
>
> $$\frac{f(x+h) - f(x-h)}{2h}$$
>
> Para $x^2$ en $3$ con $h = 0.01$: $(9.0601 - 8.9401) / 0.02 = 6$. Usarás esta idea para [verificar tu código](../3-codigo/33-verificar-y-depurar.md).

## Ejercicios

> [!question]- 1. Deriva $f(w) = (w-3)^2$. Pista: expande primero
> $(w-3)^2 = w^2 - 6w + 9$, y su derivada es $2w - 6 = 2(w-3)$.

> [!question]- 2. En esa función, con $w = 0$, ¿conviene subir o bajar $w$ para reducir $f$?
> La derivada es $2(0-3) = -6$. Es negativa, así que conviene **subir** $w$. Tiene sentido: el mínimo está en $w = 3$.

> [!question]- 3. ¿Qué indica que la derivada valga 0.001 en vez de 6?
> Que en ese punto el resultado es casi insensible a la entrada. Un parámetro con derivada casi nula apenas se corregirá.

Related: [Gradiente](13-gradiente.md) · [Regla de la cadena](14-regla-de-la-cadena.md)
