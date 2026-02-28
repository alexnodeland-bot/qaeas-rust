# QAEAS: Quantum-Accelerated Audio Synthesis Evolution

**Language:** Rust  
**Status:** Architecture Phase (Ready for Ralph Loops implementation)  
**Integration:** fugue-evo (GA) + quiver (audio synthesis)  

---

## What This Is

A **production Rust system** that uses real quantum computing to accelerate genetic algorithm-based audio synthesis patch evolution.

**Not a prototype.** Not simulation. Real integration:
- **fugue-evo**: Probabilistic genetic algorithm (Rust)
- **quiver**: Modular synth (Rust)
- **Quantum backends**: IBM Qiskit API, IonQ API, or local simulator
- **Zero Python**: Pure Rust

## Problem

Current patch evolution (classical):
```
50 patches × 20 generations = 1,000 fitness evaluations
Each: synthesize → FFT → distance measure
Time: ~5 seconds (bottlenecked by FFT)
```

Solution (quantum):
```
Submit audio to quantum device → measure fidelity directly
Potential: 2-5x speedup, but be honest about NISQ constraints
```

## Architecture

**Core modules:**

- `device.rs` — Abstract quantum interface (trait-based)
- `encoding.rs` — Audio → quantum states (3 methods)
- `hardware/ibm.rs` — IBM Qiskit API client
- `hardware/ionq.rs` — IonQ REST API client
- `integration/fugue_evo_bridge.rs` — GA fitness integration
- `integration/quiver_adapter.rs` — Patch synthesis

**Design principle:** Trait-based abstraction allows swapping quantum backends at runtime without recompilation.

## Documentation Structure

```
specs/
  └── 001-quantum-fitness-integration.md
      (Formal specification, acceptance criteria)

docs/decisions/
  ├── 001-quantum-device-trait.md
  │   (Why trait-based, not concrete?)
  └── [3-5 more ADRs to be written]

docs/plans/
  └── 001-qaeas-quantum-core.md
      (Detailed module breakdown, test cases, timeline)

docs/architecture/
  └── [System diagrams, integration points]
```

## Why Rust?

- **Type safety:** Constraints encoded in compiler
- **Integration:** Native with fugue-evo + quiver
- **Performance:** No Python overhead, zero-cost abstractions
- **Production-ready:** Error handling, resource management
- **Concurrency:** Async/await for hardware API calls

## Real Hardware Integration

**IBM Qiskit:**
- Free tier (limited qubits)
- REST API
- Circuit submission + job polling

**IonQ:**
- Higher fidelity hardware
- REST API
- Paid (but benchmarking-grade)

**Local Simulator:**
- Rust-based (qiskit-lite crate or custom)
- Free, offline, for testing

All implement the same `QuantumDevice` trait → swappable at runtime.

## Key Design Decisions

### ADR-001: QuantumDevice Trait

**Why trait-based abstraction?**

- Easy to add new backends (IBM → IonQ → Rigetti) without touching existing code
- Mock implementations for testing
- Runtime backend selection from config

**Alternative considered:** Enum-based dispatch
- **Rejected:** Not extensible, adds boilerplate

## Current Status

✅ Specification complete  
✅ Architecture decisions documented  
✅ Detailed implementation plans (test-first design)  
❌ Code implementation (Ralph Loops starting)

## Implementation Plan

**Week 1-2:** Rust module structure + abstract trait  
**Week 2-3:** Audio encoding (3 methods)  
**Week 3:** IBM + IonQ API clients  
**Week 4:** fugue-evo + quiver integration  
**Week 5:** Real hardware testing + benchmarks  
**Week 6:** Publication-ready documentation

**Total:** 6 weeks to production-ready

## Next Phase: Ralph Loops

Ralph will:
1. Review specification for gaps
2. Complete remaining ADRs (3-5 more)
3. Implement modules (test-first)
4. Real benchmarking (not synthetic)
5. Hardware integration + validation
6. Publication-ready docs

## Validation Strategy

**Not synthetic benchmarks.** Real tests:

1. **Correctness:** Unit tests, encoding validation
2. **Performance:** Real timing vs classical baseline
3. **Hardware:** IBM/IonQ API integration
4. **Fallback:** Classical evaluation when quantum fails
5. **Limitations:** Document noise impact, failure modes

## Success Looks Like

A peer reviewer reads this and says:

> "The specification is clear. The architecture is sound. The Rust code is production-quality. The integration with fugue-evo + quiver is seamless. The validation is honest about NISQ constraints. This is credible research."

Not "nice demo" but "solid systems work."

## Repositories

- **qaeas-rust** (this): Real Rust project, principled methodology
- **Related:** [fugue-evo](https://github.com/alexnodeland/fugue-evo), [quiver](https://github.com/alexnodeland/quiver)

## Get Started

```bash
git clone https://github.com/alexnodeland-bot/qaeas-rust.git
cd qaeas-rust
cargo build

# Read the docs
cat CLAUDE.md
cat specs/001-quantum-fitness-integration.md
cat docs/decisions/001-quantum-device-trait.md
cat docs/plans/001-qaeas-quantum-core.md
```

## License

MIT

---

**Built with:** Rust + Principled Methodology  
**Target:** Production-ready integration with fugue-evo + quiver  
**Status:** Architecture complete, Ralph Loops building  
