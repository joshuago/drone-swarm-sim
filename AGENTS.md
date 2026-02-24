# Agent Guidelines for drone-swarm-sim

This document provides guidelines for AI agents working on the drone-swarm-sim Rust project.

## Build Commands

```bash
# Build the project (release mode)
cargo build --release

# Build the project (debug mode)
cargo build

# Run the main application
cargo run --release

# Run the formation generator
cargo run --bin generate-formations

# Check code without building
cargo check

# Run all tests
cargo test

# Run a specific test (pattern matching)
cargo test <test_name>

# Run tests for a specific module
cargo test <module_name>::

# Format code
cargo fmt

# Run clippy lints
cargo clippy -- -D warnings
```

## Project Structure

```
src/
├── main.rs              # Application entry point
├── app.rs               # Main application loop and window management
├── drone.rs             # Drone entity with animation logic
├── formation.rs         # Formation loading and generation
├── renderer.rs          # OpenGL rendering code
├── color_palette.rs     # 4096-color palette management
└── bin/
    └── generate_formations.rs  # CLI tool to generate formation JSON files

data/                    # Formation JSON files (dragon.json, rhino.json, butterfly.json)
```

## Code Style Guidelines

### Imports Order
1. External crate imports (gl, nalgebra, serde, winit, glutin)
2. Standard library imports (std::)
3. Internal crate imports (`crate::`)

Example:
```rust
use gl;
use nalgebra::{Matrix4, Vector3};
use std::ffi::CString;
use crate::color_palette::ColorPalette;
```

### Naming Conventions
- **Types**: PascalCase (`Drone`, `Formation`, `Renderer`)
- **Functions/Variables**: snake_case (`generate_cube`, `animation_progress`)
- **Constants**: UPPER_SNAKE_CASE (`DRONE_COUNT`, `TAU`)
- **Modules**: snake_case (`color_palette`, `formation`)

### Error Handling
- Use `Result` for recoverable errors
- Use `expect()` with descriptive messages for unrecoverable errors
- Use `Box<dyn std::error::Error>` for function return types when needed

```rust
pub fn load<P: AsRef<Path>>(path: P) -> Result<Self, Box<dyn std::error::Error>> {
    let content = fs::read_to_string(path)?;
    Ok(serde_json::from_str(&content)?)
}
```

### Unsafe Code
- Minimize `unsafe` blocks
- Document safety invariants with comments
- Only use unsafe for OpenGL FFI calls

### Structs and Impls
- Derive common traits: `Clone`, `Debug`, `Default`
- Implement `Default` explicitly when custom logic needed
- Use `#[allow(dead_code)]` for intentionally unused but public API

```rust
#[derive(Clone, Debug)]
pub struct Drone { ... }

impl Default for Drone {
    fn default() -> Self { Self::new() }
}

#[allow(dead_code)]
pub fn unused_but_public() { ... }
```

### Constants
- Define at module level with `pub const` when shared
- Use `usize` for counts, `f32` for math constants

```rust
pub const DRONE_COUNT: usize = 3000;
```

### Deprecation Handling
- Use `#[allow(deprecated)]` for necessary deprecated API usage
- Add comment explaining why deprecated API is needed

```rust
// winit's run() is deprecated but run_app() has different signature
#[allow(deprecated)]
let _ = event_loop.run(|event, elwt| { ... });
```

## Architecture Notes

- **Drone**: Core entity with position, color, and animation state
- **Formation**: Serializable 3D point cloud loaded from JSON
- **Renderer**: OpenGL 3.3+ based, uses point sprites for drones
- **App**: Main loop using winit/glutin for cross-platform windowing

## Dependencies

Key external crates:
- `nalgebra`: Linear algebra (vectors, matrices)
- `gl`: OpenGL bindings
- `glutin` + `winit`: Window and OpenGL context management
- `serde` + `serde_json`: Formation serialization

## Testing

Currently minimal test coverage. When adding tests:
- Place tests in `#[cfg(test)]` modules at bottom of files
- Use descriptive test names: `test_formation_load_valid_json`
- Test edge cases: empty formations, invalid paths, color bounds
