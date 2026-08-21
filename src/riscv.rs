use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use serde::Deserialize;
use thiserror::Error;

use crate::ir::{Instruction, Intrinsic, IrDatabase, Parameter, RiscvMetadata, TypeRef};

#[derive(Debug, Clone, Deserialize)]
pub struct RiscvIntrinsic {
    pub name: String,
    #[serde(default)]
    pub return_type: RiscvReturnType,
    #[serde(default)]
    pub parameters: Vec<RiscvParameter>,
    #[serde(default)]
    pub header: Option<String>,
    #[serde(default)]
    pub headers: Vec<String>,
    #[serde(
        default,
        alias = "required_ext",
        alias = "extensions",
        alias = "features"
    )]
    pub required_extensions: Vec<String>,
    #[serde(default)]
    pub architecture: Option<String>,
    #[serde(default)]
    pub family: Option<String>,
    #[serde(default)]
    pub sew: Option<u32>,
    #[serde(default)]
    pub lmul: Option<String>,
    #[serde(default, alias = "op")]
    pub operation: Option<String>,
    #[serde(default)]
    pub nf: Option<u32>,
    #[serde(default)]
    pub group: Option<String>,
    #[serde(default, alias = "mem_type")]
    pub memory_type: Option<String>,
    #[serde(default, alias = "extra_attr")]
    pub extra_attributes: Option<serde_json::Value>,
    #[serde(default, alias = "overloaded")]
    pub is_overloaded: Option<bool>,
    #[serde(default)]
    pub overloaded_name: Option<String>,
    #[serde(default)]
    pub concrete_name: Option<String>,
    #[serde(default)]
    pub description: Option<String>,
    #[serde(default)]
    pub semantics: Option<String>,
    #[serde(default)]
    pub instructions: Option<Vec<Instruction>>,
}

#[derive(Debug, Clone, Default, Deserialize)]
#[serde(untagged)]
pub enum RiscvReturnType {
    #[default]
    Void,
    String(String),
    Object {
        #[serde(alias = "c_type", alias = "type")]
        value: String,
    },
}

impl From<RiscvReturnType> for String {
    fn from(val: RiscvReturnType) -> Self {
        match val {
            RiscvReturnType::Void => "void".to_string(),
            RiscvReturnType::String(s) => s,
            RiscvReturnType::Object { value } => value,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum RiscvParameter {
    String(String),
    Object {
        name: String,
        #[serde(alias = "c_type")]
        r#type: Option<String>,
        #[serde(default)]
        element_type: Option<String>,
        #[serde(default)]
        memory_width: Option<u32>,
    },
}

#[derive(Debug, Deserialize)]
#[serde(untagged)]
pub enum RiscvDocument {
    List(Vec<RiscvIntrinsic>),
    Wrapped {
        #[serde(default)]
        version: Option<String>,
        #[serde(default)]
        date: Option<String>,
        #[serde(default)]
        target: Option<String>,
        intrinsics: Vec<RiscvIntrinsic>,
    },
}

#[derive(Debug, Error)]
pub enum RiscvParseError {
    #[error("failed to read RISC-V JSON: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to deserialize RISC-V JSON: {0}")]
    Json(#[from] serde_json::Error),
}

pub fn parse_riscv_json_str(input: &str) -> Result<Vec<RiscvIntrinsic>, RiscvParseError> {
    let doc: RiscvDocument = serde_json::from_str(input)?;
    match doc {
        RiscvDocument::List(list) => Ok(list),
        RiscvDocument::Wrapped { intrinsics, .. } => Ok(intrinsics),
    }
}

pub fn parse_riscv_json_file(
    path: impl AsRef<Path>,
) -> Result<Vec<RiscvIntrinsic>, RiscvParseError> {
    let file = File::open(path)?;
    let doc: RiscvDocument = serde_json::from_reader(BufReader::new(file))?;
    match doc {
        RiscvDocument::List(list) => Ok(list),
        RiscvDocument::Wrapped { intrinsics, .. } => Ok(intrinsics),
    }
}

pub fn parse_riscv_document_str(input: &str) -> Result<RiscvDocument, RiscvParseError> {
    Ok(serde_json::from_str(input)?)
}

pub fn parse_riscv_document_file(path: impl AsRef<Path>) -> Result<RiscvDocument, RiscvParseError> {
    let file = File::open(path)?;
    Ok(serde_json::from_reader(BufReader::new(file))?)
}

impl From<RiscvDocument> for IrDatabase {
    fn from(doc: RiscvDocument) -> Self {
        match doc {
            RiscvDocument::List(list) => Self {
                target: "riscv".to_owned(),
                version: String::new(),
                date: String::new(),
                intrinsics: list.into_iter().map(Intrinsic::from).collect(),
            },
            RiscvDocument::Wrapped {
                version,
                date,
                target,
                intrinsics,
            } => Self {
                target: target.unwrap_or_else(|| "riscv".to_owned()),
                version: version.unwrap_or_default(),
                date: date.unwrap_or_default(),
                intrinsics: intrinsics.into_iter().map(Intrinsic::from).collect(),
            },
        }
    }
}

impl From<Vec<RiscvIntrinsic>> for IrDatabase {
    fn from(intrinsics: Vec<RiscvIntrinsic>) -> Self {
        Self {
            target: "riscv".to_owned(),
            version: String::new(),
            date: String::new(),
            intrinsics: intrinsics.into_iter().map(Intrinsic::from).collect(),
        }
    }
}

impl From<RiscvIntrinsic> for Intrinsic {
    fn from(intrinsic: RiscvIntrinsic) -> Self {
        let return_type = TypeRef {
            c_type: Some(String::from(intrinsic.return_type).trim().to_owned()),
            element_type: None,
            variable: None,
            memory_width: None,
        };

        let parameters = intrinsic
            .parameters
            .into_iter()
            .enumerate()
            .map(|(index, p)| Parameter::from_riscv(p, index))
            .collect();

        let headers = if !intrinsic.headers.is_empty() {
            intrinsic.headers
        } else if let Some(header) = intrinsic.header {
            vec![header]
        } else {
            vec!["riscv_vector.h".to_owned()]
        };

        let categories = if let Some(group) = intrinsic.group {
            vec![group]
        } else {
            Vec::new()
        };

        let instructions = if let Some(insts) = intrinsic.instructions {
            insts
        } else if let Some(op) = &intrinsic.operation {
            vec![Instruction {
                mnemonic: op.clone(),
                iform: None,
                xed: None,
            }]
        } else {
            Vec::new()
        };

        let is_overloaded = intrinsic.is_overloaded.unwrap_or(false);
        let kind = if is_overloaded {
            Some("overloaded".to_owned())
        } else {
            None
        };

        let riscv_metadata = Some(RiscvMetadata {
            operation: intrinsic.operation,
            sew: intrinsic.sew,
            lmul: intrinsic.lmul,
            nf: intrinsic.nf,
            memory_type: intrinsic.memory_type,
            extra_attributes: intrinsic.extra_attributes,
            is_overloaded,
            overloaded_name: intrinsic.overloaded_name,
        });

        Self {
            name: intrinsic.name,
            return_type,
            parameters,
            features: intrinsic.required_extensions,
            headers,
            categories,
            description: intrinsic.description,
            semantics: intrinsic.semantics,
            instructions,
            technology: intrinsic.family.or(Some("rvv".to_owned())),
            is_sequence: false,
            vex_eq: false,
            kind,
            supported: Vec::new(),
            preparation: Vec::new(),
            architecture: intrinsic.architecture.or(Some("riscv".to_owned())),
            riscv_metadata,
        }
    }
}

impl Parameter {
    fn from_riscv(param: RiscvParameter, index: usize) -> Self {
        match param {
            RiscvParameter::String(s) => {
                let (c_type, name) = split_riscv_argument(&s, index);
                Self {
                    name,
                    c_type: Some(c_type),
                    element_type: None,
                    memory_width: None,
                    immediate: None,
                }
            }
            RiscvParameter::Object {
                name,
                r#type,
                element_type,
                memory_width,
            } => Self {
                name,
                c_type: r#type,
                element_type,
                memory_width,
                immediate: None,
            },
        }
    }
}

fn split_riscv_argument(argument: &str, index: usize) -> (String, String) {
    if let Some((c_type, name)) = argument.rsplit_once(' ') {
        (c_type.trim().to_owned(), name.trim().to_owned())
    } else {
        (argument.trim().to_owned(), format!("arg{index}"))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_small_riscv_document() {
        let json = r#"
        [
          {
            "name": "__riscv_vadd_vv_i32m1",
            "return_type": "vint32m1_t",
            "parameters": [
              { "name": "vs2", "type": "vint32m1_t" },
              { "name": "vs1", "type": "vint32m1_t" },
              { "name": "vl", "type": "size_t" }
            ],
            "header": "riscv_vector.h",
            "required_extensions": ["zve32x"],
            "architecture": "riscv",
            "family": "rvv",
            "sew": 32,
            "lmul": "m1",
            "operation": "vadd",
            "nf": 1,
            "group": "Vector Integer Arithmetic Intrinsics",
            "memory_type": "no_mem",
            "is_overloaded": false,
            "overloaded_name": "__riscv_vadd"
          }
        ]
        "#;

        let intrinsics = parse_riscv_json_str(json).unwrap();
        assert_eq!(intrinsics.len(), 1);
        assert_eq!(intrinsics[0].name, "__riscv_vadd_vv_i32m1");
        assert_eq!(intrinsics[0].sew, Some(32));
        assert_eq!(intrinsics[0].lmul.as_deref(), Some("m1"));

        let ir = IrDatabase::from(intrinsics);
        assert_eq!(ir.target, "riscv");
        assert_eq!(ir.intrinsics.len(), 1);

        let intrinsic = &ir.intrinsics[0];
        assert_eq!(intrinsic.name, "__riscv_vadd_vv_i32m1");
        assert_eq!(intrinsic.return_type.c_type.as_deref(), Some("vint32m1_t"));
        assert_eq!(intrinsic.parameters.len(), 3);
        assert_eq!(intrinsic.parameters[0].name, "vs2");
        assert_eq!(
            intrinsic.parameters[0].c_type.as_deref(),
            Some("vint32m1_t")
        );
        assert_eq!(intrinsic.headers, vec!["riscv_vector.h".to_owned()]);
        assert_eq!(intrinsic.features, vec!["zve32x".to_owned()]);
        assert_eq!(intrinsic.technology.as_deref(), Some("rvv"));
        assert_eq!(intrinsic.architecture.as_deref(), Some("riscv"));

        let meta = intrinsic.riscv_metadata.as_ref().unwrap();
        assert_eq!(meta.operation.as_deref(), Some("vadd"));
        assert_eq!(meta.sew, Some(32));
        assert_eq!(meta.lmul.as_deref(), Some("m1"));
        assert_eq!(meta.overloaded_name.as_deref(), Some("__riscv_vadd"));
    }

    #[test]
    fn parses_overloaded_generic_intrinsic() {
        let json = r#"
        [
          {
            "name": "__riscv_vadd",
            "return_type": "vint32m1_t",
            "parameters": [
              { "name": "vs2", "type": "vint32m1_t" },
              { "name": "vs1", "type": "vint32m1_t" },
              { "name": "vl", "type": "size_t" }
            ],
            "header": "riscv_vector.h",
            "required_extensions": ["zve32x"],
            "operation": "vadd",
            "is_overloaded": true,
            "concrete_name": "__riscv_vadd_vv_i32m1"
          }
        ]
        "#;

        let intrinsics = parse_riscv_json_str(json).unwrap();
        assert_eq!(intrinsics.len(), 1);
        assert_eq!(intrinsics[0].is_overloaded, Some(true));

        let ir = IrDatabase::from(intrinsics);
        let intrinsic = &ir.intrinsics[0];
        assert_eq!(intrinsic.name, "__riscv_vadd");
        assert_eq!(intrinsic.kind.as_deref(), Some("overloaded"));
        assert!(intrinsic.riscv_metadata.as_ref().unwrap().is_overloaded);
    }

    #[test]
    fn parses_the_bundled_riscv_vector_intrinsics() {
        let intrinsics = parse_riscv_json_file(concat!(
            env!("CARGO_MANIFEST_DIR"),
            "/data/riscv_vector.json"
        ))
        .unwrap();

        assert!(!intrinsics.is_empty());

        let ir = IrDatabase::from(intrinsics);
        assert_eq!(ir.target, "riscv");

        let vadd = ir
            .intrinsics
            .iter()
            .find(|intrinsic| intrinsic.name == "__riscv_vadd_vv_i32m1")
            .unwrap();

        assert_eq!(vadd.parameters.len(), 3);
        assert_eq!(vadd.headers, vec!["riscv_vector.h".to_owned()]);
        assert_eq!(vadd.return_type.c_type.as_deref(), Some("vint32m1_t"));

        let meta = vadd.riscv_metadata.as_ref().unwrap();
        assert_eq!(meta.operation.as_deref(), Some("vadd"));
        assert_eq!(meta.sew, Some(32));
        assert_eq!(meta.lmul.as_deref(), Some("m1"));
    }

    #[test]
    fn parses_scalar_bitmanip_and_crypto_intrinsics() {
        let json = r#"
        [
          {
            "name": "__riscv_clz_32",
            "return_type": "uint32_t",
            "parameters": [
              "uint32_t rs1"
            ],
            "header": "riscv_bitmanip.h",
            "required_extensions": ["zbb"],
            "operation": "clz"
          },
          {
            "name": "__riscv_aes32dsi",
            "return_type": "uint32_t",
            "parameters": [
              { "name": "rs1", "type": "uint32_t" },
              { "name": "rs2", "type": "uint32_t" },
              { "name": "bs", "type": "int" }
            ],
            "header": "riscv_crypto.h",
            "required_extensions": ["zknd", "zkne"],
            "operation": "aes32dsi"
          }
        ]
        "#;

        let doc = parse_riscv_document_str(json).unwrap();
        let ir = IrDatabase::from(doc);
        assert_eq!(ir.intrinsics.len(), 2);

        let clz = &ir.intrinsics[0];
        assert_eq!(clz.name, "__riscv_clz_32");
        assert_eq!(clz.headers, vec!["riscv_bitmanip.h".to_owned()]);
        assert_eq!(clz.parameters[0].name, "rs1");
        assert_eq!(clz.parameters[0].c_type.as_deref(), Some("uint32_t"));
        assert_eq!(
            clz.c_declaration(),
            "uint32_t __riscv_clz_32(uint32_t rs1);"
        );

        let aes = &ir.intrinsics[1];
        assert_eq!(aes.name, "__riscv_aes32dsi");
        assert_eq!(aes.headers, vec!["riscv_crypto.h".to_owned()]);
        assert_eq!(aes.features, vec!["zknd".to_owned(), "zkne".to_owned()]);
        assert_eq!(
            aes.c_declaration(),
            "uint32_t __riscv_aes32dsi(uint32_t rs1, uint32_t rs2, int bs);"
        );
    }

    #[test]
    fn parses_wrapped_riscv_document_and_generates_header() {
        let json = r#"
        {
          "target": "riscv",
          "version": "1.0",
          "date": "2026-08-20",
          "intrinsics": [
            {
              "name": "__riscv_vadd_vv_i32m1",
              "return_type": "vint32m1_t",
              "parameters": [
                { "name": "vs2", "type": "vint32m1_t" },
                { "name": "vs1", "type": "vint32m1_t" },
                { "name": "vl", "type": "size_t" }
              ],
              "header": "riscv_vector.h",
              "required_extensions": ["zve32x"],
              "operation": "vadd",
              "sew": 32,
              "lmul": "m1"
            }
          ]
        }
        "#;

        let doc = parse_riscv_document_str(json).unwrap();
        let ir = IrDatabase::from(doc);
        assert_eq!(ir.target, "riscv");
        assert_eq!(ir.version, "1.0");
        assert_eq!(ir.date, "2026-08-20");
        assert_eq!(ir.intrinsics.len(), 1);

        let header = ir.generate_c_header(Some("riscv_vector.h"));
        assert!(header.contains("#ifndef __RISCV_VECTOR_H_"));
        assert!(header.contains("#define __RISCV_VECTOR_H_"));
        assert!(header.contains("extern \"C\""));
        assert!(header.contains(
            "vint32m1_t __riscv_vadd_vv_i32m1(vint32m1_t vs2, vint32m1_t vs1, size_t vl);"
        ));
    }
}
