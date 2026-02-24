//! # B
//!
//! Branch causes a branch to a target address.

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
// Iclass IclassBT1
// ---------------------------------------------------------------------------

/// Type that represents the IclassBT1 instruction class.
pub(crate) struct IclassBT1;

impl IclassBT1 {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let imm8 = (data >> 0) & 255;
        let imm8_post = imm8;
        let cond = (data >> 8) & 15;
        let cond_post = cond;
        let field_15 = (data >> 12) & 15;
        let field_15_post = field_15;


        return BT1::decode(data as u32, decoder);

        unreachable!()
    }
}

/// B T1 encoding.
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
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="4">!= 111x</td>
/// <td style="text-align: center" colspan="8">imm8</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="4">cond</td>
/// <td style="text-align: center; border: none" colspan="8"></td>
///     </tr>
/// </table>
pub struct BT1;

impl BT1 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::B
    }

    /// Returns the instruction condition information.
    pub fn condition(instr: &Instruction) -> ConditionalInstruction {
        ConditionalInstruction::Condition(0, false, false)
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {2}

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let cond = (data >> 8) & 15;
        let cond_post = cond;
        let imm8 = (data >> 0) & 255;
        let imm8_post = imm8;
        
        // Checks to pass in order for the encoding to be accepted.
        if !((decoder.it_block.is_none())) {
            todo!()
        }
        
        // Compute the dependency values for the operands.
        let cond_post = cond;
        let imm8_post = ((((imm8) as i32) * 2) << 23) >> 23;

        // Operand values are computed from the base fields and the dependencies.
        let op_0 = MnemonicCondition::decode(cond_post)?;
        let op_1 = Label::decode(imm8_post.into());

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::B_T1)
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
        let cond_pre = instr.op0().as_mnemonic_condition()?.encode();
        let imm8_pre = instr.op1().as_label()?.encode()?;

        // Compute all instruction fields from the operand values.
        let cond = (cond_pre & 15);
        let imm8_pre = (imm8_pre) / 2;
        let imm8 = (imm8_pre & 255);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b1101000000000000;
        instr |= (cond & 15) << 8;
        instr |= (imm8 & 255) << 0;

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
            if !(-256..=254).contains(i) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.b_t1, &instr)?;
        fmt.format_operand(output, &config.global, &config.instructions.b_t1, &instr, 0)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.b_t1, &instr, FormatterQualifier::Narrow, true, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.b_t1, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.b_t1, &instr, 1)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`BT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum BT1Aliases {
    None,
}

/// Type that represents encoding identifiers for [`BT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum BT1Encodings {
    None
}

// ---------------------------------------------------------------------------
// Iclass IclassBT2
// ---------------------------------------------------------------------------

/// Type that represents the IclassBT2 instruction class.
pub(crate) struct IclassBT2;

impl IclassBT2 {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let op0 = (data >> 13) & 7;
        let op0_post = op0;
        let op1 = (data >> 11) & 3;
        let op1_post = op1;
        let imm11 = (data >> 0) & 2047;
        let imm11_post = imm11;


        return BT2::decode(data as u32, decoder);

        unreachable!()
    }
}

/// B T2 encoding.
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
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="11">imm11</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="3">op0</td>
/// <td style="text-align: center; border: none" colspan="2">op1</td>
/// <td style="text-align: center; border: none" colspan="11"></td>
///     </tr>
/// </table>
pub struct BT2;

impl BT2 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::B
    }

    /// Returns the instruction condition information.
    pub fn condition(instr: &Instruction) -> ConditionalInstruction {
        ConditionalInstruction::Condition(0, true, false)
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {2}

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let imm11 = (data >> 0) & 2047;
        let imm11_post = imm11;
        
        // Compute the dependency values for the operands.
        let imm11_post = ((((imm11) as i32) * 2) << 20) >> 20;

        // Operand values are computed from the base fields and the dependencies.
        let op_0 = MnemonicCondition::Al;
        let op_1 = Label::decode(imm11_post.into());

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::B_T2)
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
        let imm11_pre = instr.op1().as_label()?.encode()?;

        // Compute all instruction fields from the operand values.
        let imm11_pre = (imm11_pre) / 2;
        let imm11 = (imm11_pre & 2047);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b1110000000000000;
        instr |= (imm11 & 2047) << 0;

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
            if !(-2048..=2046).contains(i) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.b_t2, &instr)?;
        fmt.format_operand(output, &config.global, &config.instructions.b_t2, &instr, 0)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.b_t2, &instr, FormatterQualifier::Narrow, true, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.b_t2, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.b_t2, &instr, 1)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`BT2`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum BT2Aliases {
    None,
}

/// Type that represents encoding identifiers for [`BT2`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum BT2Encodings {
    None
}

// ---------------------------------------------------------------------------
// Iclass IclassBT3
// ---------------------------------------------------------------------------

/// Type that represents the IclassBT3 instruction class.
pub(crate) struct IclassBT3;

impl IclassBT3 {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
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
        let cond = (data >> 22) & 15;
        let cond_post = cond;
        let field_15 = (data >> 15) & 1;
        let field_15_post = field_15;
        let field_12 = (data >> 12) & 1;
        let field_12_post = field_12;
        let field_14 = (data >> 14) & 1;
        let field_14_post = field_14;
        let imm6 = (data >> 16) & 63;
        let imm6_post = imm6;


        return BT3::decode(data as u32, decoder);

        unreachable!()
    }
}

/// B T3 encoding.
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
///          <td style="text-align: center; border-right: none" colspan="4">!= 111x</td>
/// <td style="text-align: center" colspan="6">imm6</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="1">J1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="1">J2</td>
/// <td style="text-align: center" colspan="11">imm11</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="4">cond</td>
/// <td style="text-align: center; border: none" colspan="6"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="11"></td>
///     </tr>
/// </table>
pub struct BT3;

impl BT3 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(instr: &Instruction) -> Mnemonic {
        match instr.encoding {
            Encoding::Alt1 => Mnemonic::B,
            Encoding::Alt2 => Mnemonic::B,
            _ => todo!()
        }
    }

    /// Returns the instruction condition information.
    pub fn condition(instr: &Instruction) -> ConditionalInstruction {
        match instr.encoding {
            Encoding::Alt1 => {
                ConditionalInstruction::Condition(0, false, false)
            }
            Encoding::Alt2 => {
                ConditionalInstruction::Condition(0, false, false)
            }
            _ => todo!()
        }
    }

    /// Returns the instruction size.
    pub fn size(instr: &Instruction) -> usize {
        match instr.encoding {
            Encoding::Alt1 =>  4,
            Encoding::Alt2 =>  4,
            _ => todo!()
        }
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let S = (data >> 26) & 1;
        let S_post = S;
        let cond = (data >> 22) & 15;
        let cond_post = cond;
        let imm6 = (data >> 16) & 63;
        let imm6_post = imm6;
        let J1 = (data >> 13) & 1;
        let J1_post = J1;
        let J2 = (data >> 11) & 1;
        let J2_post = J2;
        let imm11 = (data >> 0) & 2047;
        let imm11_post = imm11;
        let cond_post = cond;
        let J1_J2_S_imm11_imm6_post = (((((S << 19) | (J2 << 18) | (J1 << 17) | (imm6 << 11) | imm11) as i32) * 2) << 11) >> 11;

        // Checks if preferred encodings have been configured.
        if let Some(encoding) = decoder.config.instructions.b_t3.encodings {
            match encoding {
                BT3Encodings::Alt1 => {
                    // Operand values are computed from the base fields.
                    let cond_post = cond;
                    let op_0 = MnemonicCondition::decode(cond_post)?;
                    let J1_J2_S_imm11_imm6_post = (((((S << 19) | (J2 << 18) | (J1 << 17) | (imm6 << 11) | imm11) as i32) * 2) << 11) >> 11;
                    let op_1 = Label::decode(J1_J2_S_imm11_imm6_post.into());

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::B_T3, Encoding::Alt1)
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
                    
                    return Ok(instr);
                }
                BT3Encodings::Alt2 => {
                    // Operand values are computed from the base fields.
                    let cond_post = cond;
                    let op_0 = MnemonicCondition::decode(cond_post)?;
                    let J1_J2_S_imm11_imm6_post = (((((S << 19) | (J2 << 18) | (J1 << 17) | (imm6 << 11) | imm11) as i32) * 2) << 11) >> 11;
                    let op_1 = Label::decode(J1_J2_S_imm11_imm6_post.into());

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::B_T3, Encoding::Alt2)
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
                    
                    return Ok(instr);
                }
            }
        }
        
        if (decoder.it_block.is_none()) && ((J1_J2_S_imm11_imm6_post <= 254)) {
            // Operand values are computed from the base fields.
            let cond_post = cond;
            let op_0 = MnemonicCondition::decode(cond_post)?;
            let J1_J2_S_imm11_imm6_post = (((((S << 19) | (J2 << 18) | (J1 << 17) | (imm6 << 11) | imm11) as i32) * 2) << 11) >> 11;
            let op_1 = Label::decode(J1_J2_S_imm11_imm6_post.into());

            // The instruction is then created from the operands.
            let mut instr = Instruction::builder_multi(Code::B_T3, Encoding::Alt1)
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
            
            return Ok(instr);
        }
        
        
        if (decoder.it_block.is_none()) {
            // Operand values are computed from the base fields.
            let cond_post = cond;
            let op_0 = MnemonicCondition::decode(cond_post)?;
            let J1_J2_S_imm11_imm6_post = (((((S << 19) | (J2 << 18) | (J1 << 17) | (imm6 << 11) | imm11) as i32) * 2) << 11) >> 11;
            let op_1 = Label::decode(J1_J2_S_imm11_imm6_post.into());

            // The instruction is then created from the operands.
            let mut instr = Instruction::builder_multi(Code::B_T3, Encoding::Alt2)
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
            
            return Ok(instr);
        }
        
        
        unreachable!()
    }

    /// Encodes the instruction into `buf`.
    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        match instr.encoding {
            Encoding::Alt1 => {
                // Retrieve all operand values.
                let cond_pre = instr.op0().as_mnemonic_condition()?.encode();
                let J1_J2_S_imm11_imm6_pre = instr.op1().as_label()?.encode()?;

                // Compute all instruction fields from the operand values.
                let cond = (cond_pre & 15);
                let J1_J2_S_imm11_imm6_pre = (J1_J2_S_imm11_imm6_pre) / 2;
                let imm11 = (J1_J2_S_imm11_imm6_pre & 2047);
                let imm6 = (J1_J2_S_imm11_imm6_pre >> 11) & 63;
                let J1 = (J1_J2_S_imm11_imm6_pre >> 17) & 1;
                let J2 = (J1_J2_S_imm11_imm6_pre >> 18) & 1;
                let S = (J1_J2_S_imm11_imm6_pre >> 19) & 1;

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11110000000000001000000000000000;
                instr |= (cond & 15) << 22;
                instr |= (imm11 & 2047) << 0;
                instr |= (imm6 & 63) << 16;
                instr |= (J1 & 1) << 13;
                instr |= (J2 & 1) << 11;
                instr |= (S & 1) << 26;

                let instr_1 = (instr & 0xffff) as u16;
                let instr_2 = ((instr >> 16) & 0xffff) as u16;
                buf.extend(instr_2.to_le_bytes());
                buf.extend(instr_1.to_le_bytes());
                return Ok(4);
            }
            Encoding::Alt2 => {
                // Retrieve all operand values.
                let cond_pre = instr.op0().as_mnemonic_condition()?.encode();
                let J1_J2_S_imm11_imm6_pre = instr.op1().as_label()?.encode()?;

                // Compute all instruction fields from the operand values.
                let cond = (cond_pre & 15);
                let J1_J2_S_imm11_imm6_pre = (J1_J2_S_imm11_imm6_pre) / 2;
                let imm11 = (J1_J2_S_imm11_imm6_pre & 2047);
                let imm6 = (J1_J2_S_imm11_imm6_pre >> 11) & 63;
                let J1 = (J1_J2_S_imm11_imm6_pre >> 17) & 1;
                let J2 = (J1_J2_S_imm11_imm6_pre >> 18) & 1;
                let S = (J1_J2_S_imm11_imm6_pre >> 19) & 1;

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11110000000000001000000000000000;
                instr |= (cond & 15) << 22;
                instr |= (imm11 & 2047) << 0;
                instr |= (imm6 & 63) << 16;
                instr |= (J1 & 1) << 13;
                instr |= (J2 & 1) << 11;
                instr |= (S & 1) << 26;

                let instr_1 = (instr & 0xffff) as u16;
                let instr_2 = ((instr >> 16) & 0xffff) as u16;
                buf.extend(instr_2.to_le_bytes());
                buf.extend(instr_1.to_le_bytes());
                return Ok(4);
            }
            _ => todo!()
        }
        unreachable!()
    }

    /// Encode an instruction part of an instruction block into `buf`.
    pub fn encode_block(instr: &mut Instruction, buf: &mut Vec<u8>, labels: &std::collections::HashMap<u64, u64>) -> Result<usize> {
        match instr.encoding {
            Encoding::Alt1 => {
                if let Label::LabelName(label_name) = instr.op1().as_label()? {
                    let size =4;
                    if let Some(label_pc) = labels.get(label_name) {
                        // TODO: handle addition
                        let pc = *label_pc as i64 - size - instr.pc as i64;
                        instr.set_op(1, Label::Label(pc))?;
                    } else {
                        // TODO: handle addition
                        let pc = *label_name as i64 - size - instr.pc as i64;
                        instr.set_op(1, Label::Label(pc))?;
                    }
                }
                Self::encode(instr, buf)
            }
            Encoding::Alt2 => {
                if let Label::LabelName(label_name) = instr.op1().as_label()? {
                    let size =4;
                    if let Some(label_pc) = labels.get(label_name) {
                        // TODO: handle addition
                        let pc = *label_pc as i64 - size - instr.pc as i64;
                        instr.set_op(1, Label::Label(pc))?;
                    } else {
                        // TODO: handle addition
                        let pc = *label_name as i64 - size - instr.pc as i64;
                        instr.set_op(1, Label::Label(pc))?;
                    }
                }
                Self::encode(instr, buf)
            }
            _ => todo!()
        }
    }
    
    /// Verifies that operand #0 is valid.
    pub fn check_op0(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                if let Operand::MnemonicCondition(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt2 => {
                if let Operand::MnemonicCondition(r) = op {
                    return Ok(())
                }
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #1 is valid.
    pub fn check_op1(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                if let Operand::Label(Label::LabelName(_)) = op {
                    return Ok(())
                }
                if let Operand::Label(Label::Label(i)) = op {
                    if !(-1048576..=1048574).contains(i) {
                        todo!()
                    }
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt2 => {
                if let Operand::Label(Label::LabelName(_)) = op {
                    return Ok(())
                }
                if let Operand::Label(Label::Label(i)) = op {
                    if !(-1048576..=1048574).contains(i) {
                        todo!()
                    }
                    return Ok(())
                }
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                todo!()
            }
            Encoding::Alt2 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                todo!()
            }
            Encoding::Alt2 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #4 is valid.
    pub fn check_op4(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                todo!()
            }
            Encoding::Alt2 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #5 is valid.
    pub fn check_op5(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                todo!()
            }
            Encoding::Alt2 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #6 is valid.
    pub fn check_op6(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                todo!()
            }
            Encoding::Alt2 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }

    /// Formats the instruction.
    pub fn format(instr: &Instruction, fmt: &mut impl Formatter, output: &mut impl FormatterOutput, config: &Config) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.b_t3, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.b_t3, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.b_t3, &instr, FormatterQualifier::Wide, true, true)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.b_t3, &instr, FormatterTextKind::Space)?;
                fmt.format_operand(output, &config.global, &config.instructions.b_t3, &instr, 1)?;
                return Ok(());
            }
            Encoding::Alt2 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.b_t3, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.b_t3, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.b_t3, &instr, FormatterQualifier::Wide, true, false)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.b_t3, &instr, FormatterTextKind::Space)?;
                fmt.format_operand(output, &config.global, &config.instructions.b_t3, &instr, 1)?;
                return Ok(());
            }
            _ => todo!()
        }
        unreachable!()
    }
}

/// Type that represents alias identifiers for [`BT3`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum BT3Aliases {
    None,
}

/// Type that represents encoding identifiers for [`BT3`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum BT3Encodings {
    Alt1,
    Alt2,
}

// ---------------------------------------------------------------------------
// Iclass IclassBT4
// ---------------------------------------------------------------------------

/// Type that represents the IclassBT4 instruction class.
pub(crate) struct IclassBT4;

impl IclassBT4 {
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


        return BT4::decode(data as u32, decoder);

        unreachable!()
    }
}

/// B T4 encoding.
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
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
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
pub struct BT4;

impl BT4 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(instr: &Instruction) -> Mnemonic {
        match instr.encoding {
            Encoding::Alt1 => Mnemonic::B,
            Encoding::Alt2 => Mnemonic::B,
            _ => todo!()
        }
    }

    /// Returns the instruction condition information.
    pub fn condition(instr: &Instruction) -> ConditionalInstruction {
        match instr.encoding {
            Encoding::Alt1 => {
                ConditionalInstruction::Condition(0, false, false)
            }
            Encoding::Alt2 => {
                ConditionalInstruction::Condition(0, false, false)
            }
            _ => todo!()
        }
    }

    /// Returns the instruction size.
    pub fn size(instr: &Instruction) -> usize {
        match instr.encoding {
            Encoding::Alt2 =>  4,
            Encoding::Alt1 =>  4,
            _ => todo!()
        }
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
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
        let J1_J2_S_imm10_imm11_post = (((((S << 23) | ((!((S) ^ (J1)) & 1) << 22) | ((!((S) ^ (J2)) & 1) << 21) | (imm10 << 11) | imm11) as i32) * 2) << 7) >> 7;

        // Checks if preferred encodings have been configured.
        if let Some(encoding) = decoder.config.instructions.b_t4.encodings {
            match encoding {
                BT4Encodings::Alt2 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let J1_J2_S_imm10_imm11_post = (((((S << 23) | ((!((S) ^ (J1)) & 1) << 22) | ((!((S) ^ (J2)) & 1) << 21) | (imm10 << 11) | imm11) as i32) * 2) << 7) >> 7;
                    let op_1 = Label::decode(J1_J2_S_imm10_imm11_post.into());

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::B_T4, Encoding::Alt2)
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
                    
                    return Ok(instr);
                }
                BT4Encodings::Alt1 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let J1_J2_S_imm10_imm11_post = (((((S << 23) | ((!((S) ^ (J1)) & 1) << 22) | ((!((S) ^ (J2)) & 1) << 21) | (imm10 << 11) | imm11) as i32) * 2) << 7) >> 7;
                    let op_1 = Label::decode(J1_J2_S_imm10_imm11_post.into());

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::B_T4, Encoding::Alt1)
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
                    
                    return Ok(instr);
                }
            }
        }
        
        if ((J1_J2_S_imm10_imm11_post <= 2046)) {
            // Operand values are computed from the base fields.
            let op_0 = MnemonicCondition::Al;
            let J1_J2_S_imm10_imm11_post = (((((S << 23) | ((!((S) ^ (J1)) & 1) << 22) | ((!((S) ^ (J2)) & 1) << 21) | (imm10 << 11) | imm11) as i32) * 2) << 7) >> 7;
            let op_1 = Label::decode(J1_J2_S_imm10_imm11_post.into());

            // The instruction is then created from the operands.
            let mut instr = Instruction::builder_multi(Code::B_T4, Encoding::Alt2)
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
            
            return Ok(instr);
        }
        
        
        // Operand values are computed from the base fields.
        let op_0 = MnemonicCondition::Al;
        let J1_J2_S_imm10_imm11_post = (((((S << 23) | ((!((S) ^ (J1)) & 1) << 22) | ((!((S) ^ (J2)) & 1) << 21) | (imm10 << 11) | imm11) as i32) * 2) << 7) >> 7;
        let op_1 = Label::decode(J1_J2_S_imm10_imm11_post.into());
        // The instruction is then created from the operands.
        let mut instr = Instruction::builder_multi(Code::B_T4, Encoding::Alt1)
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
        
        return Ok(instr);
        
        unreachable!()
    }

    /// Encodes the instruction into `buf`.
    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        match instr.encoding {
            Encoding::Alt2 => {
                // Retrieve all operand values.
                let J1_J2_S_imm10_imm11_pre = instr.op1().as_label()?.encode()?;

                // Compute all instruction fields from the operand values.
                let J1_J2_S_imm10_imm11_pre = (J1_J2_S_imm10_imm11_pre) / 2;
                let imm11 = (J1_J2_S_imm10_imm11_pre & 2047);
                let imm10 = (J1_J2_S_imm10_imm11_pre >> 11) & 1023;
                let S = (J1_J2_S_imm10_imm11_pre >> 23) & 1;
                let J2_S = (!(((J1_J2_S_imm10_imm11_pre >> 21) & 1) ^ S) & 1);
                let J1_S = (!(((J1_J2_S_imm10_imm11_pre >> 22) & 1) ^ S) & 1);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11110000000000001001000000000000;
                instr |= (imm11 & 2047) << 0;
                instr |= (imm10 & 1023) << 16;
                instr |= (S & 1) << 26;
                instr |= (J2_S & 1) << 11;
                instr |= (J1_S & 1) << 13;

                let instr_1 = (instr & 0xffff) as u16;
                let instr_2 = ((instr >> 16) & 0xffff) as u16;
                buf.extend(instr_2.to_le_bytes());
                buf.extend(instr_1.to_le_bytes());
                return Ok(4);
            }
            Encoding::Alt1 => {
                // Retrieve all operand values.
                let J1_J2_S_imm10_imm11_pre = instr.op1().as_label()?.encode()?;

                // Compute all instruction fields from the operand values.
                let J1_J2_S_imm10_imm11_pre = (J1_J2_S_imm10_imm11_pre) / 2;
                let imm11 = (J1_J2_S_imm10_imm11_pre & 2047);
                let imm10 = (J1_J2_S_imm10_imm11_pre >> 11) & 1023;
                let S = (J1_J2_S_imm10_imm11_pre >> 23) & 1;
                let J2_S = (!(((J1_J2_S_imm10_imm11_pre >> 21) & 1) ^ S) & 1);
                let J1_S = (!(((J1_J2_S_imm10_imm11_pre >> 22) & 1) ^ S) & 1);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11110000000000001001000000000000;
                instr |= (imm11 & 2047) << 0;
                instr |= (imm10 & 1023) << 16;
                instr |= (S & 1) << 26;
                instr |= (J2_S & 1) << 11;
                instr |= (J1_S & 1) << 13;

                let instr_1 = (instr & 0xffff) as u16;
                let instr_2 = ((instr >> 16) & 0xffff) as u16;
                buf.extend(instr_2.to_le_bytes());
                buf.extend(instr_1.to_le_bytes());
                return Ok(4);
            }
            _ => todo!()
        }
        unreachable!()
    }

    /// Encode an instruction part of an instruction block into `buf`.
    pub fn encode_block(instr: &mut Instruction, buf: &mut Vec<u8>, labels: &std::collections::HashMap<u64, u64>) -> Result<usize> {
        match instr.encoding {
            Encoding::Alt2 => {
                if let Label::LabelName(label_name) = instr.op1().as_label()? {
                    let size =4;
                    if let Some(label_pc) = labels.get(label_name) {
                        // TODO: handle addition
                        let pc = *label_pc as i64 - size - instr.pc as i64;
                        instr.set_op(1, Label::Label(pc))?;
                    } else {
                        // TODO: handle addition
                        let pc = *label_name as i64 - size - instr.pc as i64;
                        instr.set_op(1, Label::Label(pc))?;
                    }
                }
                Self::encode(instr, buf)
            }
            Encoding::Alt1 => {
                if let Label::LabelName(label_name) = instr.op1().as_label()? {
                    let size =4;
                    if let Some(label_pc) = labels.get(label_name) {
                        // TODO: handle addition
                        let pc = *label_pc as i64 - size - instr.pc as i64;
                        instr.set_op(1, Label::Label(pc))?;
                    } else {
                        // TODO: handle addition
                        let pc = *label_name as i64 - size - instr.pc as i64;
                        instr.set_op(1, Label::Label(pc))?;
                    }
                }
                Self::encode(instr, buf)
            }
            _ => todo!()
        }
    }
    
    /// Verifies that operand #0 is valid.
    pub fn check_op0(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt2 => {
                if let Operand::MnemonicCondition(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt1 => {
                if let Operand::MnemonicCondition(r) = op {
                    return Ok(())
                }
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #1 is valid.
    pub fn check_op1(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt2 => {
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
            Encoding::Alt1 => {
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
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt2 => {
                todo!()
            }
            Encoding::Alt1 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt2 => {
                todo!()
            }
            Encoding::Alt1 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #4 is valid.
    pub fn check_op4(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt2 => {
                todo!()
            }
            Encoding::Alt1 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #5 is valid.
    pub fn check_op5(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt2 => {
                todo!()
            }
            Encoding::Alt1 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #6 is valid.
    pub fn check_op6(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt2 => {
                todo!()
            }
            Encoding::Alt1 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }

    /// Formats the instruction.
    pub fn format(instr: &Instruction, fmt: &mut impl Formatter, output: &mut impl FormatterOutput, config: &Config) -> Result<()> {
        match instr.encoding {
            Encoding::Alt2 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.b_t4, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.b_t4, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.b_t4, &instr, FormatterQualifier::Wide, true, true)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.b_t4, &instr, FormatterTextKind::Space)?;
                fmt.format_operand(output, &config.global, &config.instructions.b_t4, &instr, 1)?;
                return Ok(());
            }
            Encoding::Alt1 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.b_t4, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.b_t4, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.b_t4, &instr, FormatterQualifier::Wide, true, false)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.b_t4, &instr, FormatterTextKind::Space)?;
                fmt.format_operand(output, &config.global, &config.instructions.b_t4, &instr, 1)?;
                return Ok(());
            }
            _ => todo!()
        }
        unreachable!()
    }
}

/// Type that represents alias identifiers for [`BT4`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum BT4Aliases {
    None,
}

/// Type that represents encoding identifiers for [`BT4`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum BT4Encodings {
    Alt2,
    Alt1,
}

