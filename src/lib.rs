use std::path::Path;

pub mod arm;
pub mod ir;
pub mod riscv;
pub mod xml;

use arm::{ArmParseError, parse_arm_json_file, parse_arm_json_str};
use ir::IrDatabase;
use riscv::{RiscvParseError, parse_riscv_document_file, parse_riscv_document_str};
use xml::{ParseError, parse_xml_file, parse_xml_str};

pub fn parse_xml_ir(path: impl AsRef<Path>) -> Result<IrDatabase, ParseError> {
    parse_xml_file(path).map(IrDatabase::from)
}

pub fn parse_xml_ir_str(input: &str) -> Result<IrDatabase, ParseError> {
    parse_xml_str(input).map(IrDatabase::from)
}

pub fn parse_arm_ir(path: impl AsRef<Path>) -> Result<IrDatabase, ArmParseError> {
    parse_arm_json_file(path).map(IrDatabase::from)
}

pub fn parse_arm_ir_str(input: &str) -> Result<IrDatabase, ArmParseError> {
    parse_arm_json_str(input).map(IrDatabase::from)
}

pub fn parse_riscv_ir(path: impl AsRef<Path>) -> Result<IrDatabase, RiscvParseError> {
    parse_riscv_document_file(path).map(IrDatabase::from)
}

pub fn parse_riscv_ir_str(input: &str) -> Result<IrDatabase, RiscvParseError> {
    parse_riscv_document_str(input).map(IrDatabase::from)
}

