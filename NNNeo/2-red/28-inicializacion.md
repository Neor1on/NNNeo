
# Inicialización

> [!abstract] Idea central
> Antes de entrenar hay que darles algún valor a los pesos. Conviene que sean números al azar, distintos entre sí, ni muy grandes ni muy chicos. Los sesgos pueden empezar en cero.

![[Excalidraw/mapa-28-inicializacion.excalidraw|700]]

## Por qué no empezar todo en cero

Imagina un equipo donde todos piensan exactamente igual y reciben las mismas correcciones: da lo mismo tener uno que cien.

Si todas las neuronas de una capa oculta tienen los mismos pesos, calculan lo mismo, reciben el mismo gradiente y se actualizan igual. Seguirán siendo copias para siempre: tener 128 neuronas equivaldría a tener una.

A esto se le llama **simetría**, y se rompe con valores aleatorios.

![[Excalidraw/simetria-de-pesos.excalidraw|650]]

Con ceros es aún peor: si $W^{(2)} = 0$, el delta de la capa oculta también es cero en el primer paso.

> [!note] Con una sola neurona no hay problema
> No tiene a quién copiar. Por eso el [Proyecto 1](../3-codigo/34-proyecto-una-neurona.md) puede empezar en cero.

## Por qué importa la escala

Es como el volumen de un parlante:

- **Demasiado grandes:** el sonido se satura. Los valores crecen capa a capa y las sigmoides quedan en sus zonas planas, donde mover un peso casi no cambia nada.
- **Demasiado pequeños:** no se oye. Los valores se apagan al avanzar, y los avisos de error, al volver.

Cuantas más entradas suma una neurona, más grande puede salir el total. Para compensarlo, a más entradas, pesos más pequeños.

## Reglas habituales

Se eligen números al azar alrededor de 0: la mayoría cerca y unos pocos lejos (eso es una **distribución normal** con media 0). La [varianza](../1-matematica/15-probabilidad-y-logaritmos.md) dice cuánto se desparraman:

| Nombre | Varianza | Se usa con |
|---|---|---|
| Xavier (o Glorot) | $\frac{2}{n_{entrada} + n_{salida}}$ | Sigmoide, tanh |
| He | $\frac{2}{n_{entrada}}$ | ReLU |

> [!warning] Varianza no es desviación estándar
> Los generadores de números aleatorios suelen pedir la **desviación estándar**, que es la raíz cuadrada de la varianza.

## Semilla aleatoria

Fijar la semilla del generador hace que los números "aleatorios" sean los mismos en cada ejecución. Es indispensable mientras depuras: sin ella no sabrás si un cambio en el resultado viene de tu código o del azar.

## Ejercicios

> [!question]- 1. Una capa ReLU recibe 784 entradas. ¿Qué desviación estándar sugiere He?
> $\sqrt{2/784} \approx 0.0505$

> [!question]- 2. ¿Por qué los sesgos sí pueden empezar en cero?
> Porque los pesos aleatorios ya rompen la simetría: cada neurona recibe un gradiente distinto.

Related: [Funciones de activación](22-funciones-de-activacion.md) · [Probabilidad y logaritmos](../1-matematica/15-probabilidad-y-logaritmos.md) · [Retropropagación](26-retropropagacion.md)
