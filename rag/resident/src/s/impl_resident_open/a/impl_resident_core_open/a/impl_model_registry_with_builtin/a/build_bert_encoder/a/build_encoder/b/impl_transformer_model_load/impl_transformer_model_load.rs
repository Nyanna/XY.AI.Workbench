use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::config_fields::ConfigFields;
use crate::a::d_type::DTypeD;
use crate::a::device_handle::DeviceHandle;
use crate::c::model_descriptor::ModelDescriptor;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::parsed_config::ParsedConfig;
use crate::a::transformer_error::TransformerError;
use crate::b::transformer_model::TransformerModel;
use crate::c::weight_error::WeightError;
use crate::c::weight_file::WeightFile;
use crate::b::weight_info::WeightInfo;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::load_error_transformer::load_errorTransformer;
use crate::s::impl_resident_open::a::impl_resident_core_open::a::impl_model_registry_with_builtin::a::build_bert_encoder::a::build_encoder::b::impl_transformer_model_load::a::to_lib_dtype::to_lib_dtype;
use crate::a::device_kind::DeviceKind as DeviceClass;
use candle_core::DType as LibDType;
use candle_core::Device;
use candle_core::Error as E;
use candle_core::Error;
use candle_nn::VarBuilder;
use candle_transformers::models::bert::BertModel;
use candle_transformers::models::bert::Config;
use candle_transformers::models::bert::HiddenAct;
use serde_json::Value;
use std::clone::Clone;
use std::cmp::PartialEq;
use std::convert::Into;
use std::default::Default;
use std::iter::Iterator;
use std::mem::drop;
use std::ops::Fn;
use std::option::Option::None;
use std::option::Option::Some;
use std::option::Option;
use std::path::Path;
use std::result::Result::Err;
use std::result::Result::Ok;
use std::result::Result;
use std::string::String;
use std::string::ToString;
use std::vec::Vec;
use candle_core::Error::CannotFindTensor;
use candle_core::Error::Context;
use candle_core::Error::WithBacktrace;
use candle_core::Error::WithPath;
use candle_transformers::models::bert::HiddenAct::Gelu;
use candle_transformers::models::bert::HiddenAct::GeluApproximate;
use candle_transformers::models::bert::HiddenAct::Relu;
use crate::a::transformer_error::TransformerError::Incompatible;
use crate::a::transformer_error::TransformerError::WeightNameMismatch;
use serde_json::from_str;
use std::fs::read_to_string;
use std::panic::catch_unwind;

impl TransformerModel {
    pub(crate) fn load(
        desc: &ModelDescriptor,
        class: DeviceClass,
    ) -> Result<TransformerModel, TransformerError> {
        let ParsedConfig { config, model_type, position_embedding_type } = read_config(
            &desc.config_path,
        )?;
        if model_type != "bert" {
            return Err(
                incompatibleTransformer(
                    format!("modeltyp muss \"bert\" sein (gefunden: \"{model_type}\")"),
                ),
            );
        }
        if config.hidden_size != desc.dimension {
            return Err(
                incompatibleTransformer(
                    format!(
                        "hidden_size {} passt nicht zur Dimension {} des Modellbeschreibers",
                        config.hidden_size, desc.dimension
                    ),
                ),
            );
        }
        if desc.max_seq_len > config.max_position_embeddings {
            return Err(
                incompatibleTransformer(
                    format!(
                        "max_seq_len {} überschreitet max_position_embeddings {}", desc
                        .max_seq_len, config.max_position_embeddings
                    ),
                ),
            );
        }
        if desc.architecture != "bert" {
            return Err(
                incompatibleTransformer(
                    format!(
                        "architektur muss \"bert\" sein (gefunden: \"{}\")", desc
                        .architecture
                    ),
                ),
            );
        }
        if config.hidden_size % config.num_attention_heads != 0 {
            return Err(
                incompatibleTransformer(
                    format!(
                        "hidden_size {} ist nicht durch num_attention_heads {} teilbar",
                        config.hidden_size, config.num_attention_heads
                    ),
                ),
            );
        }
        if position_embedding_type != "absolute" {
            return Err(
                incompatibleTransformer(
                    format!(
                        "position_embedding_type muss \"absolute\" sein (gefunden: \"{position_embedding_type}\")"
                    ),
                ),
            );
        }
        let (device, handle) = match class {
            DeviceClass::CpuKind => (Device::Cpu, DeviceHandle::CpuHandle),
            DeviceClass::GpuKind => open_gpu()?,
        };
        let dtype = desc.compute_dtype(class);
        let lib_dtype = to_lib_dtype(dtype);
        if !matches!(lib_dtype, LibDType::F32 | LibDType::F16 | LibDType::BF16) {
            return Err(
                incompatibleTransformer(
                    format!(
                        "Datentyp {dtype:?} ist kein Compute-Datentyp (erlaubt: F32, F16, BF16)"
                    ),
                ),
            );
        }
        if desc.weight_paths.is_empty() {
            return Err(load_errorTransformer("keine Gewichtsdateien angegeben"));
        }
        let mut files = Vec::with_capacity(desc.weight_paths.len());
        for path in &desc.weight_paths {
            let file = WeightFile::open(path)
                .map_err(|e| load_errorTransformer(
                    format!("Gewichtsdatei {}: {e}", path.display()),
                ))?;
            files.push(file);
        }
        let has = |name: &str| files.iter().any(|f| f.info(name).is_some());
        let prefix = if !has("embeddings.word_embeddings.weight")
            && has("bert.embeddings.word_embeddings.weight")
        {
            "bert."
        } else {
            ""
        };
        for name in expected_tensor_names(prefix, config.num_hidden_layers) {
            if !has(&name) {
                return Err(WeightNameMismatch {
                    name,
                });
            }
        }
        drop(files);
        let vb = unsafe {
            VarBuilder::from_mmaped_safetensors(&desc.weight_paths, lib_dtype, &device)
        }
            .map_err(map_load_error)?;
        let vb = if prefix.is_empty() { vb } else { vb.pp("bert") };
        let model = BertModel::load(vb, &config).map_err(map_load_error)?;
        Ok(TransformerModel {
            model,
            device,
            hidden: config.hidden_size,
            max_seq_len: desc.max_seq_len,
            config,
            handle,
            dtype,
        })
    }
}

pub(crate) fn expected_tensor_names(prefix: &str, layers: usize) -> Vec<String> {
    let mut names = Vec::with_capacity(5 + layers * 16);
    for part in ["word_embeddings", "position_embeddings", "token_type_embeddings"] {
        names.push(format!("{prefix}embeddings.{part}.weight"));
    }
    for kind in ["weight", "bias"] {
        names.push(format!("{prefix}embeddings.LayerNorm.{kind}"));
    }
    const LAYER_PARTS: [&str; 8] = [
        "attention.self.query",
        "attention.self.key",
        "attention.self.value",
        "attention.output.dense",
        "attention.output.LayerNorm",
        "intermediate.dense",
        "output.dense",
        "output.LayerNorm",
    ];
    for i in 0..layers {
        for part in LAYER_PARTS {
            for kind in ["weight", "bias"] {
                names.push(format!("{prefix}encoder.layer.{i}.{part}.{kind}"));
            }
        }
    }
    names
}

pub(crate) fn incompatibleTransformer(reason: impl Into<String>) -> TransformerError {
    Incompatible {
        reason: reason.into(),
    }
}

pub(crate) fn map_load_error(e: Error) -> TransformerError {
    match missing_tensor(&e) {
        Some(name) => {
            WeightNameMismatch {
                name,
            }
        }
        None => load_errorTransformer(e.to_string()),
    }
}

pub(crate) fn missing_tensor(e: &Error) -> Option<String> {
    match e {
        CannotFindTensor { path } => Some(path.clone()),
        Context { inner, .. }
        | WithPath { inner, .. }
        | WithBacktrace { inner, .. } => missing_tensor(inner),
        _ => None,
    }
}

pub(crate) fn open_gpu() -> Result<(Device, DeviceHandle), TransformerError> {
    match catch_unwind(|| Device::new_cuda(0)) {
        Ok(Ok(device)) => Ok((device, DeviceHandle::GpuHandle(0))),
        Ok(Err(e)) => Err(load_errorTransformer(format!("GPU-Device 0 nicht verfügbar: {e}"))),
        Err(_) => {
            Err(
                load_errorTransformer(
                    "GPU-Device 0 nicht verfügbar: Treiber-Initialisierung fehlgeschlagen",
                ),
            )
        }
    }
}

pub(crate) fn parse_hidden_act(name: &str) -> Option<HiddenAct> {
    match name {
        "gelu" => Some(Gelu),
        "gelu_new" | "gelu_pytorch_tanh" | "gelu_fast" => {
            Some(GeluApproximate)
        }
        "relu" => Some(Relu),
        _ => None,
    }
}

pub(crate) fn read_config(path: &Path) -> Result<ParsedConfig, TransformerError> {
    let shown = path.display().to_string();
    let text = read_to_string(path)
        .map_err(|e| load_errorTransformer(format!("Config {shown} nicht lesbar: {e}")))?;
    let value: Value = from_str(&text)
        .map_err(|e| load_errorTransformer(
            format!("Config {shown} ist kein gültiges JSON: {e}"),
        ))?;
    let obj = value
        .as_object()
        .ok_or_else(|| load_errorTransformer(format!("Config {shown}: JSON-Objekt erwartet")))?;
    let fields = ConfigFields { obj, path: shown };
    let model_type = match fields.present("model_type") {
        None => return Err(fields.problem("model_type", "fehlt")),
        Some(v) => {
            v.as_str()
                .ok_or_else(|| fields.problem("model_type", "ist keine Zeichenkette"))?
                .to_string()
        }
    };
    let hidden_size = fields.required_positive("hidden_size")?;
    let num_hidden_layers = fields.required_positive("num_hidden_layers")?;
    let num_attention_heads = fields.required_positive("num_attention_heads")?;
    let intermediate_size = fields.required_positive("intermediate_size")?;
    let vocab_size = fields.required_positive("vocab_size")?;
    let max_position_embeddings = fields.required_positive("max_position_embeddings")?;
    let defaults = Config::default();
    let hidden_act = match fields.optional_str("hidden_act")? {
        None => defaults.hidden_act,
        Some(name) => {
            parse_hidden_act(name)
                .ok_or_else(|| {
                    fields.problem("hidden_act", &format!("unbekannt: \"{name}\""))
                })?
        }
    };
    let type_vocab_size = fields
        .optional_unsigned("type_vocab_size", defaults.type_vocab_size)?;
    if type_vocab_size == 0 {
        return Err(fields.problem("type_vocab_size", "muss größer als 0 sein"));
    }
    let position_embedding_type = fields
        .optional_str("position_embedding_type")?
        .unwrap_or("absolute")
        .to_string();
    let config = Config {
        vocab_size,
        hidden_size,
        num_hidden_layers,
        num_attention_heads,
        intermediate_size,
        hidden_act,
        hidden_dropout_prob: fields
            .optional_float("hidden_dropout_prob", defaults.hidden_dropout_prob)?,
        max_position_embeddings,
        type_vocab_size,
        initializer_range: fields
            .optional_float("initializer_range", defaults.initializer_range)?,
        layer_norm_eps: fields
            .optional_float("layer_norm_eps", defaults.layer_norm_eps)?,
        pad_token_id: fields.optional_unsigned("pad_token_id", defaults.pad_token_id)?,
        model_type: Some(model_type.clone()),
        ..defaults
    };
    Ok(ParsedConfig {
        config,
        model_type,
        position_embedding_type,
    })
}

#[cfg(test)]
#[path = "test/impl_transformer_model_load.rs"]
mod tests;
