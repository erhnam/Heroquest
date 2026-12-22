#!/bin/bash

# Uso: ./export_inkscape_tiles.sh nombre_archivo ancho_casillas alto_casillas
# Ejemplo: ./export_inkscape_tiles.sh Block_ice_3x1.png 3 1

if [ "$#" -ne 3 ]; then
    echo "Uso: $0 nombre_archivo ancho_casillas alto_casillas"
    exit 1
fi

FILE="$1"
TILES_W="$2"
TILES_H="$3"

# Calcular tamaño en píxeles
WIDTH=$(( TILES_W * 72 - 2 ))
HEIGHT=$(( TILES_H * 72 - 2 ))

# Exportar con Inkscape
inkscape "$FILE" --export-filename="$FILE" --export-width="$WIDTH" --export-height="$HEIGHT" --export-overwrite

echo "Exportación completada: $FILE ($WIDTH x $HEIGHT px)"
