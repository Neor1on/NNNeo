
# Descenso de gradiente

> [!abstract] Idea central
> Estás en una montaña con niebla y quieres bajar. Tanteas el suelo, das un paso corto cuesta abajo y repites. La altura es el error de la red.

![[Excalidraw/mapa-25-descenso-de-gradiente.excalidraw|700]]

> [!video]- Video 2: descenso de gradiente (3Blue1Brown, 21 min)
> [Ver en YouTube](https://www.youtube.com/watch?v=IHZwWFHWa-w)
>
> **Cuándo:** antes o después de esta nota; se complementan.
>
> **Diferencia con estas notas:** mide el error sumando las diferencias al cuadrado. En los proyectos usarás [entropía cruzada](24-funcion-de-perdida.md). La idea de bajar por la pendiente es la misma.

## La regla

En palabras: **valor nuevo = valor viejo − tamaño del paso × gradiente**. Para cada parámetro:

$$
w \leftarrow w - \eta \, \frac{\partial J}{\partial w}
$$

- El **signo menos** es porque el gradiente apunta hacia arriba y queremos bajar.
- $\eta$ es la **tasa de aprendizaje**: regula el tamaño del paso.

## Ejemplo con números

Se busca el mínimo de $J(w) = (w-3)^2$, cuya derivada es $2(w-3)$. Se empieza en $w = 0$ con $\eta = 0.1$:

| Paso | $w$ | $J$ | Derivada |
|---|---|---|---|
| 0 | 0 | 9 | −6 |
| 1 | 0.6 | 5.76 | −4.8 |
| 2 | 1.08 | 3.686 | −3.84 |
| 3 | 1.464 | 2.359 | −3.072 |
| 4 | 1.771 | 1.510 | −2.458 |

Se acerca a 3, el mínimo. Los pasos se achican solos porque la pendiente disminuye al acercarse.

## La tasa de aprendizaje

| Valor | Qué se observa |
|---|---|
| Muy pequeña | La pérdida baja, pero muy lento |
| Adecuada | Baja rápido y luego se estabiliza |
| Muy grande | Oscila o crece sin control |

![[Excalidraw/tasa-de-aprendizaje.excalidraw|750]]

Con $\eta = 1.1$ en el ejemplo anterior, $w$ pasa por $0,\ 6.6,\ -1.32,\ 8.18$: salta de un lado al otro del mínimo y cada vez queda más lejos.

Para elegirla, prueba valores separados por factores de 10 ($1$, $0.1$, $0.01$, $0.001$) y afina alrededor del mejor.

## Lotes

¿Cuántos ejemplos mira la red antes de cada corrección? Es como probar una sopa: con una gota puedes equivocarte, tomarte la olla entera lleva demasiado y con una cucharada alcanza. Esa cucharada es un **minilote**.

| Variante | Ejemplos por paso | Característica |
|---|---|---|
| Lote completo | Todos | Gradiente exacto, pasos costosos |
| Estocástico | 1 | Pasos baratos, muy ruidosos |
| **Minilotes** | Por ejemplo, 32 o 64 | Equilibrio; es lo habitual |

Una **época** es una pasada por todos los datos de entrenamiento. Con 50 000 ejemplos y lotes de 50, una época tiene 1 000 pasos.

Al comenzar cada época se **mezclan** los ejemplos, para que los lotes no sean siempre iguales ni estén ordenados por clase.

```mermaid
flowchart TD
    A[Mezclar los ejemplos] --> B[Tomar un minilote]
    B --> C[Predecir y medir el error]
    C --> D[Calcular los gradientes]
    D --> E[Actualizar los parámetros]
    E --> F{"¿Quedan minilotes?"}
    F -->|sí| B
    F -->|"no: terminó la época"| G{"¿Otra época?"}
    G -->|sí| A
    G -->|no| H[Fin]
    class A,B azul
    class C amarillo
    class D morado
    class E verde
```

## ¿Y los mínimos locales?

La pérdida de una red no es un valle único, y no hay garantía de encontrar el punto más bajo. En la práctica no suele hacer falta: alcanza con un punto cuya pérdida sea suficientemente buena.

## Ejercicios

> [!question]- 1. Con $w = 2$, derivada $-4$ y $\eta = 0.05$, ¿cuál es el nuevo $w$?
> $2 - 0.05 \cdot (-4) = 2.2$

> [!question]- 2. La pérdida crece en cada paso. ¿Cuáles son las dos primeras sospechas?
> La tasa de aprendizaje es demasiado grande o hay un error en el gradiente, por ejemplo un signo invertido. Si con una tasa muy pequeña sigue creciendo de forma sostenida, sospecha del gradiente.

> [!question]- 3. ¿Por qué hay que calcular todos los gradientes antes de actualizar cualquier peso?
> Porque los gradientes de unas capas dependen de los pesos de otras. Si actualizas a mitad de camino, mezclas valores viejos y nuevos.

Related: [Gradiente](../1-matematica/13-gradiente.md) · [Función de pérdida](24-funcion-de-perdida.md) · [Retropropagación](26-retropropagacion.md) · [Proyecto 1](../3-codigo/34-proyecto-una-neurona.md)
