# 🚀 Optimizaciones de Build para Bevy

## Cambios Aplicados

### 1. **Dynamic Linking** ✅
- Activado `dynamic_linking` en Bevy
- Reduce tiempo de linking de ~10s a ~0.5s
- Solo funciona en modo desarrollo

### 2. **Perfiles de Compilación** ✅
- **dev**: Optimizado para builds rápidas con algo de performance
- **fast-compile**: Ultra rápido para iteración (usa con `cargo dev`)
- **release**: Máxima optimización para producción

### 3. **Linker LLD** ✅
- Configurado LLD (más rápido que el linker default)
- Reduce tiempo de linking significativamente

## Cómo Usar

```bash
# Desarrollo rápido
cargo dev

# Build normal
cargo build

# Release optimizado
cargo build --release
```

## Tiempos Esperados

- **Primera build**: ~30-60s (descarga y compila dependencias)
- **Builds incrementales**: ~2-5s
- **Con cambios en Bevy**: ~10-15s

## Tips Adicionales

### Si las builds siguen lentas:

1. **Instalar LLD** (si no lo tienes):
```bash
# Ubuntu/Debian
sudo apt install lld clang

# Fedora
sudo dnf install lld clang

# macOS
brew install llvm

# Windows
# Viene con Rust toolchain
```

2. **Usar sccache** (caché de compilación):
```bash
cargo install sccache
export RUSTC_WRAPPER=sccache
```

3. **Reducir features de Bevy**:
```toml
# Solo incluir lo necesario
bevy = { 
    version = "0.16.1", 
    default-features = false,
    features = ["bevy_winit", "x11", "bevy_core_pipeline", "bevy_render"]
}
```

4. **Usar cargo-watch** para recompilación automática:
```bash
cargo install cargo-watch
cargo watch -x run
```

## Perfiles Disponibles

- `cargo build` - Desarrollo con optimizaciones básicas
- `cargo run --profile fast-compile` - Máxima velocidad de compilación
- `cargo build --release` - Producción optimizada

## Nota sobre Dynamic Linking

⚠️ **IMPORTANTE**: Dynamic linking solo funciona en desarrollo. Para distribuir tu juego, compila sin esta feature:

```toml
# Para producción, cambiar a:
bevy = "0.16.1"  # Sin dynamic_linking
```