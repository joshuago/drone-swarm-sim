# Drone Swarm Fireworks Simulation

An in-silico study of drone swarm dynamics and the associated challenges and
complexities of coordinating large numbers of autonomous units. This
self-contained simulation demonstrates formation flying, transitions, and
visual effects using thousands of simulated drones.

## Overview

This project simulates a swarm of 3,000 drones performing coordinated aerial
displays similar to fireworks shows. Drones transition smoothly between
different 3D formations (dragon, rhino, butterfly) with animated color patterns
and dynamic positioning.

## Features

- **3,000 Simulated Drones**: Large-scale swarm coordination
- **Multiple Formations**: Pre-built formations including dragon, rhino, and butterfly shapes
- **Smooth Transitions**: Animated morphing between formations
- **Dynamic Coloring**: 4096-color palette with animated color cycling
- **Real-time Rendering**: OpenGL-based visualization with point sprite rendering
- **Self-Contained**: Includes all data files needed for demonstration
- **Cross-Platform**: Supports macOS and Linux

## Requirements

- Rust 1.75+ (2024 edition)
- OpenGL 3.3+ capable graphics
- macOS or Linux

## Installation

```bash
# Clone the repository
git clone <repository-url>
cd drone-swarm-sim

# Build in release mode (recommended)
cargo build --release

# Or build in debug mode
cargo build
```

## Usage

### Run the Main Simulation

```bash
cargo run --release
```

This launches the drone swarm visualization window showing the animated
formation display.

### Generate Custom Formations

```bash
cargo run --bin generate-formations
```

This tool generates formation JSON files that can be loaded by the main
simulation.

## Project Structure

```
drone-swarm-sim/
├── Cargo.toml              # Rust package configuration
├── Cargo.lock              # Dependency lock file
├── data/                   # Formation data files
│   ├── dragon.json         # Dragon formation
│   ├── rhino.json          # Rhino formation
│   └── butterfly.json      # Butterfly formation
├── src/
│   ├── main.rs             # Application entry point
│   ├── app.rs              # Main application loop and window management
│   ├── drone.rs            # Drone entity with animation logic
│   ├── formation.rs        # Formation loading and generation
│   ├── renderer.rs         # OpenGL rendering code
│   ├── color_palette.rs    # 4096-color palette management
│   └── bin/
│       └── generate_formations.rs  # CLI tool to generate formations
└── target/                 # Build artifacts
```

## Technical Details

### Architecture

- **OpenGL Rendering**: Uses OpenGL 3.3+ with point sprites for efficient drone rendering
- **Linear Algebra**: Powered by `nalgebra` for 3D transformations and positioning
- **Windowing**: Cross-platform window and context management via `glutin` and `winit`
- **Serialization**: Formation data stored as JSON using `serde`

### Key Components

| Module | Purpose |
|--------|---------|
| `app.rs` | Main event loop, window management, state updates |
| `drone.rs` | Individual drone state, position, color, and animation |
| `formation.rs` | 3D point cloud definitions, loading, and generation |
| `renderer.rs` | OpenGL shaders, buffer management, and rendering |
| `color_palette.rs` | Color cycling and palette management |

### Data Format

Formations are stored as JSON files containing arrays of 3D points:

```json
[
  {"x": 1.0, "y": 2.0, "z": 3.0},
  {"x": 4.0, "y": 5.0, "z": 6.0},
  ...
]
```

## Platform Support

- **macOS**: Fully supported
- **Linux**: Fully supported
- **Windows**: Not tested (may work with modifications)

## Development

### Build Commands

```bash
# Check code without building
cargo check

# Run tests
cargo test

# Format code
cargo fmt

# Run clippy lints
cargo clippy -- -D warnings
```

## License

`drone-swarm-sim` is under the MIT license.

## Acknowledgments

This simulation demonstrates concepts related to:
- Swarm robotics and collective behavior
- Real-time graphics rendering
- 3D animation and interpolation
- GPU-accelerated particle systems
