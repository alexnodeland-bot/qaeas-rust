# QAEAS: Quantum-Accelerated Audio Synthesis Evolution

**Module Type:** core  
**Language:** Rust (not Python)  
**Status:** Architecture Phase  
**Integration:** fugue-evo + quiver  

## What This Is

A **real system** that uses quantum computing to accelerate patch evolution in quiver (audio synthesis) using fugue-evo's genetic algorithm engine.

**Not a toy.** This lives in production:
- fugue-evo: Probabilistic GA (Rust)
- quiver: Modular synth (Rust)
- New: Quantum fitness evaluation (Rust interface to real quantum hardware)

## Problem

Current workflow (classical):
```
quiver patch → render audio → FFT → spectral distance → fitness (slow)
```

Bottleneck: FFT-based fitness evaluation is O(n log n) per patch, repeated 50 patches × 20 generations = 1,000 evals ≈ 5 seconds.

## Solution

Quantum acceleration (real hardware):
```
quiver patch 
  → render audio (quiver)
  → encode to quantum state (our code)
  → submit to quantum hardware (IBM, IonQ API)
  → measure fidelity
  → convert to fitness value
  → feed to fugue-evo
```

No simulation. Real quantum hardware or honest local simulation.

## Architecture

**Rust crate structure:**
```
qaeas-quantum/
├── src/
│   ├── lib.rs                    # Public API
│   ├── quantum_interface.rs      # Abstract quantum trait
│   ├── audio_encoding.rs         # Audio → quantum state
│   ├── hardware/
│   │   ├── ibm.rs               # IBM Qiskit API client
│   │   ├── ionq.rs              # IonQ REST API
│   │   └── simulator.rs          # Local Rust simulator (qiskit-lite)
│   ├── fitness/
│   │   ├── swap_test.rs         # Swap test circuit
│   │   └── qaoa.rs              # QAOA variant
│   └── integration/
│       ├── fugue_evo.rs         # fugue-evo bridge
│       └── quiver_adapter.rs    # quiver patch → quantum
├── tests/                        # Real validation tests
└── benches/                      # Real benchmarks
```

## Key Decisions

1. **No Python simulation** 
   - Real quantum hardware (IBM, IonQ)
   - OR Rust native simulator (qiskit-lite crate)
   - No synthetic "46% speedup" claims

2. **Clean quantum interface**
   - Trait: `QuantumDevice`
   - Implementations: `IBMQuantumDevice`, `IonQDevice`, `LocalSimulator`
   - Swappable backends

3. **Integration, not isolation**
   - Direct fugue-evo integration (GA loop uses quantum fitness)
   - Direct quiver integration (patch synthesis → quantum encode)
   - Not a separate tool, part of the pipeline

4. **Honest about constraints**
   - NISQ limitations explicit
   - Error rates documented
   - When quantum fails → fallback to classical

## Why Rust?

- Type safety (encode constraints in compiler)
- Integration with fugue-evo + quiver (native)
- Performance (no GIL, no overhead)
- Production-ready (error handling, resource management)

## Not Included (Scope Boundary)

- ~~Python simulation~~ (not needed, use real hardware or native Rust)
- ~~QCSim integration~~ (toy project, skip)
- ~~Synthetic benchmarks~~ (test against real quantum API)
- ~~"46% speedup"~~ (measure real performance, be honest)

## Success Criteria

- [ ] Compiles to zero-cost abstraction
- [ ] Works with real quantum hardware (IBM, IonQ)
- [ ] OR local simulator works correctly
- [ ] fugue-evo GA uses quantum fitness seamlessly
- [ ] quiver patches evolve with quantum acceleration
- [ ] Error rates measured, documented
- [ ] When quantum fails, classical fallback works
- [ ] End-to-end example: run full synthesis evolution

## Next Phase

1. **Design** quantum interface (trait-based)
2. **Implement** audio encoding (real Rust code)
3. **Implement** hardware clients (IBM REST API, IonQ)
4. **Implement** local simulator (if needed)
5. **Integration** with fugue-evo + quiver
6. **Validation** against real quantum hardware
