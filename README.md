# Darper

**Darper** es un proyecto derivado que fusiona **Darner** y **LarpCity (`larp`)**: dos capas de
compatibilidad (GPL-3.0-or-later) que ejecutan de forma nativa en Windows un título de Xbox Series a
partir de los archivos que aporta el usuario. El código x86-64 del propio título corre en el PC y
Darper hace de sistema y de gráficos de la consola (D3D12).

**Este repositorio no contiene archivos, código ni recursos de ningún juego.** Darper no está
afiliado ni respaldado por el desarrollador o el editor del juego.

## Cómo se hizo la fusión

No es un "copiar y pegar": las dos ramas comparten un antepasado común real
(LarpCity `0fb659f67`, la base sobre la que Darner montó su `base-next`), así que Darper es un
**merge a tres bandas** de verdad:

```
* Darper: merge LarpCity (larp main d0508671) into Darner (main 2d530f88)
|\
| * LarpCity main d0508671      (532 commits sobre la base)
* | Darner main 2d530f88        (105 commits sobre la base)
|/
* common base (larp 0fb659f6)
```

Antes del merge se renombraron los tres árboles (`darner`/`larp` -> `darper`, `DARNER_*`/`LARP_*`
-> `DARPER_*`) para que solo quedaran los conflictos reales: 45 archivos, resueltos a mano uno a uno
(ver `MERGE.md`).

## Qué trae de cada uno

### De LarpCity (bajo nivel, traductor de shaders y rendimiento)
- **Optimizador de bitcode DXIL** (`darper-shader/src/emit/bitcode/opt.rs`, +2.700 líneas) y
  bajada de GFX10 a DXIL mejorada (`emit/lower.rs`, +3.600 líneas):
  - `rawBufferLoad` sin el clamp `UMin` cuando el offset está probado dentro de rango.
  - `FMax/FMin` sin las 9 instrucciones de orden `-0/+0` cuando es imposible (constantes, mismo
    operando, ambos no negativos).
  - Multiplicación "legacy" sin comparaciones cuando los factores son finitos y no negativos (deja
    al driver emitir FFMA).
  - Handles de heap de descriptores sin clamp cuando el índice ya está acotado.
- Arreglos por hash de shader: `BOUNDED_SCALAR_READS`, `ROUNDED_POINT_SAMPLES`, `fog_tile_bounds`.
- `CB_SHADER_MASK` en los pixel shaders (exports de color compactados correctamente).
- Reloj de frames con límite de FPS a cualquier valor (#3556), espera de fence a 25 ms en vez de 1 ms.
- `Present` bajo el lock de la cola gráfica, pool reutilizable de buffers de subida del overlay
  (sin `CreateCommittedResource` en cada refresco), reescalado del panel por filas (caché).
- Write-watch y registro de buffers sin pisar sombras viejas (`insert_entry`).
- Opciones del título: HDR10 (paper white / pico de nits en vivo), FOV por vista, viñeta, grano,
  destellos, *weather fix*, configuración recomendada para tu PC (F1 > Herramientas).
- Thunk de `INSERTQ` (CPU sin SSE4a), `memcheck`, `sessionwatch`, `copyheaps`, `hwinfo`.
- Ratón y teclado: clics que no se pierden entre polls, rueda con pasos separados, Tab+Q en el
  vehículo, rueda radial por paneles (`DARPER_WHEEL_RADIAL_PANELS`), conducción con teclado en vivo.

### De Darner (renderizado, memoria y experiencia)
- Menú F1 completo de Darner (imagen, efectos, iluminación, memoria, generación de frames, pantalla,
  estadísticas, controles, herramientas, avanzado).
- **CAS** (AMD FidelityFX Contrast Adaptive Sharpening), efectos de pantalla quitados en la
  traducción del shader (`emit/postfx.rs`), LOD bias, modo sin RT con iluminación sustituta.
- **ReBAR** (pools en memoria de vídeo visible por la CPU), guardas de memoria para tarjetas
  pequeñas, *RAM trim*, guarda de memoria de compilación, *early depth*.
- **Precarga de shaders** (`darper preload`), panel de estadísticas F3 por fases, 1440p nativo,
  ritmo de frames (`DARPER_PACE`), ahorro en reposo, mandos genéricos HID y Stadia.
- Shaders de reemplazo **dentro del exe**: basta con `darper.exe`.
- Descarga verificada de DLSS/Streamline (firmas de NVIDIA) y FSR (SHA-256 de AMD) al primer arranque.

## Compilación

Requisitos: Windows 10/11 x64, Rust estable, Visual Studio Build Tools (C++) y Windows SDK (`dxc.exe`).

```powershell
# Build de Darper: LTO completo + 1 unidad de código, optimizado para la CPU donde se compila
$env:RUSTFLAGS = '-C target-cpu=native'
$env:DARPER_BUILD = 'v1.0.0'
cargo build --profile darper -p darper
# -> target\darper\darper.exe
```

`cargo build --release -p darper` también funciona (perfil normal, portable).

## Uso

Pon `darper.exe` junto a `game_scarlett_master.exe` (tu propia copia del juego) y ábrelo con doble
clic, o desde PowerShell:

```powershell
.\darper.exe run "C:\ruta\al\juego\game_scarlett_master.exe" --execute --console series-s
```

- `F1` / `F10`: menú de ajustes de Darper. `F3`: estadísticas.
- Partidas y ajustes: `%LOCALAPPDATA%\darper\data`. Caché: `%LOCALAPPDATA%\darper\cache`.
- `D3D12\D3D12Core.dll` (Agility SDK 1.620.2) junto al exe activa el runtime D3D12 nuevo.
- `darper get-dlss` / `darper get-fsr` descargan los SDK de NVIDIA / AMD.
- NVIDIA: `darper nv-profile --mb 1024` (PowerShell como administrador) para el heap de shaders.

## Licencia y créditos

GPL-3.0-or-later ([LICENSE](LICENSE)). Créditos de Darner, LarpCity, VIctory y del resto de proyectos
de los que viene el código en [NOTICE.md](NOTICE.md).
