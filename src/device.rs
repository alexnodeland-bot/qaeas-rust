//! Abstract quantum device interface

use std::error::Error;

/// Quantum state representation
#[derive(Clone, Debug)]
pub struct QuantumState {
    /// Number of qubits
    pub n_qubits: usize,
    /// Circuit ID or description
    pub circuit_id: String,
}

/// Device status information
#[derive(Debug, Clone)]
pub struct DeviceStatus {
    /// Available qubits
    pub n_qubits: usize,
    /// Jobs in queue
    pub queue_depth: usize,
    /// Is device operational?
    pub is_available: bool,
}

/// Error model for quantum noise
#[derive(Debug, Clone)]
pub struct ErrorModel {
    /// Single-qubit gate error rate
    pub single_qubit_error: f32,
    /// Two-qubit gate error rate
    pub two_qubit_error: f32,
    /// Measurement error rate
    pub measurement_error: f32,
}

/// Quantum device errors
#[derive(Debug)]
pub enum QuantumError {
    /// API/network error
    APIError(String),
    /// Circuit compilation error
    CircuitError(String),
    /// Hardware unavailable
    HardwareUnavailable,
    /// Operation timeout
    Timeout,
}

impl std::fmt::Display for QuantumError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::APIError(e) => write!(f, "API error: {}", e),
            Self::CircuitError(e) => write!(f, "Circuit error: {}", e),
            Self::HardwareUnavailable => write!(f, "Hardware unavailable"),
            Self::Timeout => write!(f, "Operation timeout"),
        }
    }
}

impl Error for QuantumError {}

/// Abstract trait for quantum devices
pub trait QuantumDevice: Send + Sync {
    /// Measure fidelity |⟨ψ_candidate|ψ_target⟩|²
    ///
    /// # Arguments
    /// * `candidate`: Candidate quantum state
    /// * `target`: Target quantum state
    /// * `n_shots`: Number of measurement samples
    ///
    /// # Returns
    /// Fitness value in [0, 1]
    fn measure_fidelity(
        &self,
        candidate: &QuantumState,
        target: &QuantumState,
        n_shots: usize,
    ) -> Result<f32, QuantumError>;

    /// Get device status
    fn status(&self) -> Result<DeviceStatus, QuantumError>;

    /// Get error model for this device
    fn error_model(&self) -> &ErrorModel;
}

/// Supported quantum backends
#[derive(Debug, Clone)]
pub enum QuantumBackend {
    /// IBM Qiskit (REST API)
    IBM {
        /// API key
        api_key: String,
        /// Hub
        hub: String,
        /// Group
        group: String,
        /// Project
        project: String,
    },
    /// IonQ (REST API)
    IonQ {
        /// API key
        api_key: String,
    },
    /// Local simulator
    LocalSimulator,
}

impl QuantumBackend {
    /// Build a quantum device from backend specification
    pub fn build(self) -> Result<Box<dyn QuantumDevice>, QuantumError> {
        match self {
            Self::IBM { api_key, hub, group, project } => {
                // TODO: Implement IBM device
                Err(QuantumError::APIError("IBM backend not yet implemented".into()))
            }
            Self::IonQ { api_key } => {
                // TODO: Implement IonQ device
                Err(QuantumError::APIError("IonQ backend not yet implemented".into()))
            }
            Self::LocalSimulator => {
                // TODO: Implement local simulator
                Err(QuantumError::APIError("Local simulator not yet implemented".into()))
            }
        }
    }
}
