use std::collections::HashMap;
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use serde::Deserialize;
use thiserror::Error;

use crate::ir::{Immediate, Instruction, Intrinsic, IrDatabase, Parameter, Preparation, TypeRef};

#[derive(Debug, Deserialize)]
pub struct ArmIntrinsic {
    #[serde(rename = "SIMD_ISA")]
    pub simd_isa: String,
    pub name: String,
    #[serde(default)]
    pub arguments: Vec<String>,
    pub return_type: ArmReturnType,
    #[serde(rename = "Arguments_Preparation", default)]
    pub arguments_preparation: Option<HashMap<String, ArmPreparation>>,
    #[serde(rename = "Architectures", default)]
    pub architectures: Vec<String>,
    #[serde(default)]
    pub instructions: Option<Vec<Vec<String>>>,
}

#[derive(Debug, Deserialize)]
pub struct ArmReturnType {
    pub value: String,
}

#[derive(Debug, Deserialize)]
pub struct ArmPreparation {
    #[serde(default)]
    pub register: Option<String>,
    #[serde(default)]
    pub immediate: Option<String>,
    #[serde(default)]
    pub index: Option<String>,
    #[serde(default)]
    pub minimum: Option<i64>,
    #[serde(default)]
    pub maximum: Option<i64>,
}

#[derive(Debug, Error)]
pub enum ArmParseError {
    #[error("failed to read ARM JSON: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to deserialize ARM JSON: {0}")]
    Json(#[from] serde_json::Error),
}

pub fn parse_arm_json_str(input: &str) -> Result<Vec<ArmIntrinsic>, ArmParseError> {
    Ok(serde_json::from_str(input)?)
}

pub fn parse_arm_json_file(path: impl AsRef<Path>) -> Result<Vec<ArmIntrinsic>, ArmParseError> {
    let file = File::open(path)?;
    Ok(serde_json::from_reader(BufReader::new(file))?)
}

impl From<Vec<ArmIntrinsic>> for IrDatabase {
    fn from(intrinsics: Vec<ArmIntrinsic>) -> Self {
        Self {
            target: "arm".to_owned(),
            version: String::new(),
            date: String::new(),
            intrinsics: intrinsics.into_iter().map(Intrinsic::from).collect(),
        }
    }
}

impl From<ArmIntrinsic> for Intrinsic {
    fn from(intrinsic: ArmIntrinsic) -> Self {
        let parameters = intrinsic
            .arguments
            .iter()
            .enumerate()
            .map(|(index, argument)| {
                Parameter::from_arm(argument, index, intrinsic.arguments_preparation.as_ref())
            })
            .collect();

        let preparation = intrinsic
            .arguments_preparation
            .map(|preparation| {
                let mut preparation = preparation
                    .into_iter()
                    .map(|(name, value)| Preparation {
                        name,
                        register: value.register,
                        immediate: value.immediate,
                        index: value.index,
                        minimum: value.minimum,
                        maximum: value.maximum,
                    })
                    .collect::<Vec<_>>();
                preparation.sort_by(|left, right| left.name.cmp(&right.name));
                preparation
            })
            .unwrap_or_default();

        let instructions = intrinsic
            .instructions
            .unwrap_or_default()
            .into_iter()
            .map(|sequence| Instruction {
                mnemonic: sequence.join(" "),
                iform: None,
                xed: None,
            })
            .collect();

        Self {
            name: intrinsic.name,
            return_type: TypeRef {
                c_type: Some(intrinsic.return_type.value),
                element_type: None,
                variable: None,
                memory_width: None,
            },
            parameters,
            features: intrinsic.architectures,
            headers: header_for(&intrinsic.simd_isa),
            categories: Vec::new(),
            description: None,
            semantics: None,
            instructions,
            technology: Some(intrinsic.simd_isa),
            is_sequence: false,
            vex_eq: false,
            kind: None,
            supported: Vec::new(),
            preparation,
            architecture: Some("arm".to_owned()),
            riscv_metadata: None,
        }
    }
}

impl Parameter {
    fn from_arm(
        argument: &str,
        index: usize,
        preparation: Option<&HashMap<String, ArmPreparation>>,
    ) -> Self {
        let (c_type, name) = split_argument(argument, index);

        let immediate = preparation
            .and_then(|preparation| preparation.get(&name))
            .filter(|preparation| {
                preparation.minimum.is_some()
                    || preparation.maximum.is_some()
                    || preparation.immediate.is_some()
            })
            .map(|preparation| Immediate {
                width: None,
                c_enum: None,
                hint: false,
                minimum: preparation.minimum,
                maximum: preparation.maximum,
                alias: preparation.immediate.clone(),
            });

        Self {
            name,
            c_type: Some(c_type),
            element_type: None,
            memory_width: None,
            immediate,
        }
    }
}

fn split_argument(argument: &str, index: usize) -> (String, String) {
    if let Some((c_type, name)) = argument.rsplit_once(' ') {
        (c_type.trim().to_owned(), name.trim().to_owned())
    } else {
        (argument.trim().to_owned(), format!("arg{index}"))
    }
}

fn header_for(simd_isa: &str) -> Vec<String> {
    match simd_isa {
        "Neon" => vec!["arm_neon.h".to_owned()],
        "SVE" | "SVE2" => vec!["arm_sve.h".to_owned()],
        _ => Vec::new(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_small_arm_document() {
        let json = r#"
        [
          {
            "SIMD_ISA": "Neon",
            "name": "__crc32b",
            "arguments": ["uint32_t a", "uint8_t b"],
            "return_type": { "value": "uint32_t" },
            "Arguments_Preparation": {
              "a": { "register": "Wn" },
              "b": { "register": "Wm" }
            },
            "Architectures": ["A32", "A64"],
            "instructions": [["CRC32B"]]
          }
        ]
        "#;

        let intrinsics = parse_arm_json_str(json).unwrap();
        assert_eq!(intrinsics.len(), 1);
        assert_eq!(intrinsics[0].name, "__crc32b");
        assert_eq!(intrinsics[0].simd_isa, "Neon");

        let ir = IrDatabase::from(intrinsics);
        assert_eq!(ir.target, "arm");
        assert_eq!(ir.intrinsics.len(), 1);
        assert_eq!(ir.intrinsics[0].parameters[0].name, "a");
        assert_eq!(ir.intrinsics[0].headers, vec!["arm_neon.h".to_owned()]);
        assert_eq!(ir.intrinsics[0].instructions[0].mnemonic, "CRC32B");
    }

    #[test]
    fn parses_the_bundled_arm_intrinsics() {
        let intrinsics = parse_arm_json_file(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/data/arm_intrinsics.json"
        ))
        .unwrap();

        assert_eq!(intrinsics.len(), 10277);

        let ir = IrDatabase::from(intrinsics);
        let crc = ir
            .intrinsics
            .iter()
            .find(|intrinsic| intrinsic.name == "__crc32b")
            .unwrap();

        assert_eq!(crc.parameters.len(), 2);
        assert_eq!(crc.headers, vec!["arm_neon.h".to_owned()]);
        assert_eq!(crc.instructions[0].mnemonic, "CRC32B");
    }
}
