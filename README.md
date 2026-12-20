
![Pod](assets/Pod_banner.png)

# Pod

Pod is an experimental 3D engine written in Rust, built from first principles.

Its goal is to provide the foundations for creating ambitious interactive worlds, simulations, and games — with control over the technology behind them, from low-level systems to high-level development tools.

Pod is being developed incrementally, with an emphasis on correctness, performance, deliberate architecture, and long-term extensibility.

> **Status:** Early development. Pod is an evolving engineering project, not a production-ready engine. APIs and architecture are subject to change.

## Vision

The ambition behind Pod extends beyond rendering a scene or running a game.

The long-term goal is a complete engine and development environment capable of supporting complex, large-scale interactive experiences.

That means more than a renderer and a physics simulation. It means the systems required to create, inspect, build, optimize, and distribute a complete game.

The engine and its tools should work together without becoming inseparable: the runtime executes experiences, while dedicated development applications provide the environment to create and manage them.

## Current foundations

Pod is being built from the ground up, one subsystem at a time.

| System | Current work |
|---|---|
| **Mathematics** | Vector, matrix, quaternion, and large-world coordinate foundations. |
| **Physics** | Rigid bodies, collision detection, contact generation, and simulation. |
| **Rendering** | GPU rendering with `wgpu`, mesh rendering, instancing, depth, HDR targets, and post-processing. |
| **Engine core** | Fixed-step simulation loop. |

These systems are actively evolving. Their current implementations are foundations, not finished feature sets.

## Architecture

Pod is organized as a Rust workspace, with subsystems separated by responsibility.

```text
pod/
├── crates/
│   ├── engine-core/       # Core engine systems
│   ├── engine-math/       # Mathematics and spatial foundations
│   ├── engine-physics/    # Physics simulation
│   └── engine-render/     # GPU rendering
│
├── entry/                 # Runnable application
│
└── Cargo.toml
```

The architecture is intended to evolve into a modular engine with clear boundaries between its runtime, systems, and development tools.

## Designed for what comes next

Future capabilities should not require fundamental systems to be redesigned from scratch.

Even while implementing the foundations, Pod considers the requirements of systems that will depend on them later.

Examples include:

- **Stable identity and handles:** distinguish persistent object identity from temporary runtime storage handles.
- **Events and queries:** allow independent systems and development tools to observe and interact with the engine.
- **Serialization:** support versioned, human-readable scene and project data.
- **Asset management:** provide a foundation for importing, identifying, loading, and managing resources.
- **Runtime inspection:** make engine state accessible to external development tools.
- **Streaming:** support progressively loading world and asset data under controlled resource budgets.
- **Clear system boundaries:** allow future applications and tools to interact with the engine without depending on its internal implementation.

These are architectural considerations, not claims that every capability is already implemented.

## Future direction

The long-term scope of Pod includes several major areas.

### Engine systems

- Advanced physics and collision simulation
- Large-world coordinates and world streaming
- Hierarchical scene management
- Animation and character systems
- Advanced rendering, lighting, and shadows
- Virtualized geometry and GPU-driven rendering
- Audio and input systems
- Resource management and performance profiling

### Development tools

The engine is intended to support a dedicated editor application, separate from the runtime.

The editor should eventually provide tools for creating and organizing scenes, inspecting entities, managing assets, configuring systems, and debugging experiences.

Other planned capabilities include:

- Scripting and gameplay extensibility
- Integrated UI systems
- Scene and asset inspection
- Visual debugging and profiling
- Project management and build tools

The goal is not to build every development tool immediately. It is to establish foundations that make their eventual integration natural.

### Runtime and distribution

Pod is also intended to support the practical requirements of shipping a complete game:

- Efficient compiled builds
- Progressive asset and world loading
- Controlled CPU, RAM, and VRAM usage
- Content packaging and incremental updates
- Performance testing and profiling
- Windows and Linux support

## Design principles

- **Build from first principles.** Understand and control the foundations rather than hiding complexity behind existing engines.
- **Design for the future.** Consider the needs of future systems while building today's foundations.
- **Correctness matters.** Prioritize predictable behavior, explicit contracts, and thorough testing.
- **Performance is an architectural concern.** Resource usage, scalability, and efficiency should influence design from the beginning.
- **Modularity without fragmentation.** Give systems clear responsibilities and interfaces while keeping the engine coherent.
- **Incremental engineering.** Build, test, measure, and refine each foundation before depending on it elsewhere.

## Development

Pod uses Rust 2024 and Cargo's workspace resolver 3.

### Requirements

- Rust stable toolchain
- A GPU and graphics driver supported by `wgpu`
- Cargo

### Build and run

```bash
git clone https://github.com/sansoune/game-engine.git
cd game-engine
cargo run -p entry
```

## Project status

Pod is a long-term engineering project under active development.

Its architecture, priorities, and implementation will evolve as the underlying systems mature. The roadmap describes intended direction rather than fixed delivery dates.

---

**Pod — Build worlds worth playing.**