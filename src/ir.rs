use std::fmt;

use serde::{Deserialize, Serialize};

use crate::xml::{XmlInstruction, XmlIntrinsic, XmlIntrinsicsList, XmlSupported, XmlTypeRef};

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct IrDatabase {
    pub target: String,
    pub version: String,
    pub date: String,
    pub intrinsics: Vec<Intrinsic>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Intrinsic {
    pub name: String,
    pub return_type: TypeRef,
    pub parameters: Vec<Parameter>,
    pub features: Vec<String>,
    pub headers: Vec<String>,
    pub categories: Vec<String>,
    pub description: Option<String>,
    pub semantics: Option<String>,
    pub instructions: Vec<Instruction>,
    pub technology: Option<String>,
    pub is_sequence: bool,
    pub vex_eq: bool,
    pub kind: Option<String>,
    pub supported: Vec<CompilerSupport>,
    pub preparation: Vec<Preparation>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct TypeRef {
    pub c_type: Option<String>,
    pub element_type: Option<String>,
    pub variable: Option<String>,
    pub memory_width: Option<u32>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Parameter {
    pub name: String,
    pub c_type: Option<String>,
    pub element_type: Option<String>,
    pub memory_width: Option<u32>,
    pub immediate: Option<Immediate>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Immediate {
    pub width: Option<u32>,
    pub c_enum: Option<String>,
    pub hint: bool,
    pub minimum: Option<i64>,
    pub maximum: Option<i64>,
    pub alias: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Instruction {
    pub mnemonic: String,
    pub iform: Option<String>,
    pub xed: Option<String>,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct CompilerSupport {
    pub compiler: String,
    pub supported: bool,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct Preparation {
    pub name: String,
    pub register: Option<String>,
    pub immediate: Option<String>,
    pub index: Option<String>,
    pub minimum: Option<i64>,
    pub maximum: Option<i64>,
}

impl From<XmlIntrinsicsList> for IrDatabase {
    fn from(xml: XmlIntrinsicsList) -> Self {
        Self {
            target: "x86".to_owned(),
            version: xml.version,
            date: xml.date,
            intrinsics: xml.intrinsics.into_iter().map(Intrinsic::from).collect(),
        }
    }
}

impl From<XmlIntrinsic> for Intrinsic {
    fn from(xml: XmlIntrinsic) -> Self {
        let return_type = xml.return_type.map(TypeRef::from).unwrap_or_default();

        let parameters = xml
            .parameters
            .into_iter()
            .enumerate()
            .map(|(index, parameter)| Parameter::from_xml(parameter, index))
            .collect();

        let features = xml
            .cpuid
            .into_iter()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .collect();

        let headers = xml
            .headers
            .into_iter()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .collect();

        let categories = xml
            .categories
            .into_iter()
            .map(|value| value.trim().to_owned())
            .filter(|value| !value.is_empty())
            .collect();

        let instructions = xml
            .instructions
            .into_iter()
            .map(Instruction::from)
            .collect();

        let supported = xml
            .supported
            .into_iter()
            .map(CompilerSupport::from)
            .collect();

        Self {
            name: xml.name,
            return_type,
            parameters,
            features,
            headers,
            categories,
            description: xml.description.map(normalize_text),
            semantics: xml.operation.map(normalize_text),
            instructions,
            technology: xml.tech.map(|value| value.trim().to_owned()),
            is_sequence: parse_bool_attribute(xml.sequence.as_deref()),
            vex_eq: parse_bool_attribute(xml.vex_eq.as_deref()),
            kind: xml.kind.map(|value| value.trim().to_owned()),
            supported,
            preparation: Vec::new(),
        }
    }
}

impl From<XmlTypeRef> for TypeRef {
    fn from(xml: XmlTypeRef) -> Self {
        Self {
            c_type: xml.c_type.map(trim_owned),
            element_type: xml.etype.map(trim_owned),
            variable: xml.varname.map(trim_owned),
            memory_width: xml.memwidth.and_then(|value| value.parse().ok()),
        }
    }
}

impl From<XmlInstruction> for Instruction {
    fn from(xml: XmlInstruction) -> Self {
        Self {
            mnemonic: xml.name,
            iform: xml.form.map(trim_owned),
            xed: xml.xed.map(trim_owned),
        }
    }
}

impl From<XmlSupported> for CompilerSupport {
    fn from(xml: XmlSupported) -> Self {
        let supported = xml
            .icx
            .as_deref()
            .map(|value| parse_bool_attribute(Some(value)))
            .unwrap_or_default();

        Self {
            compiler: "icx".to_owned(),
            supported,
        }
    }
}

impl Parameter {
    fn from_xml(xml: XmlTypeRef, index: usize) -> Self {
        let name = xml
            .varname
            .map(trim_owned)
            .filter(|name| !name.is_empty())
            .unwrap_or_else(|| format!("arg{index}"));

        let immediate = xml
            .etype
            .as_deref()
            .filter(|etype| *etype == "IMM")
            .map(|_| Immediate {
                width: xml.immwidth.as_deref().and_then(|value| value.parse().ok()),
                c_enum: xml.immtype.map(trim_owned),
                hint: parse_bool_attribute(xml.hint.as_deref()),
                minimum: None,
                maximum: None,
                alias: None,
            });

        Self {
            name,
            c_type: xml.c_type.map(trim_owned),
            element_type: xml.etype.map(trim_owned),
            memory_width: xml.memwidth.and_then(|value| value.parse().ok()),
            immediate,
        }
    }
}

fn trim_owned(value: String) -> String {
    value.trim().to_owned()
}

fn normalize_text(value: String) -> String {
    value
        .lines()
        .map(str::trim)
        .collect::<Vec<_>>()
        .join("\n")
        .trim()
        .to_owned()
}

fn parse_bool_attribute(value: Option<&str>) -> bool {
    value.is_some_and(|value| value.eq_ignore_ascii_case("true"))
}

impl fmt::Display for Intrinsic {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        writeln!(f, "intrinsic {} {{", self.name)?;

        write!(f, "    return      ")?;
        self.return_type.write_type(f)?;
        writeln!(f)?;

        if !self.parameters.is_empty() {
            writeln!(f, "    parameters {{")?;
            for parameter in &self.parameters {
                parameter.fmt(f)?;
            }
            writeln!(f, "    }}")?;
        }

        if !self.preparation.is_empty() {
            writeln!(f, "    preparation {{")?;
            for preparation in &self.preparation {
                preparation.fmt(f)?;
            }
            writeln!(f, "    }}")?;
        }

        for feature in &self.features {
            writeln!(f, "    feature     {feature}")?;
        }

        for header in &self.headers {
            writeln!(f, "    header      {header}")?;
        }

        for category in &self.categories {
            writeln!(f, "    category    {category}")?;
        }

        if let Some(technology) = &self.technology {
            writeln!(f, "    technology  {technology}")?;
        }

        if self.is_sequence {
            writeln!(f, "    sequence    true")?;
        }

        if self.vex_eq {
            writeln!(f, "    vex_eq      true")?;
        }

        if let Some(kind) = &self.kind {
            writeln!(f, "    kind        {kind}")?;
        }

        for support in &self.supported {
            writeln!(
                f,
                "    support     {} = {}",
                support.compiler, support.supported
            )?;
        }

        for instruction in &self.instructions {
            writeln!(f, "    instruction {{")?;
            writeln!(f, "        mnemonic = {}", instruction.mnemonic)?;
            if let Some(iform) = &instruction.iform {
                writeln!(f, "        iform    = {iform}")?;
            }
            if let Some(xed) = &instruction.xed {
                writeln!(f, "        xed      = {xed}")?;
            }
            writeln!(f, "    }}")?;
        }

        if let Some(semantics) = &self.semantics {
            writeln!(f, "    semantics =")?;
            for line in semantics.lines() {
                writeln!(f, "        {line}")?;
            }
        }

        if let Some(description) = &self.description {
            write!(f, "    description = ")?;
            if description.contains('\n') {
                writeln!(f)?;
                for line in description.lines() {
                    writeln!(f, "        {line}")?;
                }
            } else {
                writeln!(f, "\"{description}\"")?;
            }
        }

        writeln!(f, "}}")
    }
}

impl TypeRef {
    fn write_type(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.c_type {
            Some(c_type) => write!(f, "{c_type}"),
            None => write!(f, "void"),
        }
    }
}

impl fmt::Display for Parameter {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "        {} : ", self.name)?;
        match &self.c_type {
            Some(c_type) => write!(f, "{c_type}")?,
            None => write!(f, "void")?,
        }

        let mut annotations = Vec::new();
        if self.element_type.is_some() {
            annotations.push(format!(
                "element_type = {}",
                self.element_type.as_deref().unwrap_or("")
            ));
        }
        if let Some(memory_width) = self.memory_width {
            annotations.push(format!("memory_width = {memory_width}"));
        }
        if let Some(immediate) = &self.immediate {
            annotations.push("immediate = true".to_owned());
            if let Some(width) = immediate.width {
                annotations.push(format!("immediate_width = {width}"));
            }
            if let Some(c_enum) = &immediate.c_enum {
                annotations.push(format!("immediate_enum = {c_enum}"));
            }
            if immediate.hint {
                annotations.push("immediate_hint = true".to_owned());
            }
            if let Some(minimum) = immediate.minimum {
                annotations.push(format!("immediate_min = {minimum}"));
            }
            if let Some(maximum) = immediate.maximum {
                annotations.push(format!("immediate_max = {maximum}"));
            }
            if let Some(alias) = &immediate.alias {
                annotations.push(format!("immediate_alias = {alias}"));
            }
        }

        if annotations.is_empty() {
            writeln!(f)
        } else {
            writeln!(f, " {{")?;
            for annotation in annotations {
                writeln!(f, "            {annotation}")?;
            }
            writeln!(f, "        }}")
        }
    }
}

impl fmt::Display for Preparation {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "        {} {{", self.name)?;

        let mut annotations = Vec::new();
        if let Some(register) = &self.register {
            annotations.push(format!("register = {register}"));
        }
        if let Some(immediate) = &self.immediate {
            annotations.push(format!("immediate = {immediate}"));
        }
        if let Some(index) = &self.index {
            annotations.push(format!("index = {index}"));
        }
        if let Some(minimum) = self.minimum {
            annotations.push(format!("minimum = {minimum}"));
        }
        if let Some(maximum) = self.maximum {
            annotations.push(format!("maximum = {maximum}"));
        }

        if annotations.is_empty() {
            writeln!(f, " }}")
        } else {
            writeln!(f)?;
            for annotation in annotations {
                writeln!(f, "            {annotation}")?;
            }
            writeln!(f, "        }}")
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::xml::XmlIntrinsicsList;

    #[test]
    fn formats_the_mpsadbw_intrinsic() {
        let xml = XmlIntrinsicsList {
            version: "test".to_owned(),
            date: "today".to_owned(),
            intrinsics: vec![XmlIntrinsic {
                name: "_mm256_mpsadbw_epu8".to_owned(),
                tech: Some("AVX_ALL".to_owned()),
                sequence: None,
                vex_eq: None,
                return_type: Some(XmlTypeRef {
                    c_type: Some("__m256i".to_owned()),
                    etype: Some("UI8".to_owned()),
                    varname: Some("dst".to_owned()),
                    immtype: None,
                    immwidth: None,
                    hint: None,
                    memwidth: None,
                }),
                parameters: vec![
                    XmlTypeRef {
                        c_type: Some("__m256i".to_owned()),
                        etype: Some("UI8".to_owned()),
                        varname: Some("a".to_owned()),
                        immtype: None,
                        immwidth: None,
                        hint: None,
                        memwidth: None,
                    },
                    XmlTypeRef {
                        c_type: Some("__m256i".to_owned()),
                        etype: Some("UI8".to_owned()),
                        varname: Some("b".to_owned()),
                        immtype: None,
                        immwidth: None,
                        hint: None,
                        memwidth: None,
                    },
                    XmlTypeRef {
                        c_type: Some("const int".to_owned()),
                        etype: Some("IMM".to_owned()),
                        varname: Some("imm8".to_owned()),
                        immtype: None,
                        immwidth: Some("8".to_owned()),
                        hint: None,
                        memwidth: None,
                    },
                ],
                cpuid: vec!["AVX2".to_owned()],
                headers: vec!["immintrin.h".to_owned()],
                categories: vec!["Miscellaneous".to_owned()],
                description: Some("SAD".to_owned()),
                operation: Some("dst := MPSADBW(a, b, imm8)".to_owned()),
                instructions: vec![XmlInstruction {
                    name: "VMPSADBW".to_owned(),
                    form: Some("ymm, ymm, ymm, imm8".to_owned()),
                    xed: Some("VMPSADBW_YMMqq_YMMqq_YMMqq_IMMb".to_owned()),
                }],
                kind: None,
                supported: vec![],
            }],
        };

        let intrinsic = Intrinsic::from(xml.intrinsics.into_iter().next().unwrap());
        let output = intrinsic.to_string();

        assert!(output.contains("intrinsic _mm256_mpsadbw_epu8 {"));
        assert!(output.contains("return      __m256i"));
        assert!(output.contains("a : __m256i"));
        assert!(output.contains("imm8 : const int {"));
        assert!(output.contains("immediate = true"));
        assert!(output.contains("feature     AVX2"));
        assert!(output.contains("header      immintrin.h"));
        assert!(output.contains("mnemonic = VMPSADBW"));
        assert!(output.contains("iform    = ymm, ymm, ymm, imm8"));
        assert!(output.contains("semantics ="));
        assert!(output.contains("dst := MPSADBW(a, b, imm8)"));
    }
}
