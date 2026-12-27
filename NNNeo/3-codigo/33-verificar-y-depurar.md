
# Verificar y depurar

> [!abstract] Idea central
> Una red mal programada no suele avisar: funciona, pero aprende mal. Por eso hay que salir a buscar los errores.

![[Excalidraw/mapa-33-donde-buscar-errores.excalidraw|700]]

## Comprobaciones, en orden

1. **Formas.** Cada arreglo tiene las dimensiones que anotaste en papel.
2. **Caso conocido.** Tu código reproduce el [ejemplo a mano](../2-red/27-ejemplo-completo-a-mano.md).
3. **Gradiente numérico.** Coincide con tu retropropagación (se explica abajo).
4. **Pérdida inicial.** Sin entrenar ronda $\ln(\text{cantidad de clases})$: cerca de $0.69$ para dos y $2.30$ para diez.
5. **Memorizar muy pocos datos.** Con 10 o 20 ejemplos, una red suficientemente grande debe llevar la pérdida casi a cero. Si no puede, hay un error o una mala configuración.
6. **Entrenamiento completo.** Solo después de lo anterior.

```mermaid
flowchart TD
    A{"¿Formas correctas?"} -->|no| A1[Revisar dimensiones y traspuestas]
    A -->|sí| B{"¿Coincide con el ejemplo a mano?"}
    B -->|no| B1[Comparar valor por valor: el primero distinto señala la pieza]
    B -->|sí| C{"¿Coincide el gradiente numérico?"}
    C -->|no| C1[Revisar la retropropagación]
    C -->|sí| D{"¿Pérdida inicial esperable?"}
    D -->|no| D1[Revisar pérdida, softmax e inicialización]
    D -->|sí| E{"¿Memoriza 20 ejemplos?"}
    E -->|no| E1[Revisar la tasa, la actualización y las etiquetas]
    E -->|sí| F[Entrenar con todos los datos]
    class A1,B1,C1,D1,E1 rojo
    class F verde
```

## Verificación del gradiente

Es hacer la misma cuenta por dos caminos y ver si da igual. La retropropagación es rápida, pero es fácil equivocarse al programarla. El otro camino es lento pero muy simple: mover un peso un poquito y mirar cuánto cambió el error. Si los dos coinciden, tu retropropagación es casi con seguridad correcta.

Para cada parámetro $\theta$:

1. Súmale un $\varepsilon$ pequeño (por ejemplo, $10^{-5}$) y calcula el costo.
2. Vuelve al valor original, réstale $\varepsilon$ y calcula el costo.
3. Restaura el valor original.
4. Calcula:

$$
\text{gradiente numérico} = \frac{J(\theta + \varepsilon) - J(\theta - \varepsilon)}{2\varepsilon}
$$

Compáralo con el de tu retropropagación. Se mira la **diferencia relativa**, es decir, qué tan grande es la diferencia comparada con los propios números:

$$
\frac{|g_{num} - g_{retro}|}{|g_{num}| + |g_{retro}|}
$$

| Diferencia relativa | Interpretación orientativa |
|---|---|
| Menor que $10^{-6}$ | Muy bien |
| Alrededor de $10^{-4}$ | Sospechoso |
| Mayor que $10^{-2}$ | Casi seguro hay un error |

Si ambos gradientes son cero, considéralos iguales y evita la división por cero.

> [!tip] Cómo usarla bien
> - En una red diminuta y con pocos ejemplos: ejecuta la red dos veces por parámetro.
> - Con `f64`. Con `f32` los redondeos tapan la comparación.
> - Solo para verificar. Desactívala al entrenar.
> - Con ReLU puede haber diferencias aisladas si algún $z$ está muy cerca de 0.

**Cómo localizar el error:** si coincide la última capa y no las anteriores, revisa la ecuación del delta oculto. Si fallan todas, empieza por el delta de la salida. Si todas difieren en el mismo factor, probablemente falta o sobra el $\frac{1}{m}$.

## Diagnóstico por síntomas

| Síntoma | Causas probables |
|---|---|
| La pérdida no se mueve | $\eta$ muy pequeña, pesos en cero, neuronas muertas o saturadas, parámetros que no se guardan al actualizar |
| La pérdida crece u oscila mucho | $\eta$ muy grande, signo invertido en la actualización |
| Aparece `NaN` o `inf` | $\eta$ muy grande, logaritmo de cero, softmax con puntajes grandes |
| Baja, pero se estanca alto | Red pequeña, entradas sin escalar, error en el gradiente de alguna capa |
| Siempre predice la misma clase | Datos sin mezclar o desbalanceados, entradas mal escaladas |
| Bien en entrenamiento, mal en validación | [Sobreajuste](../2-red/29-sobreajuste.md) |

> [!warning] `NaN` no detiene el programa
> En Rust, el logaritmo de cero da infinito negativo y cero dividido cero da `NaN`, sin ningún error. Desde ahí contagia todas las cuentas. Mientras depuras, comprueba en cada paso que la pérdida sea un número finito y detén el programa si no lo es.

## Hábitos útiles

- Guarda los casos conocidos como pruebas y ejecuta `cargo test` después de cada cambio.
- Depura sin `--release`: el programa es más lento, pero detecta más errores de cuentas con enteros.
- Fija la semilla aleatoria.
- Cambia **una sola cosa** por experimento y anota el resultado.
- Grafica la pérdida; no mires solo el último valor.
- Observa algunas predicciones concretas, además del promedio.

Related: [Derivadas](../1-matematica/12-derivadas.md) · [Retropropagación](../2-red/26-retropropagacion.md) · [De fórmulas a arreglos](32-de-formulas-a-arreglos.md)
