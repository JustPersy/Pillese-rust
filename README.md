# Pillese 🐕

Una herramienta de búsqueda de texto potente y colorida escrita en **Rust**, diseñada para encontrar palabras clave en archivos de texto de forma rápida y eficiente. Osea un esclav(asistente) que busca palabras en texto xd

## Descripción

**Pillese** es un buscador de texto con una personalidad distintiva (¡colombiana socito!). Permite buscar una palabra o frase en uno o múltiples archivos simultáneamente, mostrando los resultados de forma elegante y resaltada en colores.

La herramienta utiliza **multithreading** para procesar varios archivos en paralelo, lo que la hace extremadamente eficiente incluso con múltiples archivos de gran tamaño.

## Características

**Búsqueda rayo**: Encuentra palabras clave en archivos de texto al instante
**Multithreading**: Procesa múltiples archivos simultáneamente
**Colorcitos :D**: Resultados con colores atractivos y fáciles de leer
**Interfaz parchada pai**: Mensajes claros y divertidos en español
**Manejo robusto de errores**: Gestión elegante de archivos no encontrados o inaccesibles

## Instalación

### Requisitos previos

- [Rust](https://www.rust-lang.org/tools/install) (1.56 o superior)
- Cargo (incluido con Rust)

### Pasos de instalación

1. Clona el repositorio:

```bash
git clone https://github.com/tu-usuario/pillese.git
cd pillese
```

2. Compila el proyecto:

```bash
cargo build --release
```

3. El ejecutable estará disponible en `target/release/pillese`

### Instalación opcional (agregar a PATH)

Para usar `pillese` desde cualquier directorio:

```bash
# En Linux/macOS
sudo cp target/release/pillese /usr/local/bin/

# Verifica la instalación
pillese --help
```

## Uso

### Sintaxis básica

```bash
pillese <palabra_a_buscar> <archivo1> [archivo2 ...]
```

### Ejemplos

**Buscar en un único archivo:**

```bash
pillese "python" ejemplo.txt
```

**Buscar en múltiples archivos:**

```bash
pillese "rust" archivo1.txt archivo2.txt archivo3.txt
```

**Buscar en archivos del directorio actual:**

```bash
pillese "error" *.txt
```

**Buscar una frase completa:**

```bash
pillese "Juan Gabriel" novela.txt
```

### Salida esperada

Para cada archivo procesado, verás:

1. Un encabezado con el nombre del archivo y cantidad de coincidencias
2. Cada línea donde se encontró la palabra, con el número de línea y el término resaltado
3. Un resumen con el total de coincidencias en ese archivo

Cuando procesas múltiples archivos, al final obtendrás:

- Un resumen de coincidencias por archivo
- Total global de coincidencias encontradas

## Estructura del proyecto

```
pillese/
├── Cargo.toml          # Configuración del proyecto
├── src/
│   └── main.rs         # Código fuente principal
├── tests/              # Archivos de prueba
├── target/             # Binarios compilados (generado)
└── README.md           # Este archivo
```

## Dependencias

- **colored**: Para colorización de texto en la terminal

Ver `Cargo.toml` para más detalles.

## Tecnologías utilizadas

- **Rust**: Lenguaje de programación
- **std::thread**: Para procesamiento multihilo
- **std::sync::mpsc**: Para comunicación entre hilos
- **std::fs**: Para lectura de archivos

## Cómo funciona

1. **Parseo de argumentos**: Extrae la palabra a buscar y la lista de archivos
2. **Procesamiento mono-archivo**: Si es un solo archivo, búsqueda directa
3. **Procesamiento multi-archivo**: 
   - Crea un hilo por cada archivo
   - Cada hilo busca coincidencias de forma independiente
   - Los resultados se recopilan a través de un canal MPSC
   - Se genera un resumen consolidado
4. **Resaltado de resultados**: Usa la librería `colored` para colorizar la salida

## Limitaciones y consideraciones

- Máximo de **10,000 líneas mostradas** por archivo (truncado automáticamente si hay más)
- La búsqueda es **case-sensitive** (distingue mayúsculas de minúsculas)
- Requiere que el archivo sea legible desde el sistema de archivos

## Mejoras futuras

- [ ] Búsqueda case-insensitive
- [ ] Soporte para expresiones regulares
- [ ] Filtros de línea (por rango, patrón, etc.)
- [ ] Exportación de resultados (JSON, CSV)
- [ ] Interfaz gráfica
- [ ] Búsqueda recursiva en directorios

## Ejemplos de uso práctico

**Buscar en archivos de log:**

```bash
pillese "ERROR" app.log system.log
```

**Buscar un autor en textos literarios:**

```bash
pillese "García Márquez" cien_anos.txt elviaje.txt galatea.txt
```

**Buscar configuraciones específicas:**

```bash
pillese "localhost" config.txt settings.txt
```

## Contribuciones

¡Las contribuciones son bienvenidas! Por favor:

1. Haz un fork del repositorio
2. Crea una rama para tu feature (`git checkout -b feature/AmazingFeature`)
3. Commit tus cambios (`git commit -m 'Add some AmazingFeature'`)
4. Push a la rama (`git push origin feature/AmazingFeature`)
5. Abre un Pull Request


## Autor

Desarrollado como parte del aprendizaje de Rust y programación concurrente.

## Contacto

- GitHub: [JustPersy](https://github.com/JustPersy)
- Email: crtmilo@gmail.com

---

**¡Espero que disfrutes usando Pillese! ✨**

*"Perro vea, le encontre lo que buscaba :D"*
