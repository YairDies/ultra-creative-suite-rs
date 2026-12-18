# windows-reactor, copia local con un parche

Este directorio es el crate **windows-reactor** del repositorio oficial
[`microsoft/windows-rs`](https://github.com/microsoft/windows-rs), copiado tal cual desde la
revisión `c614bab2734627db1944fa18859a542b9dea7156`, más **un parche mínimo** que se describe
abajo. Lo usa `crates/ultra-ui-win`; el resto del proyecto no lo ve.

## Por qué está aquí

El `MenuBar` de WinUI es la barra de menús nativa, y para que exista **para el teclado** cada
elemento necesita su `AccessKey`: sin ella, el menú solo se abre con el ratón y el
lector de pantalla no tiene teclas que anunciar. La API pública del reactor (revisión
`c614bab`) **no expone `AccessKey`** en ningún control:

* `MenuBarItem` solo tiene `title`.
* `Menu`/`MenuItem` solo conocen `item`, `disabled`, `separator` y `submenu`.
* `MenuBarItem` tampoco admite `element_ref`, así que ni siquiera se puede pedir el foco.

Está reportado en [microsoft/windows-rs#5137](https://github.com/microsoft/windows-rs/issues/5137),
cerrado como *not planned* y derivado a
[microsoft/windows-rs#5403](https://github.com/microsoft/windows-rs/issues/5403). Mientras no
llegue, la alternativa era no tener menú nativo por teclado o tener esta copia.

## Qué se tocó

Cinco archivos, siempre marcados con el comentario `[parche ultra-suite]`:

1. **`src/native/bindings.rs`**
   * La ranura `AccessKeyProperty` de `IUIElementStatics_Vtbl` y las ranuras `AccessKey` y
     `SetAccessKey` de `IUIElement_Vtbl` pasan de `usize` a funciones tipadas (el generador las
     había dejado sin tipo por no usarlas nadie).
   * Se añaden dos envoltorios: `UIElement::AccessKeyProperty()` y `IUIElement::SetAccessKey()`.
2. **`src/generated.rs`**: `PropertyId::AccessKey`, su entrada en `ALL_PROPERTY_IDS`, su contrato
   para `ObjectType::MenuBarItem` (`ValueType::String`) y su número de orden (31).
3. **`src/generated_declarations.rs`**: `MenuBarItem::access_key(...)`.
4. **`src/declaration.rs`**: `MenuItem::Item` y `MenuItem::Submenu` llevan `access_key` opcional, y
   el constructor `MenuItem::access_key(...)` se lo pone. Un separador no lo admite: no hay nada
   que alcanzar.
5. **`src/native/winui/attachments.rs`** y **`src/native/transient_menu.rs`**: al construir los
   elementos nativos se les aplica la tecla con `SetAccessKey`.
6. **`IsTabStop` en `MenuBar` y `MenuBarItem`**: contrato, orden y propiedad nativa, con
   `is_tab_stop(...)` en los dos tipos. Se añadió para sacar el menú del orden de tabulación,
   **pero no se usa**: en WinUI 3, con `IsTabStop` en falso el control deja de poder recibir el
   foco (`Focus()` devuelve falso, medido), y con ello `Alt`/`F10` no llevan a la barra. Queda
   como capacidad del vendorizado; la vuelta del tabulador se resuelve en `ultra-ui-win`.
7. **`element_ref` en `MenuBar` y `MenuBarItem`** (`reference_methods!`, `Sealed` y
   `ReferenceElement`), para poder pedirles el foco con `request_focus()`.
8. **`VirtualKey::F10`**: la constante de la tecla que, según la convención de WinUI, lleva el
   foco a la barra de menús.

El resto del crate es el original, byte a byte.

## Cómo actualizarlo

1. Copiar el crate de la revisión nueva sobre este directorio (sin borrar este README).
2. Volver a aplicar los cinco cambios de arriba: son pequeños y están señalados por el
   comentario `[parche ultra-suite]`, así que `grep -rn "parche ultra-suite" .` los encuentra
   todos.
3. Cambiar la revisión en `Cargo.toml` (las dependencias `windows-*`) y en el comentario de
   `crates/ultra-ui-win/Cargo.toml`.
4. Comprobar lo de siempre: `cargo clippy -p ultra-ui-win -- -D warnings`, arrancar la ventana y
   verificar con `Alt`, `F10`, `Alt+C` y `Alt+P` que el menú hace lo que tiene que hacer.

## Cómo quitarlo

Cuando el reactor oficial exponga `AccessKey` (issue #5403):

1. Añadir `windows-reactor` al `[workspace.dependencies]` del `Cargo.toml` del proyecto, como
   dependencia de git **fijada a una revisión**.
2. En `crates/ultra-ui-win/Cargo.toml`, cambiar `windows-reactor = { path = "../../vendor/windows-reactor" }`
   por la de git.
3. Quitar `exclude = ["vendor/windows-reactor"]` del workspace y borrar este directorio.
4. Sustituir en `ultra-ui-win` el `MenuItem::access_key(...)` o `MenuBarItem::access_key(...)` por
   la API nueva si el nombre cambió.

## Licencia

El código es del proyecto windows-rs y conserva sus licencias: `license-mit` y
`license-apache-2.0` en este mismo directorio. El parche es del mismo origen y se distribuye con
la misma licencia.
