//! A codec adapter that reads and writes JSON and nothing else.

use crate::json;
use ow_port_codec::{CodecError, CodecPort, DataFormat, Value};
use ow_port_render::TextureData;

/// A codec adapter with a built-in JSON reader and writer. It has no image
/// decoders and does not read RON.
#[derive(Debug, Default)]
pub struct NullCodec;

impl CodecPort for NullCodec {
    fn data_formats(&self) -> Vec<DataFormat> {
        vec![DataFormat::Json]
    }

    fn decode_data(&self, format: DataFormat, bytes: &[u8]) -> Result<Value, CodecError> {
        match format {
            DataFormat::Json => json::parse(bytes),
            DataFormat::Ron => Err(CodecError::UnsupportedFormat("RON".to_owned())),
        }
    }

    fn encode_data(&self, format: DataFormat, value: &Value) -> Result<Vec<u8>, CodecError> {
        match format {
            DataFormat::Json => Ok(json::write(value)),
            DataFormat::Ron => Err(CodecError::UnsupportedFormat("RON".to_owned())),
        }
    }

    fn decode_image(&self, _bytes: &[u8], _max_size: u32) -> Result<TextureData, CodecError> {
        Err(CodecError::UnsupportedFormat("images".to_owned()))
    }
}
