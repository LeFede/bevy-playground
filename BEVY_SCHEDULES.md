# Bevy Schedules y Condiciones - Guía Completa

## 📅 Schedules Principales

### Core Schedules
- `PreStartup` - Antes del Startup
- `Startup` - Se ejecuta una sola vez al inicio de la app
- `PostStartup` - Después del Startup
- `First` - Primer schedule de cada frame
- `PreUpdate` - Antes del Update principal
- `Update` - Se ejecuta cada frame (principal game loop)
- `PostUpdate` - Después del Update
- `Last` - Último schedule de cada frame
- `FixedUpdate` - Se ejecuta a intervalos fijos (para física/simulación)
- `FixedPreUpdate` - Antes del FixedUpdate
- `FixedPostUpdate` - Después del FixedUpdate

### Render Schedules
- `ExtractSchedule` - Extrae datos del mundo principal al mundo de render
- `Render` - Schedule principal de renderizado
- `RenderSet::Queue` - Cola de comandos de render
- `RenderSet::PhaseSort` - Ordenamiento de fases de render
- `RenderSet::Prepare` - Preparación de recursos
- `RenderSet::Render` - Renderizado actual
- `RenderSet::Cleanup` - Limpieza post-render

## 🔄 Estados (States)

### Transiciones de Estado
- `OnEnter(State::Variant)` - Cuando entras a un estado específico
- `OnExit(State::Variant)` - Cuando sales de un estado específico
- `OnTransition { from: State::A, to: State::B }` - Transición específica entre estados
- `OnResume(State::Variant)` - Cuando un estado sub-estado vuelve a estar activo
- `OnPause(State::Variant)` - Cuando un estado sub-estado se pausa

### State Schedules
- `StateTransition` - Schedule donde ocurren las transiciones de estado
- `RunFixedMainLoop` - Para estados en fixed timestep

## 🎯 Condiciones de Ejecución (run_if)

### Condiciones de Estado
- `in_state(State::Variant)` - Mientras estés en un estado específico
- `state_exists::<S>()` - Si el tipo de estado existe
- `state_changed::<S>()` - Si el estado cambió en este frame
- `state_exists_and_equals(State::Variant)` - Existe y es igual a

### Condiciones de Recursos
- `resource_exists::<R>()` - Si existe el recurso
- `resource_added::<R>()` - Si el recurso fue agregado este frame
- `resource_changed::<R>()` - Si el recurso cambió
- `resource_exists_and_changed::<R>()` - Existe y cambió
- `resource_removed::<R>()` - Si el recurso fue removido
- `resource_equals(value)` - Si el recurso es igual a un valor

### Condiciones de Eventos
- `on_event::<E>()` - Si se disparó algún evento de tipo E
- `any_with_component::<C>()` - Si existe alguna entidad con componente C
- `component_added::<C>()` - Si se agregó el componente a alguna entidad

### Condiciones de Input
- `input_toggle_active(KeyCode)` - Toggle con tecla
- `input_just_pressed(KeyCode)` - Tecla recién presionada
- `input_pressed(KeyCode)` - Tecla mantenida presionada
- `input_just_released(KeyCode)` - Tecla recién soltada

### Condiciones de Tiempo
- `on_timer(Duration)` - Ejecutar cada X tiempo
- `once()` - Ejecutar solo una vez
- `on_fixed_timer(Duration)` - Timer con timestep fijo

### Operadores Lógicos
- `not(condition)` - Negación
- `and(cond1, cond2)` - Ambas deben ser true
- `or(cond1, cond2)` - Al menos una debe ser true
- `and_then(cond1, cond2)` - Evalúa cond2 solo si cond1 es true
- `or_else(cond1, cond2)` - Evalúa cond2 solo si cond1 es false

### Condiciones Custom
```rust
// Función custom que retorna bool
fn my_condition(/* sistemas params */) -> bool {
    true
}

app.add_systems(Update, my_system.run_if(my_condition));
```

## 🔧 System Sets

### Sets Predefinidos
- `ApplicationSet` - Para organizar sistemas de aplicación
- `InputSystem` - Sistemas de input
- `PreUpdateFlush` - Flush de comandos antes del update
- `PostUpdateFlush` - Flush de comandos después del update

### Configuración de Sets
```rust
#[derive(SystemSet, Debug, Hash, PartialEq, Eq, Clone)]
enum MySet {
    Input,
    Logic,
    Movement,
}

app.configure_sets(
    Update,
    (
        MySet::Input,
        MySet::Logic,
        MySet::Movement,
    ).chain() // Ejecutar en orden
);
```

## 🎮 Ejemplo Completo

```rust
use bevy::prelude::*;

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
enum GameState {
    #[default]
    Menu,
    Playing,
    Paused,
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_state::<GameState>()
        
        // Sistemas de inicio
        .add_systems(Startup, setup)
        .add_systems(PostStartup, late_setup)
        
        // Sistemas por estado
        .add_systems(OnEnter(GameState::Menu), setup_menu)
        .add_systems(OnExit(GameState::Menu), cleanup_menu)
        .add_systems(OnEnter(GameState::Playing), start_game)
        
        // Sistemas condicionales
        .add_systems(
            Update,
            (
                player_movement
                    .run_if(in_state(GameState::Playing))
                    .run_if(not(in_state(GameState::Paused))),
                
                pause_handler
                    .run_if(input_just_pressed(KeyCode::Escape)),
                
                ui_update
                    .run_if(resource_changed::<Score>()),
            )
        )
        
        // Sistema con timer
        .add_systems(
            Update,
            spawn_enemy
                .run_if(on_timer(Duration::from_secs(2)))
                .run_if(in_state(GameState::Playing))
        )
        
        // Sistemas de física
        .add_systems(FixedUpdate, physics_step)
        
        // Sistemas finales
        .add_systems(Last, cleanup_frame)
        
        .run();
}
```

## 📝 Notas Importantes

1. **Orden de Ejecución**: Los schedules se ejecutan en el orden listado arriba
2. **Performance**: Usar `run_if` es más eficiente que checkear condiciones dentro del sistema
3. **State Stack**: Bevy soporta stack de estados para sub-estados
4. **Command Flush**: Los comandos se ejecutan entre schedules automáticamente
5. **Sistema Paralelo**: Por defecto, los sistemas en el mismo schedule pueden ejecutarse en paralelo si no tienen conflictos

## 🔗 Métodos de Ordenamiento

- `.before(otro_sistema)` - Ejecutar antes que otro sistema
- `.after(otro_sistema)` - Ejecutar después de otro sistema  
- `.chain()` - Ejecutar sistemas en secuencia
- `.ambiguous_with(sistema)` - Permitir ejecución paralela explícitamente
- `.in_set(SystemSet)` - Agrupar en un set
- `.run_if(condition)` - Ejecución condicional

## 🎯 Pipes y Combinadores

- `.pipe(otro_sistema)` - Pasar output de un sistema como input de otro
- `.map(|In(input)| { })` - Transformar input
- `.chain_ignore_deferred()` - Encadenar ignorando sistemas diferidos