
# Roadmap: red neuronal desde cero

**Meta:** construir una red que reconozca dígitos escritos a mano, sin librerías de redes neuronales, y poder explicar cada operación que hace.

El proyecto se programa en **Rust**. Las notas no traen el código: describen qué hay que construir, en qué orden y cómo comprobar que funciona. El código lo escribes tú.

## Cómo usar estas notas

1. Sigue el orden. Cada nota usa solo lo explicado en las anteriores.
2. Haz los ejercicios con papel antes de desplegar la respuesta.
3. Marca una casilla cuando puedas explicar la nota **sin mirarla**, no cuando la hayas leído.
4. Si ya dominas un tema, haz sus ejercicios. Si salen, sigue adelante.

## Mapa: qué necesita cada tema

```mermaid
flowchart TD
    MA[Matrices] --> AD[Propagación hacia adelante]
    DE[Derivadas] --> GR[Gradiente]
    DE --> CA[Regla de la cadena]
    PR[Probabilidad] --> PE[Función de pérdida]
    NE[Neurona] --> AC[Activaciones]
    AC --> AD
    AD --> RE[Retropropagación]
    PE --> RE
    CA --> RE
    GR --> DG[Descenso de gradiente]
    DG --> P1[Proyecto 1: neurona]
    PE --> P1
    RE --> P2[Proyecto 2: XOR]
    P1 --> P2
    P2 --> P3[Proyecto 3: dígitos]
    class MA,DE,GR,CA,PR azul
    class NE,AC,AD,PE,RE,DG amarillo
    class P1,P2,P3 verde
```

Una flecha significa "conviene saber esto antes".

## Etapa 0: Inicio

- [ ] [Qué es una red neuronal](0-inicio/01-que-es-una-red-neuronal.md): la idea completa, sin fórmulas
- [ ] [Notación](0-inicio/02-notacion.md): el significado de cada símbolo; consúltala cuando te pierdas

## Etapa 1: Matemática

- [ ] [Vectores y matrices](1-matematica/11-vectores-y-matrices.md): cómo operar con muchos números a la vez
- [ ] [Derivadas](1-matematica/12-derivadas.md): cuánto cambia un resultado al mover un número
- [ ] [Gradiente](1-matematica/13-gradiente.md): lo mismo, con muchos números
- [ ] [Regla de la cadena](1-matematica/14-regla-de-la-cadena.md): derivar cálculos encadenados; la más importante de la etapa
- [ ] [Probabilidad y logaritmos](1-matematica/15-probabilidad-y-logaritmos.md): lo justo para medir errores al clasificar

> [!success] Puedes avanzar si...
> multiplicas una matriz por un vector a mano, sabes qué dimensiones tendrá el resultado y derivas $(3x+1)^2$ con la regla de la cadena.

## Etapa 2: La red

- [ ] [La neurona](2-red/21-la-neurona.md): la pieza básica
- [ ] [Funciones de activación](2-red/22-funciones-de-activacion.md): por qué hace falta algo no lineal
- [ ] [Propagación hacia adelante](2-red/23-propagacion-hacia-adelante.md): cómo la red produce una respuesta
- [ ] [Función de pérdida](2-red/24-funcion-de-perdida.md): cómo se mide el error
- [ ] [Descenso de gradiente](2-red/25-descenso-de-gradiente.md): cómo se corrige el error
- [ ] [Retropropagación](2-red/26-retropropagacion.md): cómo se obtienen todos los gradientes
- [ ] [Ejemplo completo a mano](2-red/27-ejemplo-completo-a-mano.md): un paso de entrenamiento con números
- [ ] [Inicialización](2-red/28-inicializacion.md): con qué pesos empezar
- [ ] [Sobreajuste](2-red/29-sobreajuste.md): aprender frente a memorizar

> [!success] Puedes avanzar si...
> reproduces el ejemplo completo a mano sin mirar la solución. Es la mejor señal de que estás listo para programar.

## Etapa 3: Código

- [ ] [Cómo encarar la implementación](3-codigo/31-como-encarar-la-implementacion.md): herramientas, piezas y orden de trabajo
- [ ] [De fórmulas a arreglos](3-codigo/32-de-formulas-a-arreglos.md): dimensiones, lotes y trampas habituales
- [ ] [Verificar y depurar](3-codigo/33-verificar-y-depurar.md): cómo saber si está bien
- [ ] [Proyecto 1: una neurona](3-codigo/34-proyecto-una-neurona.md)
- [ ] [Proyecto 2: XOR](3-codigo/35-proyecto-xor.md): la primera red con capa oculta
- [ ] [Proyecto 3: dígitos](3-codigo/36-proyecto-digitos.md): la meta

Si te impacientas con la teoría, puedes hacer el Proyecto 1 al terminar la nota de descenso de gradiente. Antes lee las tres primeras notas de esta etapa.

## Dibujos

Se abren y editan con el plugin Excalidraw. Cada uno aparece también en su nota.

Cada nota de las etapas empieza además con un **mapa de la red**: siempre la misma red, con la parte que trata esa nota en color y el resto en gris. Esos archivos empiezan con `mapa-`. En cada neurona, Σ es la suma y la curva es la activación.

![[Excalidraw/mapa-01-red-completa.excalidraw|700]]

- [Matriz por vector](Excalidraw/matriz-por-vector.excalidraw.md)
- [La derivada como pendiente](Excalidraw/derivada-como-pendiente.excalidraw.md)
- [El descenso visto desde arriba](Excalidraw/descenso-en-el-mapa.excalidraw.md)
- [Regla de la cadena](Excalidraw/regla-de-la-cadena.excalidraw.md)
- [Menos logaritmo](Excalidraw/menos-logaritmo.excalidraw.md)
- [Dónde está cada cosa en la red](Excalidraw/partes-de-una-neurona.excalidraw.md)
- [Una neurona por dentro](Excalidraw/neurona.excalidraw.md)
- [OR y XOR](Excalidraw/or-y-xor.excalidraw.md)
- [Cómo leer la curva de una activación](Excalidraw/como-leer-una-activacion.excalidraw.md)
- [Por qué hace falta la activación](Excalidraw/por-que-hace-falta-la-activacion.excalidraw.md)
- [Funciones de activación](Excalidraw/funciones-de-activacion.excalidraw.md)
- [XOR en la capa oculta](Excalidraw/xor-en-la-capa-oculta.excalidraw.md)
- [Tasa de aprendizaje](Excalidraw/tasa-de-aprendizaje.excalidraw.md)
- [Ida y vuelta por la red](Excalidraw/ida-y-vuelta.excalidraw.md)
- [La red del ejemplo a mano (contiene resultados)](Excalidraw/red-del-ejemplo.excalidraw.md)
- [Simetría de pesos](Excalidraw/simetria-de-pesos.excalidraw.md)
- [Curvas de sobreajuste](Excalidraw/curvas-de-sobreajuste.excalidraw.md)
- [Formas de un lote](Excalidraw/formas-de-un-lote.excalidraw.md)
- [La red de dígitos](Excalidraw/red-de-digitos.excalidraw.md)

## Consulta

- [Glosario](90-glosario.md): definiciones de una línea
- [Recursos](91-recursos.md): videos y libros para ver otra explicación
