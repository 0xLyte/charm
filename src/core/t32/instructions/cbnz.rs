//! # CBNZ, CBZ
//!
//! Compare and Branch on Nonzero and Compare and Branch on Zero compare the value in a register with zero, and conditionally branch forward a constant value. They do not affect the condition flags.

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
// Iclass IclassCbnzT1
// ---------------------------------------------------------------------------

/// Type that represents the IclassCbnzT1 instruction class.
pub(crate) struct IclassCbnzT1;

impl IclassCbnzT1 {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let field_15 = (data >> 12) & 15;
        let field_15_post = field_15;
        let Rn = (data >> 0) & 7;
        let Rn_post = Rn;
        let field_8 = (data >> 8) & 1;
        let field_8_post = field_8;
        let i = (data >> 9) & 1;
        let i_post = i;
        let op = (data >> 11) & 1;
        let op_post = op;
        let imm5 = (data >> 3) & 31;
        let imm5_post = imm5;
        let field_10 = (data >> 10) & 1;
        let field_10_post = field_10;


        if (op_post == 1) {
            return CbnzT1::decode(data as u32, decoder);
        }

        if (op_post == 0) {
            return CbzT1::decode(data as u32, decoder);
        }

        unreachable!()
    }
}

/// CBNZ T1 encoding.
///
/// # Encoding
///
/// <table style="font-family: courier, monospace">
///     <tr>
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
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="1">op</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="1">i</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="5">imm5</td>
/// <td style="text-align: center" colspan="3">Rn</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
///     </tr>
/// </table>
pub struct CbnzT1;

impl CbnzT1 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::CBNZ
    }

    /// Returns the instruction condition information.
    pub fn condition(instr: &Instruction) -> ConditionalInstruction {
        ConditionalInstruction::None
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {2}

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let i = (data >> 9) & 1;
        let i_post = i;
        let imm5 = (data >> 3) & 31;
        let imm5_post = imm5;
        let Rn = (data >> 0) & 7;
        let Rn_post = Rn;
        
        // Compute the dependency values for the operands.
        let i_imm5_post = ((i << 5) | imm5) * 2;
        let Rn_post = Rn;

        // Operand values are computed from the base fields and the dependencies.
        let op_0 = Register::decode(Rn_post)?;
        let op_1 = Label::decode(i_imm5_post.into());

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::CBNZ_T1)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .build();
        
        // For encodings using labels, we check if we are decoding instruction blocks,
        // which requires labels to be tracked.
        if decoder.block_decoding {
            // TODO: handle addition
            // The label target is computed from the value stored in the corresponding operand.
            let size = 2;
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
        let Rn_pre = instr.op0().as_register()?.encode();
        let i_imm5_pre = instr.op1().as_label()?.encode()?;

        // Compute all instruction fields from the operand values.
        let Rn = (Rn_pre & 7);
        let i_imm5_pre = (i_imm5_pre) / 2;
        let imm5 = (i_imm5_pre & 31);
        let i = (i_imm5_pre >> 5) & 1;

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b1011100100000000;
        instr |= (Rn & 7) << 0;
        instr |= (imm5 & 31) << 3;
        instr |= (i & 1) << 9;

        let instr = instr as u16;
        buf.extend(instr.to_le_bytes());
        Ok(2)
    }

    /// Encode an instruction part of an instruction block into `buf`.
    pub fn encode_block(instr: &mut Instruction, buf: &mut Vec<u8>, labels: &std::collections::HashMap<u64, u64>) -> Result<usize> {
        if let Label::LabelName(label_name) = instr.op1().as_label()? {
            let size = 2;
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
        
        if let Operand::Register(r) = op {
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
            if !(0..=126).contains(i) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.cbnz_t1, &instr)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.cbnz_t1, &instr, FormatterQualifier::Narrow, false, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.cbnz_t1, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.cbnz_t1, &instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.cbnz_t1, &instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.cbnz_t1, &instr, 1)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`CbnzT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum CbnzT1Aliases {
    None,
}

/// Type that represents encoding identifiers for [`CbnzT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum CbnzT1Encodings {
    None
}

/// CBZ T1 encoding.
///
/// # Encoding
///
/// <table style="font-family: courier, monospace">
///     <tr>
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
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="1">op</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="1">i</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="5">imm5</td>
/// <td style="text-align: center" colspan="3">Rn</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
///     </tr>
/// </table>
pub struct CbzT1;

impl CbzT1 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::CBZ
    }

    /// Returns the instruction condition information.
    pub fn condition(instr: &Instruction) -> ConditionalInstruction {
        ConditionalInstruction::None
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {2}

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let i = (data >> 9) & 1;
        let i_post = i;
        let imm5 = (data >> 3) & 31;
        let imm5_post = imm5;
        let Rn = (data >> 0) & 7;
        let Rn_post = Rn;
        
        // Compute the dependency values for the operands.
        let i_imm5_post = ((i << 5) | imm5) * 2;
        let Rn_post = Rn;

        // Operand values are computed from the base fields and the dependencies.
        let op_0 = Register::decode(Rn_post)?;
        let op_1 = Label::decode(i_imm5_post.into());

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::CBZ_T1)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .build();
        
        // For encodings using labels, we check if we are decoding instruction blocks,
        // which requires labels to be tracked.
        if decoder.block_decoding {
            // TODO: handle addition
            // The label target is computed from the value stored in the corresponding operand.
            let size = 2;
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
        let Rn_pre = instr.op0().as_register()?.encode();
        let i_imm5_pre = instr.op1().as_label()?.encode()?;

        // Compute all instruction fields from the operand values.
        let Rn = (Rn_pre & 7);
        let i_imm5_pre = (i_imm5_pre) / 2;
        let imm5 = (i_imm5_pre & 31);
        let i = (i_imm5_pre >> 5) & 1;

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b1011000100000000;
        instr |= (Rn & 7) << 0;
        instr |= (imm5 & 31) << 3;
        instr |= (i & 1) << 9;

        let instr = instr as u16;
        buf.extend(instr.to_le_bytes());
        Ok(2)
    }

    /// Encode an instruction part of an instruction block into `buf`.
    pub fn encode_block(instr: &mut Instruction, buf: &mut Vec<u8>, labels: &std::collections::HashMap<u64, u64>) -> Result<usize> {
        if let Label::LabelName(label_name) = instr.op1().as_label()? {
            let size = 2;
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
        
        if let Operand::Register(r) = op {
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
            if !(0..=126).contains(i) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.cbz_t1, &instr)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.cbz_t1, &instr, FormatterQualifier::Narrow, false, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.cbz_t1, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.cbz_t1, &instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.cbz_t1, &instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.cbz_t1, &instr, 1)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`CbzT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum CbzT1Aliases {
    None,
}

/// Type that represents encoding identifiers for [`CbzT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum CbzT1Encodings {
    None
}

