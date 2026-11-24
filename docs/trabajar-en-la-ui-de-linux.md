# Trabajar en la interfaz de Linux

Esta página existe por una razón concreta: **el código de GTK no se puede compilar
en Windows**, y en este proyecto se escribe desde Windows. Eso convierte cada error
en un ciclo de integración continua de minutos, y ha costado varias rondas.

Lo que sigue es lo aprendido a base de fallos. No es teoría: cada punto viene de un
commit que falló.

---

## Sí hay compilador local: `scripts/typecheck-gtk.ps1`

Al principio de este documento decía que no lo había. Ya lo hay:

```sh
pwsh -File scripts/typecheck-gtk.ps1
```

Tarda alrededor de un minuto y comprueba el código de `ultra-ui-gtk` **desde
Windows**, contra un GTK4 de verdad. Sustituye a un ciclo de integración continua de
dos a cuatro minutos.

### Cómo se monta, una sola vez

1. **MSYS2** y su GTK4 (la versión de Windows, 4.24, que además es más nueva que la
   del CI):

   ```sh
   pacman -S --needed mingw-w64-ucrt-x86_64-gtk4 mingw-w64-ucrt-x86_64-pkgconf mingw-w64-ucrt-x86_64-gcc
   ```

2. El objetivo GNU de Rust, porque el GTK de MSYS2 está compilado con MinGW:

   ```sh
   rustup target add x86_64-pc-windows-gnu
   ```

Ocupa unos 1,5 GB entre MSYS2 y sus paquetes. Conviene tener más de 3 GB libres: si
`target/` está crecido, `cargo clean` los devuelve.

### Por qué el guion hace lo que hace

El crate se compila **vacío** fuera de Linux, por dos motivos: una puerta
`#![cfg(target_os = "linux")]` y unas dependencias declaradas solo para Linux. El
guion abre los dos temporalmente, comprueba y **deja los ficheros en su sitio**,
tanto si la comprobación pasa como si no. Se verificó por huella: con un error
deliberado devuelve 101 y los ficheros quedan idénticos a como estaban.

Tres variables de entorno hacen falta, y las pone el guion:

- `PKG_CONFIG_PATH`, para que se encuentre el `.pc` de GTK4.
- `PKG_CONFIG_ALLOW_CROSS=1`, porque `pkg-config` se niega a trabajar en compilación
  cruzada salvo que se le diga que sí. Aquí lo es: la biblioteca es de Windows y el
  objetivo también.
- `PATH` con `C:\msys64\ucrt64\bin`, para que se use **su** `pkg-config` y no otro.

Lo que este guion **no** hace es ejecutar la aplicación: comprueba que compila, no
que funcione. Para eso sigue haciendo falta Linux.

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