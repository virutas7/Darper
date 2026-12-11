# Darper

**Capa de compatibilidad que ejecuta de forma nativa en Windows un título de Xbox Series, creada
fusionando [Darner](https://git.gtahub.st/TrustNo1/Darner) y [LarpCity (`larp`)](https://github.com/larpcity/larp)
en un único código.**

> 🇬🇧 **[Read in English](README.md)** (la versión en inglés es la más completa).

---

> [!WARNING]
> **Estado del proyecto: publicado tal cual; probablemente no se vuelva a actualizar.**
>
> Darper fue un experimento puntual: coger los dos forks más avanzados de la misma base y fusionar
> lo mejor de cada uno. Compila y pasan sus más de 2.200 tests, y se publica para que el trabajo no
> se pierda, **pero lo más probable es que no reciba más actualizaciones, arreglos ni soporte.**
>
> **Te animo a hacer fork, experimentar con total libertad, romperlo, arreglarlo y hacerlo tuyo.**
> Todo es GPL-3.0-or-later: llévate la parte que quieras a tu proyecto (manteniendo la licencia y
> los créditos). Puede que las issues y pull requests no se respondan nunca: el camino es un fork.

---

## Qué es

Darper ejecuta un título de Xbox Series (GDK, "Scarlett") en PC a partir de **archivos que aportas
tú**. No hay emulación de CPU: los ejecutables de Xbox Series son imágenes x86-64 PE32+ normales, así
que el código del propio juego se carga y se ejecuta de forma nativa. Darper pone todo lo que pondría
la consola:

- **La API del sistema** (`darper-hle`): hilos, memoria, archivos, DirectStorage, audio (XMA2/Opus),
  entrada (mandos, ratón y teclado, DualSense), almacenamiento y partidas.
- **Los gráficos** (`darper-gpu`): los comandos D3D12.X del juego traducidos a Direct3D 12 del PC,
  con DLSS, FSR y generación de frames enganchados al reescalador del propio juego.
- **Los shaders** (`darper-shader`): el código máquina GFX10 (RDNA 2) precompilado se decodifica,
  pasa a IR SSA, se estructura y se traduce a **DXIL** para el driver: un recompilador de shaders
  completo con su propio escritor y optimizador de bitcode.

**Este repositorio no contiene archivos, código ni recursos de ningún juego.**

## Cómo se hizo: un merge a tres bandas de verdad

Darner y LarpCity vienen del mismo linaje, y la línea actual de Darner se reconstruyó sobre el
commit `0fb659f67` de LarpCity: comparten un **antepasado común real**. Por eso se pudo hacer un
merge de verdad y no un copiar y pegar:

1. Los tres árboles se renombraron igual (`darner`/`larp` a `darper`, `DARNER_*`/`LARP_*` a `DARPER_*`).
2. Git fusionó solo todo lo que pudo; **45 archivos** tenían conflictos reales.
3. Cada conflicto se resolvió a mano, manteniendo el comportamiento de los dos lados siempre que
   podían convivir. Todas las decisiones están en **[MERGE.md](MERGE.md)**.

El historial de git conserva esa estructura (`git log --graph`).

## Qué aporta cada uno

**LarpCity (bajo nivel, compilador de shaders, rendimiento):** optimizador de bitcode DXIL;
traducción GFX10 a DXIL ampliada (sin clamps cuando el rango está demostrado, `FMax/FMin` y
multiplicación rápidos que dejan al driver usar FFMA); arreglos de shaders por hash; un reloj de
frames que respeta cualquier límite de FPS; `Present` bajo el lock de la cola gráfica; buffers de
subida reutilizables; HDR10, FOV, viñeta, grano, destellos, arreglo del clima y ajustes recomendados
para tu PC; mejoras de ratón y teclado.

**Darner (renderizado, memoria, experiencia):** el menú F1 completo; nitidez **CAS**; efectos de
pantalla quitados al traducir el shader; modo sin RT; **Resizable BAR**; protecciones de memoria
para gráficas pequeñas; RAM trim; **precarga de shaders**; panel F3 por fases; 1440p nativo;
ritmo de frames; shaders de reemplazo **dentro del exe**; descarga verificada de DLSS y FSR.

## Compilar

Requisitos: Windows 10/11 x64, Rust (rustup instala la versión de `rust-toolchain.toml`),
Visual Studio Build Tools (C++) y Windows SDK (`dxc.exe`).

```powershell
git clone https://github.com/virutas7/Darper.git
cd Darper
cargo build --release -p darper                    # portable: target\release\darper.exe

# Build optimizada: LTO completo y una sola unidad de código, para la CPU donde se compila
$env:RUSTFLAGS = '-C target-cpu=native'            # quita esta línea para un exe portable
$env:DARPER_BUILD = 'v1.0.0'
cargo build --profile darper -p darper             # target\darper\darper.exe
```

### Binarios compilados

Cada [release](https://github.com/virutas7/Darper/releases) trae tres builds del mismo código (perfil
`darper`: LTO completo, una unidad de código). Elige la más nueva que soporte tu CPU; si arrancas una
en una CPU sin esas instrucciones, lo avisa y se cierra en vez de fallar sin más.

| Archivo | `target-cpu` | Funciona en |
|---|---|---|
| `Darper-<versión>-windows-x64.zip` | `x86-64` (genérica) | cualquier CPU de 64 bits |
| `Darper-<versión>-windows-x64-avx2.zip` | `x86-64-v3` (AVX2, FMA, BMI2) | Intel Haswell (4.ª gen) o posterior, AMD Zen 1 o posterior |
| `Darper-<versión>-windows-x64-avx512.zip` | `x86-64-v4` (AVX-512 F/BW/DQ/VL) | Intel Skylake-X, Ice/Tiger/Rocket Lake (p. ej. i5-11400F), Sapphire Rapids; AMD Zen 4 y Zen 5 |

## Usar

1. Pon `darper.exe` **junto a `game_scarlett_master.exe`** en tu propia copia del juego.
2. Recomendado: una carpeta `D3D12\` al lado con `D3D12Core.dll` y `d3d12SDKLayers.dll` del paquete
   NuGet [`Microsoft.Direct3D.D3D12` 1.620.2](https://www.nuget.org/packages/Microsoft.Direct3D.D3D12/1.620.2).
3. Solo NVIDIA, una vez, en PowerShell **como administrador** en esa carpeta:
   `.\darper.exe nv-profile --mb 2048` (`--mb 1024` con 8-10 GB de VRAM).
4. Doble clic en `darper.exe`, o:
   `.\darper.exe run .\game_scarlett_master.exe --execute --console series-s`
   (`series-s` hasta 12 GB de VRAM, `series-x` con 16 GB o más; `darper recommend` te lo dice).
5. El primer arranque ofrece descargar DLSS y FSR. Espera a que el contador de shaders llegue al 100 %.

Teclas: `F1`/`F10` menú, `F3` estadísticas, `F7` primera persona.
Partidas: `%LOCALAPPDATA%\darper\data`. Logs para reportar un fallo: `darper zip-logs`.

## Tests

```powershell
cargo test --workspace     # ~2.230 tests; no hacen falta archivos del juego
```

## Hacer fork y experimentar

Es lo más útil que puedes hacer con Darper. Buenos puntos de partida: el compilador de shaders
(`crates/darper-shader/src/emit/lower.rs`, `emit/bitcode/opt.rs`; `darper translate --jobs 8` sirve
de benchmark), el ritmo de frames (`crates/darper-gpu/src/host.rs`, `frame.rs`; perfil `tracy`),
la memoria (`cardmem.rs`, `rebar_pool.rs`, `ramtrim.rs`) y el menú y la entrada
(`crates/darper-hle/src/settings/`). Lo que quedó pendiente de Darner está en
[docs/history/](docs/history/). Más en [CONTRIBUTING.md](CONTRIBUTING.md).

## Legal

Darper no contiene código, datos ni recursos de ningún juego y no está afiliado ni respaldado por
ningún desarrollador o editor ni por Microsoft. Úsalo solo con una copia del juego que te pertenezca
y según la ley de tu país. No se da soporte a copias piratas.

## Licencia y créditos

**GPL-3.0-or-later** ([LICENSE](LICENSE)). Todo el mérito técnico es de los colaboradores de Darner,
LarpCity, VIctory y del resto de proyectos listados en **[NOTICE.md](NOTICE.md)**; Darper solo juntó
su trabajo.
