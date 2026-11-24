# Trabajar en la interfaz de Linux

Esta página existe por una razón concreta: **el código de GTK no se puede compilar
en Windows**, y en este proyecto se escribe desde Windows. Eso convierte cada error
en un ciclo de integración continua de minutos, y ha costado varias rondas.

Lo que sigue es lo aprendido a base de fallos. No es teoría: cada punto viene de un
commit que falló.

---

## Lo primero: no hay compilador local

`crates/ultra-ui-gtk` solo se compila en Linux, porque necesita las cabeceras de
GTK4 y `pkg-config`. El único compilador posible es el flujo de integración
continua.

Consecuencia práctica: **todo lo que se pueda sacar de ahí, se saca**. La lógica
vive en `ultra-ui-model`, que no depende de GTK y se prueba en Windows en
centésimas. Aquí solo queda cablear controles.

### Si se quiere compilar en local

Hay dos caminos, y ninguno es pequeño:

- **MSYS2**: `pacman -S mingw-w64-x86_64-gtk4 mingw-w64-x86_64-pkgconf` y usar la
  cadena de herramientas GNU de Rust. Descarga unos cientos de megas.
- **gvsbuild**: compila la pila de GTK con MSVC. Tarda bastante y deja el entorno
  con variables nuevas.

Merece la pena si se va a trabajar en esta interfaz de forma sostenida; no si es una
tarea de una tarde.

---

## Las trampas, en el orden en que me han costado un ciclo cada una

### 1. `unwrap_or_else` recibe el error

```rust
// mal: el cierre no recibe ningún argumento
valor.unwrap_or_else(|| por_defecto())
// bien
valor.unwrap_or_else(|_| por_defecto())
```

### 2. Un valor movido por un `match` no se puede consultar después

```rust
// mal: el match se queda con `detail`, y luego se pregunta por `problem`
match problem {
    Some(detail) => ...,
    None => ...,
}
if problem.is_none() { ... }   // error: valor movido a medias

// bien: se mira antes
let saved = problem.is_none();
match problem { ... }
if saved { ... }
```

**Este lo reintroduje al reescribir el fichero, habiéndolo arreglado antes.** De ahí
que esté aquí.

### 3. `mut` de más en un préstamo que solo lee

```rust
// mal: se pide mutable para leer
let mut ui = ui.borrow_mut();
let x = ui.document.selected();
// bien
let ui = ui.borrow();
```

Y el error del compilador apunta al `let`, no a la línea que lo usa, así que cuesta
de leer.

### 4. `RefCell`: nunca leer y escribir bajo el mismo préstamo

```rust
// mal: préstamo inmutable vivo mientras se pide uno mutable
if let Some(media) = &state.media {
    state.position = player.position();   // pánico en tiempo de ejecución
}

// bien: se lee en un préstamo, se cierra, y se escribe en otro
let (position, finished) = {
    let state = state.borrow();
    ...
};
{
    let mut state = state.borrow_mut();
    state.position = position;
}
```

Es un pánico en ejecución, no un error de compilación: el más caro de todos.

### 5. Tocar un control puede disparar su manejador

Escribir en un `Entry` dispara `connect_changed`, que vuelve a pedir el estado. Por
eso todo lo que se lee del estado se cierra en un bloque **antes** de tocar un
control, y por eso `set_text` del modelo devuelve si cambió algo: sin esa
comprobación, refrescar el campo escribiría el mismo texto y no pararía nunca.

### 6. Los mensajes de la interfaz, sin huecos sin rellenar

`text()` devuelve el mensaje tal cual y **deja los huecos escritos** si los tiene.
Para los que llevan valores hay que usar `format()`, y para los que son plurales,
`plural()`. La prueba `los_mensajes_con_valores_estan_declarados_como_tales` de
`ultra-i18n` lo vigila, y ya ha cazado dos.

### 7. Los eventos de teclado y foco de Reactor solo los expone `Border`

No es de esta interfaz, pero comparte la lección: la documentación de una crate
preliminar no siempre dice la verdad sobre qué tipos tienen qué. Se comprueba en el
código fuente, no en el ejemplo.

---

## El flujo que menos duele

1. Sacar a `ultra-ui-model` todo lo que sea decidible sin widgets, con sus pruebas.
2. Escribir el cableado en trozos pequeños: un manejador por vez.
3. Antes de subir, repasar esta lista a mano. Es lo único que sustituye al
   compilador que no hay.
4. Subir y esperar al CI. Si falla, el error llega sin el contexto del código:
   conviene mirar el número de línea y leer esa función entera.