# Lumen Compiler v5 — Guía Rápida de Uso

## Compilar un archivo

```bash
# Sintaxis completa
./compiler_v5.nvc <entrada.nv> -o <salida.nvc>

# O sin -o (genera entrada.nvc automáticamente)
./compiler_v5.nvc <entrada.nv>

# Ejemplo
./compiler_v5.nvc programas/hello.nv -o salida/hello.nvc
```

## Ejecutar bytecode

```bash
# Con el runtime de Lumen
lumen run <salida.nvc>

# Con argumentos al programa
lumen run <salida.nvc> arg1 arg2 arg3
```

## Autocompilación (fixpoint)

```bash
# El compilador compila su propio código fuente
./compiler_v5.nvc compiler_v5.nv -o compiler_v5_self.nvc

# Usar el compilador autocompilado para compilar otros archivos
./compiler_v5_self.nvc programas/hello.nv -o salida/hello.nvc
```

## Ejemplos prácticos

### Hola Mundo

```nv
// hello.nv
imprimir("Hola, Mundo");
```

```bash
./compiler_v5.nvc hello.nv -o hello.nvc
lumen run hello.nvc
# → Hola, Mundo
```

### Variables y asignación

```nv
// variables.nv
texto nombre = "Lumen";
entero version = 5;
imprimir(nombre, " v", version);
nombre = "Nuevo nombre";
imprimir(nombre);
```

```bash
./compiler_v5.nvc variables.nv -o variables.nvc
lumen run variables.nvc
# → Lumen v5
# → Nuevo nombre
```

### Condicionales

```nv
// condicional.nv
entero edad = 18;
si (edad >= 18) {
    imprimir("Es mayor de edad");
} sino {
    imprimir("Es menor de edad");
}
```

```bash
./compiler_v5.nvc condicional.nv -o condicional.nvc
lumen run condicional.nvc
# → Es mayor de edad
```

### Bucles

```nv
// bucle.nv
entero i = 0;
mientras (i < 5) {
    imprimir("i = ", i);
    i = i + 1;
}
```

```bash
./compiler_v5.nvc bucle.nv -o bucle.nvc
lumen run bucle.nvc
# → i = 0
# → i = 1
# → i = 2
# → i = 3
# → i = 4
```

### Funciones

```nv
// funcion.nv
funcion entero sumar(entero a, entero b) {
    retornar a + b;
}

imprimir(sumar(10, 20));
imprimir(sumar(100, 200));
```

```bash
./compiler_v5.nvc funcion.nv -o funcion.nvc
lumen run funcion.nvc
# → 30
# → 300
```

### Llamadas a funciones nativas

```nv
// nativo.nv
imprimir("Hola", " ", "Mundo", "!");
imprimir(42, 100, 200);
```

```bash
./compiler_v5.nvc nativo.nv -o nativo.nvc
lumen run nativo.nvc
# → Hola Mundo!
# → 42 100 200
```

## Solución de problemas

| Problema | Solución |
|----------|----------|
| `Variable 'X' no definida` | Asegúrate de declarar la variable antes de usarla |
| `Stack underflow` | El bytecode puede estar corrupto; recompila |
| `Error sintáctico` | Revisa la sintaxis de tu archivo `.nv` |
| `Magic number inválido` | El archivo `.nvc` no es bytecode válido de Lumen |

## Soporte

Este es un release experimental. Reporta issues en el repositorio principal de Lumen.
