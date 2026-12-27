
# Regla de la cadena

> [!abstract] Idea central
> Si una cosa mueve a otra, y esa mueve a una tercera, el efecto total se obtiene multiplicando los efectos de cada paso.

Es la nota más importante de esta etapa: la [retropropagación](../2-red/26-retropropagacion.md) es esta regla repetida muchas veces, en orden.

![[Excalidraw/mapa-14-regla-de-la-cadena.excalidraw|700]]

## La intuición

Tres engranajes conectados: si A da una vuelta, B da 2; si B da una vuelta, C da 3. Entonces, por cada vuelta de A, C da $2 \times 3 = 6$.

Con las cuentas ocurre lo mismo. Si $x$ mueve a $u$, y $u$ mueve a $f$:

$$
\frac{df}{dx} = \frac{df}{du} \cdot \frac{du}{dx}
$$

En palabras: cuánto mueve $x$ a $f$ = (cuánto mueve $u$ a $f$) × (cuánto mueve $x$ a $u$).

## Ejemplo con números

Sea $f = (2x + 1)^2$. Se separa en pasos:

1. $u = 2x + 1$, con derivada $\frac{du}{dx} = 2$
2. $f = u^2$, con derivada $\frac{df}{du} = 2u$

Se multiplican: $\frac{df}{dx} = 2u \cdot 2 = 4(2x+1)$.

En $x = 1$: $u = 3$, $f = 9$ y la derivada es $12$.

**Comprobación:** con $x = 1.01$, $f = 3.02^2 = 9.1204$. Subió $0.1204$ para un cambio de $0.01$, es decir, unas 12 veces.

## Hacia adelante y hacia atrás

```mermaid
flowchart LR
    x["x = 1"] -->|"du/dx = 2"| u["u = 3"]
    u -->|"df/du = 6"| f["f = 9"]
    class x azul
    class u amarillo
    class f verde
```

- **Hacia adelante** se calculan los valores: $1 \rightarrow 3 \rightarrow 9$.
- **Hacia atrás** se multiplican las derivadas, desde el final: $6 \cdot 2 = 12$.

Para calcular $\frac{df}{du} = 2u$ hizo falta conocer $u = 3$. Por eso, en una red, **primero se va hacia adelante guardando los valores y después hacia atrás**.

## Cuando hay varios caminos

Si llenas un balde con dos mangueras, el agua que entra es la suma de las dos. Aquí es igual: si una variable influye en el resultado por más de un camino, los aportes **se suman**:

$$
\frac{df}{dw} = \frac{\partial f}{\partial u}\frac{du}{dw} + \frac{\partial f}{\partial v}\frac{dv}{dw}
$$

Por ejemplo, $f = u + v$, con $u = w^2$ y $v = 3w$. En $w = 2$:

- Por el camino de $u$: $1 \cdot 2w = 4$
- Por el camino de $v$: $1 \cdot 3 = 3$
- Total: $7$

En una red esto pasa constantemente, porque una neurona alimenta a todas las de la capa siguiente.

![[Excalidraw/regla-de-la-cadena.excalidraw|600]]

> [!tip] Para recordar
> **A lo largo** de un camino se multiplica. **Entre** caminos se suma.

## Ejercicios

> [!question]- 1. Deriva $(3x+1)^2$ y evalúa en $x = 1$
> $2(3x+1) \cdot 3 = 6(3x+1)$. En $x = 1$ vale $24$.

> [!question]- 2. Con $z = wx + b$ y $f = (z - y)^2$, calcula las derivadas de $f$ respecto de $w$ y de $b$
> $\frac{df}{dz} = 2(z-y)$. Además $\frac{dz}{dw} = x$ y $\frac{dz}{db} = 1$.
>
> Entonces $\frac{df}{dw} = 2(z-y)\,x$ y $\frac{df}{db} = 2(z-y)$.
>
> La primera parte es común a ambas. Reutilizarla en vez de recalcularla es lo que hace eficiente a la retropropagación.

> [!question]- 3. Una cadena tiene 5 pasos y cada derivada vale 0.25. ¿Cuánto vale la derivada total?
> $0.25^5 \approx 0.00098$. Casi desaparece. Es el problema del **gradiente que se desvanece**, que verás en [funciones de activación](../2-red/22-funciones-de-activacion.md).

Related: [Derivadas](12-derivadas.md) · [Gradiente](13-gradiente.md) · [Retropropagación](../2-red/26-retropropagacion.md)
