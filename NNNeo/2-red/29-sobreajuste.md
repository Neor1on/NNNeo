
# Sobreajuste

> [!abstract] Idea central
> Una red puede aprenderse las respuestas de memoria sin entender el patrón. Lo que importa es que acierte con datos que nunca vio.

![[Excalidraw/mapa-29-sobreajuste.excalidraw|700]]

## Aprender o memorizar

Un estudiante que memoriza las respuestas de exámenes anteriores falla cuando cambian las preguntas. Una red con muchos parámetros puede hacer lo mismo: eso es el **sobreajuste**.

## Dividir los datos

| Conjunto | Para qué se usa |
|---|---|
| Entrenamiento | Ajustar pesos y sesgos |
| Validación | Elegir la tasa de aprendizaje, el tamaño de la red y cuándo parar |
| Prueba | Medir el resultado final, **una sola vez** |

```mermaid
flowchart LR
    D[Todos los datos] --> E[Entrenamiento]
    D --> V[Validación]
    D --> P[Prueba]
    E --> W[Ajustar los pesos]
    W --> R[Medir con validación]
    V --> R
    R -->|"cambiar hiperparámetros"| W
    R -->|"decisiones terminadas"| F[Medir una sola vez]
    P --> F
    class E,W azul
    class V,R amarillo
    class P,F verde
```

Los valores que eliges tú y no aprende la red, como $\eta$ o la cantidad de neuronas, se llaman **hiperparámetros**.

> [!warning] No tomes decisiones con el conjunto de prueba
> Si ajustas algo para mejorar en él, deja de representar datos nuevos y la medida final será demasiado optimista.

## Cómo leer las curvas

Grafica la pérdida de entrenamiento y la de validación en cada época:

| Entrenamiento | Validación | Diagnóstico | Qué probar |
|---|---|---|---|
| Alta | Alta | Subajuste: aún no aprende | Entrenar más, red más grande, revisar $\eta$ |
| Baja | Baja | Va bien | Continuar |
| Baja | Sube | Sobreajuste | Las técnicas siguientes |

![[Excalidraw/curvas-de-sobreajuste.excalidraw|600]]

## Cómo reducirlo

1. **Más datos.** Suele ser lo más efectivo, si es posible.
2. **Parada temprana.** Conservar los pesos del momento en que la validación fue mejor.
3. **Red más pequeña.** Menos capacidad para memorizar.
4. **Regularización L2.** Cobrarle a la red una "multa" por usar pesos grandes, para que prefiera soluciones simples. La multa se suma al costo:

$$
J_{total} = J + \frac{\lambda}{2}\sum w^2
$$

El efecto práctico es que al gradiente de cada peso se le suma $\lambda w$, y eso lo empuja un poco hacia cero en cada paso. $\lambda$ (se lee "lambda") es qué tan cara es la multa. Normalmente no se aplica a los sesgos.

Para tu primera red alcanza con dividir bien los datos y mirar las curvas. Agrega el resto cuando veas el problema.

## Ejercicios

> [!question]- 1. Precisión de 99.9 % en entrenamiento y 91 % en validación. ¿Qué ocurre?
> Probable sobreajuste: la diferencia indica que memorizó detalles que no se repiten en datos nuevos.

> [!question]- 2. Precisión de 60 % en ambos. ¿Ayudaría regularizar?
> No. Es subajuste, y regularizar limita aún más a la red. Primero hay que conseguir que aprenda el entrenamiento.

Related: [Función de pérdida](24-funcion-de-perdida.md) · [Descenso de gradiente](25-descenso-de-gradiente.md) · [Proyecto 3: dígitos](../3-codigo/36-proyecto-digitos.md)
