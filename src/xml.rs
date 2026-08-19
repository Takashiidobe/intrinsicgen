use std::fs::File;
use std::io::BufReader;
use std::path::Path;

use serde::Deserialize;
use thiserror::Error;

#[derive(Debug, Deserialize)]
pub struct XmlIntrinsicsList {
    #[serde(rename = "@version")]
    pub version: String,
    #[serde(rename = "@date")]
    pub date: String,
    #[serde(rename = "intrinsic", default)]
    pub intrinsics: Vec<XmlIntrinsic>,
}

#[derive(Debug, Deserialize)]
pub struct XmlIntrinsic {
    #[serde(rename = "@name")]
    pub name: String,
    #[serde(rename = "@tech", default)]
    pub tech: Option<String>,
    #[serde(rename = "@sequence", default)]
    pub sequence: Option<String>,
    #[serde(rename = "@vexEq", default)]
    pub vex_eq: Option<String>,
    #[serde(rename = "return", default)]
    pub return_type: Option<XmlTypeRef>,
    #[serde(rename = "parameter", default)]
    pub parameters: Vec<XmlTypeRef>,
    #[serde(rename = "CPUID", default)]
    pub cpuid: Vec<String>,
    #[serde(rename = "header", default)]
    pub headers: Vec<String>,
    #[serde(rename = "category", default)]
    pub categories: Vec<String>,
    #[serde(rename = "description", default)]
    pub description: Option<String>,
    #[serde(rename = "operation", default)]
    pub operation: Option<String>,
    #[serde(rename = "instruction", default)]
    pub instructions: Vec<XmlInstruction>,
    #[serde(rename = "type", default)]
    pub kind: Option<String>,
    #[serde(rename = "supported", default)]
    pub supported: Vec<XmlSupported>,
}

#[derive(Debug, Deserialize)]
pub struct XmlTypeRef {
    #[serde(rename = "@etype", default)]
    pub etype: Option<String>,
    #[serde(rename = "@type", default)]
    pub c_type: Option<String>,
    #[serde(rename = "@varname", default)]
    pub varname: Option<String>,
    #[serde(rename = "@immtype", default)]
    pub immtype: Option<String>,
    #[serde(rename = "@immwidth", default)]
    pub immwidth: Option<String>,
    #[serde(rename = "@hint", default)]
    pub hint: Option<String>,
    #[serde(rename = "@memwidth", default)]
    pub memwidth: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct XmlInstruction {
    #[serde(rename = "@name")]
    pub name: String,
    #[serde(rename = "@form", default)]
    pub form: Option<String>,
    #[serde(rename = "@xed", default)]
    pub xed: Option<String>,
}

#[derive(Debug, Deserialize)]
pub struct XmlSupported {
    #[serde(rename = "@icx", default)]
    pub icx: Option<String>,
}

#[derive(Debug, Error)]
pub enum ParseError {
    #[error("failed to read XML: {0}")]
    Io(#[from] std::io::Error),
    #[error("failed to deserialize XML: {0}")]
    Xml(#[from] quick_xml::DeError),
}

pub fn parse_xml_str(input: &str) -> Result<XmlIntrinsicsList, ParseError> {
    Ok(quick_xml::de::from_str(input)?)
}

pub fn parse_xml_file(path: impl AsRef<Path>) -> Result<XmlIntrinsicsList, ParseError> {
    let file = File::open(path)?;
    Ok(quick_xml::de::from_reader(BufReader::new(file))?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_a_small_xml_document() {
        let xml = parse_xml_str(
            r#"
            <intrinsics_list version="1.0" date="today">
              <intrinsic name="_mm_add_epi32" tech="SSE_ALL">
                <return etype="SI32" type="__m128i" varname="dst" />
                <parameter etype="SI32" type="__m128i" varname="a" />
                <parameter etype="SI32" type="__m128i" varname="b" />
                <CPUID>SSE2</CPUID>
                <header>emmintrin.h</header>
              </intrinsic>
            </intrinsics_list>
            "#,
        )
        .unwrap();

        assert_eq!(xml.version, "1.0");
        assert_eq!(xml.intrinsics.len(), 1);
        assert_eq!(xml.intrinsics[0].name, "_mm_add_epi32");
        assert_eq!(xml.intrinsics[0].parameters.len(), 2);
    }

    #[test]
    fn parses_the_bundled_x86_intrinsics() {
        let xml =
            parse_xml_file(concat!(env!("CARGO_MANIFEST_DIR"), "/data/x86-intel.xml")).unwrap();

        assert_eq!(xml.intrinsics.len(), 7146);

        let mpsadbw = xml
            .intrinsics
            .iter()
            .find(|intrinsic| intrinsic.name == "_mm256_mpsadbw_epu8")
            .unwrap();

        assert_eq!(
            mpsadbw.return_type.as_ref().unwrap().c_type.as_deref(),
            Some("__m256i")
        );
        assert_eq!(mpsadbw.parameters.len(), 3);
        assert_eq!(mpsadbw.cpuid, vec!["AVX2".to_owned()]);
        assert_eq!(mpsadbw.instructions[0].name, "VMPSADBW");
    }
}
