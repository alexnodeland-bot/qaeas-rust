# ADR-001: QuantumDevice Trait-Based Abstraction

**Date:** 2026-02-28  
**Status:** Proposed  
**Context:** How to support multiple quantum backends (IBM, IonQ, local simulator)  

## Problem

Need to support different quantum backends:
- **IBM Qiskit** (free tier, REST API)
- **IonQ** (higher fidelity, REST API, paid)
- **Local simulator** (free, works offline, for testing)

Three implementations, but all provide the same service: submit circuit → get fidelity measurement.

How to structure this without coupling to any single backend?

## Decision

**Use trait-based abstraction with factory pattern:**

```rust
pub trait QuantumDevice: Send + Sync {
    fn measure_fidelity(
        &self,
        candidate: &QuantumState,
        target: &QuantumState,
        n_shots: usize,
    ) -> Result<f32, QuantumError>;
    
    fn status(&self) -> Result<DeviceStatus, QuantumError>;
    fn error_model(&self) -> &ErrorModel;
}

pub enum QuantumBackend {
    IBM { credentials: IBMCredentials },
    IonQ { api_key: String },
    LocalSimulator,
}

impl QuantumBackend {
    pub fn build(self) -> Result<Box<dyn QuantumDevice>, QuantumError> {
        match self {
            Self::IBM { credentials } => Ok(Box::new(IBMDevice::new(credentials)?)),
            Self::IonQ { api_key } => Ok(Box::new(IonQDevice::new(api_key)?)),
            Self::LocalSimulator => Ok(Box::new(LocalSimulator::new())),
        }
    }
}
```

## Rationale

### Why Trait, Not Enum?

**Enum approach (brittle):**
```rust
pub enum QuantumDevice {
    IBM { client: IBMClient },
    IonQ { client: IonQClient },
    Simulator { state: Vec<Complex> },
}
```

Problems:
- Adding new backend requires changing enum + match statements everywhere
- Type safety lost (can't specialize on backend)
- Runtime dispatch feels wrong

**Trait approach (extensible):**
```rust
pub trait QuantumDevice { ... }
```

Benefits:
- New backend: just implement trait, existing code unchanged (Open/Closed principle)
- Compile-time type safety where possible
- Runtime dispatch only where needed
- Easy to test (mock implementations)

### Why factory_fn Instead of builder?

Simple factory is sufficient:
```rust
let device = QuantumBackend::IBM { credentials }.build()?;
```

No need for fluent builder here because:
- Each backend has different config structure
- Configuration happens at startup, not frequently
- Simplicity > flexibility

## Consequences

### Positive
- Adding new backend (Rigetti, D-Wave, Azure Quantum) requires only new `impl QuantumDevice`
- Existing code is agnostic to backend choice
- Easy to mock for testing
- Clear interface contract

### Negative
- Trait object overhead (vtable dispatch)
- Can't use associated types for backend-specific types
- Dynamic dispatch at runtime (minor performance cost)

## Validation

This design succeeds if:
- [ ] Trait compiles with ≥2 real backends (IBM + IonQ)
- [ ] Local simulator implements trait without issues
- [ ] Can swap backends at runtime without recompilation
- [ ] New backend can be added without touching existing code
- [ ] Error handling is consistent across backends

## Alternative: Macro-based Dispatch

**Considered:** Use macros to generate implementations for each backend
- **Rejected**: Adds complexity, trait approach is cleaner
- **Keep in mind:** If we have many backends with repeated code patterns

## Alternative: Generic Functions

**Considered:** Use generic type parameter instead of trait object
```rust
fn evolve_with_quantum<D: QuantumDevice>(device: D, ...) { ... }
```

- **Rejected**: Monomorphization would duplicate code across backends
- **Rejected**: Doesn't work well with runtime backend selection (e.g., from config file)
- **Use when:** Backend is known at compile time

---

## Decision: APPROVED

Trait-based abstraction with factory pattern.

Backends implemented as trait objects, swappable at runtime.
