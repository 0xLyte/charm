//! # BL, BLX (immediate)
//!
//! Branch with Link calls a subroutine at a PC-relative address, and setting LR to the return address.

#![allow(non_snake_case)]
#![allow(unused)]
use crate::error::Result;
use crate::utils::*;
use super::super::formatter::*;
use super::super::instruction::*;
use super::super::operand::*;
use super::super::consts::*;
use super::super::config::*;
use super::super::decoder::*;

// ---------------------------------------------------------------------------
// Iclass IclassBlIT1
// ---------------------------------------------------------------------------

/// Type that represents the IclassBlIT1 instruction class.
pub(crate) struct IclassBlIT1;

impl IclassBlIT1 {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let imm10 = (data >> 16) & 1023;
        let imm10_post = imm10;
        let field_28 = (data >> 27) & 3;
        let field_28_post = field_28;
        let S = (data >> 26) & 1;
        let S_post = S;
        let J2 = (data >> 11) & 1;
        let J2_post = J2;
        let imm11 = (data >> 0) & 2047;
        let imm11_post = imm11;
        let field_31 = (data >> 29) & 7;
        let field_31_post = field_31;
        let J1 = (data >> 13) & 1;
        let J1_post = J1;
        let field_15 = (data >> 15) & 1;
        let field_15_post = field_15;
        let field_12 = (data >> 12) & 1;
        let field_12_post = field_12;
        let field_14 = (data >> 14) & 1;
        let field_14_post = field_14;


        return BlIT1::decode(data as u32, decoder);

        unreachable!()
    }
}

/// BL T1 encoding.
///
/// # Encoding
///
/// <table style="font-family: courier, monospace">
///     <tr>
///         <td style="border: none">31</td>
///         <td style="border: none">30</td>
///         <td style="border: none">29</td>
///         <td style="border: none">28</td>
///         <td style="border: none">27</td>
///         <td style="border: none">26</td>
///         <td style="border: none">25</td>
///         <td style="border: none">24</td>
///         <td style="border: none">23</td>
///         <td style="border: none">22</td>
///         <td style="border: none">21</td>
///         <td style="border: none">20</td>
///         <td style="border: none">19</td>
///         <td style="border: none">18</td>
///         <td style="border: none">17</td>
///         <td style="border: none">16</td>
///         <td style="border: none">15</td>
///         <td style="border: none">14</td>
///         <td style="border: none">13</td>
///         <td style="border: none">12</td>
///         <td style="border: none">11</td>
///         <td style="border: none">10</td>
///         <td style="border: none">9</td>
///         <td style="border: none">8</td>
///         <td style="border: none">7</td>
///         <td style="border: none">6</td>
///         <td style="border: none">5</td>
///         <td style="border: none">4</td>
///         <td style="border: none">3</td>
///         <td style="border: none">2</td>
///         <td style="border: none">1</td>
///         <td style="border: none">0</td>
///     </tr>
///     <tr>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="1">S</td>
/// <td style="text-align: center" colspan="10">imm10</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="1">J1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="1">J2</td>
/// <td style="text-align: center" colspan="11">imm11</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="10"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="11"></td>
///     </tr>
/// </table>
pub struct BlIT1;

impl BlIT1 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::BL
    }

    /// Returns the instruction condition information.
    pub fn condition(instr: &Instruction) -> ConditionalInstruction {
        ConditionalInstruction::Condition(0, false, false)
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {4}

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let S = (data >> 26) & 1;
        let S_post = S;
        let imm10 = (data >> 16) & 1023;
        let imm10_post = imm10;
        let J1 = (data >> 13) & 1;
        let J1_post = J1;
        let J2 = (data >> 11) & 1;
        let J2_post = J2;
        let imm11 = (data >> 0) & 2047;
        let imm11_post = imm11;
        
        // Compute the dependency values for the operands.
        let J1_J2_S_imm10_imm11_post = (((((S << 23) | ((!((S) ^ (J1)) & 1) << 22) | ((!((S) ^ (J2)) & 1) << 21) | (imm10 << 11) | imm11) as i32) * 2) << 7) >> 7;

        // Operand values are computed from the base fields and the dependencies.
        let op_0 = MnemonicCondition::Al;
        let op_1 = Label::decode(J1_J2_S_imm10_imm11_post.into());

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::BL_i_T1)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .build();
        
        // For encodings using labels, we check if we are decoding instruction blocks,
        // which requires labels to be tracked.
        if decoder.block_decoding {
            // TODO: handle addition
            // The label target is computed from the value stored in the corresponding operand.
            let size = 4;
            let pc = size + match instr.op1().as_label()? {
                Label::Label(imm) => ((decoder.pc as u64) as i64 + *imm as i64) as u32,
                _ => unreachable!(),
            };
            // The label target is added to the decoder hashset and will be used
            // to see if labels should be added in the resulting decoded instructions block.
            decoder.labels.insert(pc);
            // The operand is also replaced by a named label that references the label
            // that was added to the hashset.
            instr.set_op(1, Label::LabelName(pc as u64))?;
        }
        
        Ok(instr)
    }

    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let J1_J2_S_imm10_imm11_pre = instr.op1().as_label()?.encode()?;

        // Compute all instruction fields from the operand values.
        let J1_J2_S_imm10_imm11_pre = (J1_J2_S_imm10_imm11_pre) / 2;
        let imm11 = (J1_J2_S_imm10_imm11_pre & 2047);
        let imm10 = (J1_J2_S_imm10_imm11_pre >> 11) & 1023;
        let S = (J1_J2_S_imm10_imm11_pre >> 23) & 1;
        let J2_S = (!(((J1_J2_S_imm10_imm11_pre >> 21) & 1) ^ S) & 1);
        let J1_S = (!(((J1_J2_S_imm10_imm11_pre >> 22) & 1) ^ S) & 1);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b11110000000000001101000000000000;
        instr |= (imm11 & 2047) << 0;
        instr |= (imm10 & 1023) << 16;
        instr |= (S & 1) << 26;
        instr |= (J2_S & 1) << 11;
        instr |= (J1_S & 1) << 13;

        let instr_1 = (instr & 0xffff) as u16;
        let instr_2 = ((instr >> 16) & 0xffff) as u16;
        buf.extend(instr_2.to_le_bytes());
        buf.extend(instr_1.to_le_bytes());
        Ok(4)
    }

    /// Encode an instruction part of an instruction block into `buf`.
    pub fn encode_block(instr: &mut Instruction, buf: &mut Vec<u8>, labels: &std::collections::HashMap<u64, u64>) -> Result<usize> {
        if let Label::LabelName(label_name) = instr.op1().as_label()? {
            let size = 4;
            if let Some(label_pc) = labels.get(label_name) {
                let pc = *label_pc as i64 - size - instr.pc as i64;
                instr.set_op(1, Label::Label(pc))?;
            } else {
                let pc = *label_name as i64 - size - instr.pc as i64;
                instr.set_op(1, Label::Label(pc))?;
            }
        }
        Self::encode(instr, buf)
    }
    
    /// Verifies that operand #0 is valid.
    pub fn check_op0(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::MnemonicCondition(r) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #1 is valid.
    pub fn check_op1(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Label(Label::LabelName(_)) = op {
            return Ok(())
        }
        if let Operand::Label(Label::Label(i)) = op {
            if !(-16777216..=16777214).contains(i) {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }
    
    /// Verifies that operand #4 is valid.
    pub fn check_op4(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }
    
    /// Verifies that operand #5 is valid.
    pub fn check_op5(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }
    
    /// Verifies that operand #6 is valid.
    pub fn check_op6(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }

    /// Formats the instruction.
    pub fn format(instr: &Instruction, fmt: &mut impl Formatter, output: &mut impl FormatterOutput, config: &Config) -> Result<()> {
        fmt.format_mnemonic(output, &config.global, &config.instructions.bl_i_t1, &instr)?;
        fmt.format_operand(output, &config.global, &config.instructions.bl_i_t1, &instr, 0)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.bl_i_t1, &instr, FormatterQualifier::Wide, false, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.bl_i_t1, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.bl_i_t1, &instr, 1)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`BlIT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum BlIT1Aliases {
    None,
}

/// Type that represents encoding identifiers for [`BlIT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum BlIT1Encodings {
    None
}

// ---------------------------------------------------------------------------
// Iclass IclassBlIT2
// ---------------------------------------------------------------------------

/// Type that represents the IclassBlIT2 instruction class.
pub(crate) struct IclassBlIT2;

impl IclassBlIT2 {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let field_28 = (data >> 27) & 3;
        let field_28_post = field_28;
        let S = (data >> 26) & 1;
        let S_post = S;
        let J2 = (data >> 11) & 1;
        let J2_post = J2;
        let H = (data >> 0) & 1;
        let H_post = H;
        let field_31 = (data >> 29) & 7;
        let field_31_post = field_31;
        let J1 = (data >> 13) & 1;
        let J1_post = J1;
        let field_15 = (data >> 15) & 1;
        let field_15_post = field_15;
        let imm10H = (data >> 16) & 1023;
        let imm10H_post = imm10H;
        let field_12 = (data >> 12) & 1;
        let field_12_post = field_12;
        let field_14 = (data >> 14) & 1;
        let field_14_post = field_14;
        let imm10L = (data >> 1) & 1023;
        let imm10L_post = imm10L;


        return BlIT2::decode(data as u32, decoder);

        unreachable!()
    }
}

/// BLX T2 encoding.
///
/// # Encoding
///
/// <table style="font-family: courier, monospace">
///     <tr>
///         <td style="border: none">31</td>
///         <td style="border: none">30</td>
///         <td style="border: none">29</td>
///         <td style="border: none">28</td>
///         <td style="border: none">27</td>
///         <td style="border: none">26</td>
///         <td style="border: none">25</td>
///         <td style="border: none">24</td>
///         <td style="border: none">23</td>
///         <td style="border: none">22</td>
///         <td style="border: none">21</td>
///         <td style="border: none">20</td>
///         <td style="border: none">19</td>
///         <td style="border: none">18</td>
///         <td style="border: none">17</td>
///         <td style="border: none">16</td>
///         <td style="border: none">15</td>
///         <td style="border: none">14</td>
///         <td style="border: none">13</td>
///         <td style="border: none">12</td>
///         <td style="border: none">11</td>
///         <td style="border: none">10</td>
///         <td style="border: none">9</td>
///         <td style="border: none">8</td>
///         <td style="border: none">7</td>
///         <td style="border: none">6</td>
///         <td style="border: none">5</td>
///         <td style="border: none">4</td>
///         <td style="border: none">3</td>
///         <td style="border: none">2</td>
///         <td style="border: none">1</td>
///         <td style="border: none">0</td>
///     </tr>
///     <tr>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="1">S</td>
/// <td style="text-align: center" colspan="10">imm10H</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="1">J1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="1">J2</td>
/// <td style="text-align: center" colspan="10">imm10L</td>
/// <td style="text-align: center" colspan="1">H</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="10"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="10"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
///     </tr>
/// </table>
pub struct BlIT2;

impl BlIT2 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::BLX
    }

    /// Returns the instruction condition information.
    pub fn condition(instr: &Instruction) -> ConditionalInstruction {
        ConditionalInstruction::Condition(0, false, false)
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {4}

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let S = (data >> 26) & 1;
        let S_post = S;
        let imm10H = (data >> 16) & 1023;
        let imm10H_post = imm10H;
        let J1 = (data >> 13) & 1;
        let J1_post = J1;
        let J2 = (data >> 11) & 1;
        let J2_post = J2;
        let imm10L = (data >> 1) & 1023;
        let imm10L_post = imm10L;
        let H = (data >> 0) & 1;
        let H_post = H;
        
        // Compute the dependency values for the operands.
        let J1_J2_S_imm10H_imm10L_post = (((((S << 22) | ((!((S) ^ (J1)) & 1) << 21) | ((!((S) ^ (J2)) & 1) << 20) | (imm10H << 10) | imm10L) as i32) * 4) << 7) >> 7;

        // Operand values are computed from the base fields and the dependencies.
        let op_0 = MnemonicCondition::Al;
        let op_1 = Label::decode(J1_J2_S_imm10H_imm10L_post.into());

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::BL_i_T2)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .build();
        
        // For encodings using labels, we check if we are decoding instruction blocks,
        // which requires labels to be tracked.
        if decoder.block_decoding {
            // TODO: handle addition
            // The label target is computed from the value stored in the corresponding operand.
            let size = 4;
            let pc = size + match instr.op1().as_label()? {
                Label::Label(imm) => ((decoder.pc as u64) as i64 + *imm as i64) as u32,
                _ => unreachable!(),
            };
            // The label target is added to the decoder hashset and will be used
            // to see if labels should be added in the resulting decoded instructions block.
            decoder.labels.insert(pc);
            // The operand is also replaced by a named label that references the label
            // that was added to the hashset.
            instr.set_op(1, Label::LabelName(pc as u64))?;
        }
        
        Ok(instr)
    }

    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let J1_J2_S_imm10H_imm10L_pre = instr.op1().as_label()?.encode()?;

        // Compute all instruction fields from the operand values.
        let J1_J2_S_imm10H_imm10L_pre = (J1_J2_S_imm10H_imm10L_pre) / 4;
        let imm10L = (J1_J2_S_imm10H_imm10L_pre & 1023);
        let imm10H = (J1_J2_S_imm10H_imm10L_pre >> 10) & 1023;
        let S = (J1_J2_S_imm10H_imm10L_pre >> 22) & 1;
        let J2_S = (!(((J1_J2_S_imm10H_imm10L_pre >> 20) & 1) ^ S) & 1);
        let J1_S = (!(((J1_J2_S_imm10H_imm10L_pre >> 21) & 1) ^ S) & 1);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b11110000000000001100000000000000;
        instr |= (imm10L & 1023) << 1;
        instr |= (imm10H & 1023) << 16;
        instr |= (S & 1) << 26;
        instr |= (J2_S & 1) << 11;
        instr |= (J1_S & 1) << 13;

        let instr_1 = (instr & 0xffff) as u16;
        let instr_2 = ((instr >> 16) & 0xffff) as u16;
        buf.extend(instr_2.to_le_bytes());
        buf.extend(instr_1.to_le_bytes());
        Ok(4)
    }

    /// Encode an instruction part of an instruction block into `buf`.
    pub fn encode_block(instr: &mut Instruction, buf: &mut Vec<u8>, labels: &std::collections::HashMap<u64, u64>) -> Result<usize> {
        if let Label::LabelName(label_name) = instr.op1().as_label()? {
            let size = 4;
            if let Some(label_pc) = labels.get(label_name) {
                let pc = *label_pc as i64 - size - instr.pc as i64;
                instr.set_op(1, Label::Label(pc))?;
            } else {
                let pc = *label_name as i64 - size - instr.pc as i64;
                instr.set_op(1, Label::Label(pc))?;
            }
        }
        Self::encode(instr, buf)
    }
    
    /// Verifies that operand #0 is valid.
    pub fn check_op0(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::MnemonicCondition(r) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #1 is valid.
    pub fn check_op1(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Label(Label::LabelName(_)) = op {
            return Ok(())
        }
        if let Operand::Label(Label::Label(i)) = op {
            if !(-16777216..=16777212).contains(i) {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }
    
    /// Verifies that operand #4 is valid.
    pub fn check_op4(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }
    
    /// Verifies that operand #5 is valid.
    pub fn check_op5(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }
    
    /// Verifies that operand #6 is valid.
    pub fn check_op6(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }

    /// Formats the instruction.
    pub fn format(instr: &Instruction, fmt: &mut impl Formatter, output: &mut impl FormatterOutput, config: &Config) -> Result<()> {
        fmt.format_mnemonic(output, &config.global, &config.instructions.bl_i_t2, &instr)?;
        fmt.format_operand(output, &config.global, &config.instructions.bl_i_t2, &instr, 0)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.bl_i_t2, &instr, FormatterQualifier::Wide, false, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.bl_i_t2, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.bl_i_t2, &instr, 1)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`BlIT2`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum BlIT2Aliases {
    None,
}

/// Type that represents encoding identifiers for [`BlIT2`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum BlIT2Encodings {
    None
}

