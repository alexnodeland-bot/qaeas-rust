#![doc = include_str!("../CLAUDE.md")]
#![warn(missing_docs)]

//! # QAEAS: Quantum-Accelerated Audio Synthesis Evolution
//!
//! A Rust library for quantum-accelerated fitness evaluation in genetic algorithm-based
//! audio synthesis patch evolution.
//!
//! ## Integration
//!
//! - **fugue-evo**: Probabilistic genetic algorithm engine
//! - **quiver**: Modular audio synthesis library
//! - **Quantum backends**: IBM Qiskit, IonQ, local simulator
//!
//! ## Example
//!
//! ```ignore
//! use qaeas_quantum::{QuantumBackend, AudioEncoder, EncodingType};
//! use fugue_evo::*;
//!
//! // Initialize quantum backend
//! let backend = QuantumBackend::LocalSimulator;
//! let device = backend.build()?;
//!
//! // Create fitness function
//! let encoder = AudioEncoder::new(EncodingType::Harmonic);
//! let fitness = QuantumFitness::new(device, encoder, &target_audio)?;
//!
//! // Use with fugue-evo GA
//! let mut ga = GeneticAlgorithm::new(fitness);
//! let best = ga.evolve(n_generations);
//! ```

pub mod device;
pub mod encoding;
pub mod hardware;
pub mod integration;

pub use device::{QuantumDevice, QuantumState, QuantumError, QuantumBackend};
pub use encoding::{AudioEncoder, EncodingType, EncodingError};

/// Error types for QAEAS
#[derive(Debug, thiserror::Error)]
pub enum QAEASError {
    #[error("Quantum device error: {0}")]
    Device(#[from] QuantumError),

    #[error("Encoding error: {0}")]
    Encoding(#[from] EncodingError),

    #[error("Integration error: {0}")]
    Integration(String),
}
