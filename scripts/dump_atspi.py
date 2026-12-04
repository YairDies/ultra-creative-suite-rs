#!/usr/bin/env python3
"""Vuelca el arbol de accesibilidad de una aplicacion, tal como lo lee Orca.

Por que existe: en Windows la verificacion es oir NVDA, y eso es del usuario. En Linux se puede
hacer algo mejor que oirlo: pedirle a AT-SPI **exactamente lo que Orca recibe**. Este volcado dice
rol, nombre y estados de cada nodo, que es de lo que se queja o se alegra un lector.

Uso:
    python3 scripts/dump_atspi.py [nombre-de-la-app]

Necesita la sesion real: la variable DBUS_SESSION_BUS_ADDRESS tiene que apuntar al bus del
escritorio, no al de la sesion de ssh.
"""
import os
import sys

import pyatspi

# Los estados que importan para esta interfaz. El resto (SHOWING, VISIBLE, ENABLED...) llena la
# salida sin decir nada util: todos los nodos alcanzables los tienen.
ESTADOS_UTILES = {
    "FOCUSED",
    "FOCUSABLE",
    "EXPANDED",
    "COLLAPSED",
    "SELECTED",
    "CHECKED",
    "EDITABLE",
    "READ_ONLY",
    "ACTIVE",
}


def estados(acc):
    try:
        presentes = {str(s) for s in acc.getState().getStates()}
    except Exception:
        return []
    return sorted(presentes & ESTADOS_UTILES)


def walk(acc, depth=0):
    sangria = "  " * depth
    try:
        nombre = acc.name or ""
        rol = acc.getRoleName()
        marcas = estados(acc)
        linea = f"{sangria}{rol} name={nombre!r}"
        if marcas:
            linea += f" states={marcas}"
        print(linea, flush=True)
    except Exception as fallo:  # un nodo que se va a mitad del recorrido no corta el volcado
        print(f"{sangria}<error: {fallo}>", flush=True)

    try:
        cuantos = acc.childCount
    except Exception:
        return
    for indice in range(cuantos):
        try:
            hijo = acc.getChildAt(indice)
        except Exception:
            continue
        if hijo is not None:
            walk(hijo, depth + 1)


def main():
    objetivo = sys.argv[1].lower() if len(sys.argv) > 1 else "ultra-ai-settings"
    escritorio = pyatspi.Registry.getDesktop(0)
    for aplicacion in escritorio:
        if aplicacion is None:
            continue
        nombre = (aplicacion.name or "").lower()
        if objetivo in nombre:
            print(f"# aplicacion: {aplicacion.name}", flush=True)
            walk(aplicacion)
            return 0
    print(f"no se encontro la app {objetivo}", file=sys.stderr)
    return 1


if __name__ == "__main__":
    sys.exit(main())
