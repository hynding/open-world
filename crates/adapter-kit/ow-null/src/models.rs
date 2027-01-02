//! A model adapter that decodes nothing.

use ow_port_models::{ModelData, ModelError, ModelLimits, ModelPort};

/// A model adapter with no decoders. Every file is reported as unsupported,
/// and the core draws a placeholder instead.
#[derive(Debug, Default)]
pub struct NullModels;

impl ModelPort for NullModels {
    fn supported_extensions(&self) -> Vec<String> {
        Vec::new()
    }

    fn decode(&self, _bytes: &[u8], _limits: ModelLimits) -> Result<ModelData, ModelError> {
        Err(ModelError::Unsupported(
            "model decoding in the null adapter".to_owned(),
        ))
    }
}
