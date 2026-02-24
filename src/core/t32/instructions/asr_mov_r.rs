//! # ASR (immediate)
//!
//! Arithmetic Shift Right (immediate) shifts a register value right by an immediate number of bits, shifting in copies of its sign bit, and writes the result to the destination register.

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
// Iclass IclassMovRT2Alias
// ---------------------------------------------------------------------------

/// Type that represents the IclassMovRT2Alias instruction class.
pub(crate) struct IclassMovRT2Alias;

impl IclassMovRT2Alias {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rd = (data >> 0) & 7;
        let Rd_post = Rd;
        let imm5 = (data >> 6) & 31;
        let imm5_post = imm5;
        let field_13 = (data >> 13) & 1;
        let field_13_post = field_13;
        let op = (data >> 11) & 3;
        let op_post = op;
        let Rm = (data >> 3) & 7;
        let Rm_post = Rm;
        let field_15 = (data >> 14) & 3;
        let field_15_post = field_15;


        return AsrMovRT2::decode(data as u32, decoder);

        unreachable!()
    }
}

/// ASR T2 encoding.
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
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="5">imm5</td>
/// <td style="text-align: center" colspan="3">Rm</td>
/// <td style="text-align: center" colspan="3">Rd</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2">op</td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
///     </tr>
/// </table>
pub struct AsrMovRT2;

impl AsrMovRT2 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::ASR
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
        let imm5 = (data >> 6) & 31;
        let imm5_post = imm5;
        let Rm = (data >> 3) & 7;
        let Rm_post = Rm;
        let Rd = (data >> 0) & 7;
        let Rd_post = Rd;
        
        // Compute the dependency values for the operands.
        let imm5_post = (((imm5) as i32 - 1) as u32) % 32 + 1;
        let Rd_post = Rd;
        let Rm_post = Rm;

        // Operand values are computed from the base fields and the dependencies.
        let op_0 = MnemonicCondition::Al;
        let op_1 = Register::decode(Rd_post)?;
        let op_2 = Register::decode(Rm_post)?;
        let op_3 = imm5_post as u32;

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::ASR_MOV_r_T2)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .build();
        
        Ok(instr)
    }

    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let Rd_pre = instr.op1().as_register()?.encode();
        let Rm_pre = instr.op2().as_register()?.encode();
        let imm5_pre = instr.op3().as_unsigned_immediate()? as u32;

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 7);
        let Rm = (Rm_pre & 7);
        let imm5_pre = (imm5_pre) % 32;
        let imm5 = (imm5_pre & 31);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b0001000000000000;
        instr |= (Rd & 7) << 0;
        instr |= (Rm & 7) << 3;
        instr |= (imm5 & 31) << 6;

        let instr = instr as u16;
        buf.extend(instr.to_le_bytes());
        Ok(2)
    }

    /// Encode an instruction part of an instruction block into `buf`.
    pub fn encode_block(instr: &mut Instruction, buf: &mut Vec<u8>, labels: &std::collections::HashMap<u64, u64>) -> Result<usize> {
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
        
        if let Operand::Register(r) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        
        if let Operand::Register(r) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::SignedImmediate(i) = op {
            if *i < 1 || *i > 32 {
                todo!()
            }
            return Ok(())
        }
        if let Operand::UnsignedImmediate(i) = op {
            if !(1..=32).contains(i) {
                todo!()
            }
            return Ok(())
        }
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.asr_mov_r_t2, &instr)?;
        fmt.format_operand(output, &config.global, &config.instructions.asr_mov_r_t2, &instr, 0)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.asr_mov_r_t2, &instr, FormatterQualifier::Narrow, true, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.asr_mov_r_t2, &instr, FormatterTextKind::Space)?;
        if !instr.op1().is_none() {
    fmt.format_operand(output, &config.global, &config.instructions.asr_mov_r_t2, &instr, 1)?;
    fmt.format_punctuation(output, &config.global, &config.instructions.asr_mov_r_t2, &instr, FormatterTextKind::Comma)?;
};
        fmt.format_operand(output, &config.global, &config.instructions.asr_mov_r_t2, &instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.asr_mov_r_t2, &instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.asr_mov_r_t2, &instr, FormatterTextKind::NumSign)?;
        fmt.format_operand(output, &config.global, &config.instructions.asr_mov_r_t2, &instr, 3)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`AsrMovRT2`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum AsrMovRT2Aliases {
    None,
}

/// Type that represents encoding identifiers for [`AsrMovRT2`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum AsrMovRT2Encodings {
    None
}

// ---------------------------------------------------------------------------
// Iclass IclassMovRT3Alias
// ---------------------------------------------------------------------------

/// Type that represents the IclassMovRT3Alias instruction class.
pub(crate) struct IclassMovRT3Alias;

impl IclassMovRT3Alias {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rm = (data >> 0) & 15;
        let Rm_post = Rm;
        let imm3 = (data >> 12) & 7;
        let imm3_post = imm3;
        let S = (data >> 20) & 1;
        let S_post = S;
        let imm2 = (data >> 6) & 3;
        let imm2_post = imm2;
        let field_28 = (data >> 25) & 15;
        let field_28_post = field_28;
        let stype = (data >> 4) & 3;
        let stype_post = stype;
        let field_31 = (data >> 29) & 7;
        let field_31_post = field_31;
        let Rn = (data >> 16) & 15;
        let Rn_post = Rn;
        let Rd = (data >> 8) & 15;
        let Rd_post = Rd;
        let field_15 = (data >> 15) & 1;
        let field_15_post = field_15;
        let op1 = (data >> 21) & 15;
        let op1_post = op1;


        return AsrMovRT3::decode(data as u32, decoder);

        unreachable!()
    }
}

/// ASR T3 encoding.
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
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="3">(0)</td>
/// <td style="text-align: center" colspan="3">imm3</td>
/// <td style="text-align: center" colspan="4">Rd</td>
/// <td style="text-align: center" colspan="2">imm2</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="4">Rm</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="4">op1</td>
/// <td style="text-align: center; border: none" colspan="1">S</td>
/// <td style="text-align: center; border: none" colspan="4">Rn</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="2">stype</td>
/// <td style="text-align: center; border: none" colspan="4"></td>
///     </tr>
/// </table>
pub struct AsrMovRT3;

impl AsrMovRT3 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(instr: &Instruction) -> Mnemonic {
        match instr.encoding {
            Encoding::Alt1 => Mnemonic::ASR,
            Encoding::Alt2 => Mnemonic::ASR,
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
        let imm3 = (data >> 12) & 7;
        let imm3_post = imm3;
        let Rd = (data >> 8) & 15;
        let Rd_post = Rd;
        let imm2 = (data >> 6) & 3;
        let imm2_post = imm2;
        let Rm = (data >> 0) & 15;
        let Rm_post = Rm;
        let imm2_imm3_post = ((((imm3 << 2) | imm2) as i32 - 1) as u32) % 32 + 1;
        let Rd_post = Rd;
        let Rm_post = Rm;

        // Checks if preferred encodings have been configured.
        if let Some(encoding) = decoder.config.instructions.asr_mov_r_t3.encodings {
            match encoding {
                AsrMovRT3Encodings::Alt2 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let Rd_post = Rd;
                    let op_1 = Register::decode(Rd_post)?;
                    let Rm_post = Rm;
                    let op_2 = Register::decode(Rm_post)?;
                    let imm2_imm3_post = ((((imm3 << 2) | imm2) as i32 - 1) as u32) % 32 + 1;
                    let op_3 = imm2_imm3_post as u32;

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::ASR_MOV_r_T3, Encoding::Alt2)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .operand(3, op_3)?
                        .build();
                    
                    return Ok(instr);
                }
                AsrMovRT3Encodings::Alt1 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let Rd_post = Rd;
                    let op_1 = Register::decode(Rd_post)?;
                    let Rm_post = Rm;
                    let op_2 = Register::decode(Rm_post)?;
                    let imm2_imm3_post = ((((imm3 << 2) | imm2) as i32 - 1) as u32) % 32 + 1;
                    let op_3 = imm2_imm3_post as u32;

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::ASR_MOV_r_T3, Encoding::Alt1)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .operand(3, op_3)?
                        .build();
                    
                    return Ok(instr);
                }
            }
        }
        
        if (decoder.it_block.is_none()) && (Rd_post < 8) && (Rm_post < 8) {
            // Operand values are computed from the base fields.
            let op_0 = MnemonicCondition::Al;
            let Rd_post = Rd;
            let op_1 = Register::decode(Rd_post)?;
            let Rm_post = Rm;
            let op_2 = Register::decode(Rm_post)?;
            let imm2_imm3_post = ((((imm3 << 2) | imm2) as i32 - 1) as u32) % 32 + 1;
            let op_3 = imm2_imm3_post as u32;

            // The instruction is then created from the operands.
            let mut instr = Instruction::builder_multi(Code::ASR_MOV_r_T3, Encoding::Alt2)
                .operand(0, op_0)?
                .operand(1, op_1)?
                .operand(2, op_2)?
                .operand(3, op_3)?
                .build();
            
            return Ok(instr);
        }
        
        
        // Operand values are computed from the base fields.
        let op_0 = MnemonicCondition::Al;
        let Rd_post = Rd;
        let op_1 = Register::decode(Rd_post)?;
        let Rm_post = Rm;
        let op_2 = Register::decode(Rm_post)?;
        let imm2_imm3_post = ((((imm3 << 2) | imm2) as i32 - 1) as u32) % 32 + 1;
        let op_3 = imm2_imm3_post as u32;
        // The instruction is then created from the operands.
        let mut instr = Instruction::builder_multi(Code::ASR_MOV_r_T3, Encoding::Alt1)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .build();
        
        return Ok(instr);
        
        unreachable!()
    }

    /// Encodes the instruction into `buf`.
    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        match instr.encoding {
            Encoding::Alt2 => {
                // Retrieve all operand values.
                let Rd_pre = instr.op1().as_register()?.encode();
                let Rm_pre = instr.op2().as_register()?.encode();
                let imm2_imm3_pre = instr.op3().as_unsigned_immediate()? as u32;

                // Compute all instruction fields from the operand values.
                let Rd = (Rd_pre & 15);
                let Rm = (Rm_pre & 15);
                let imm2_imm3_pre = (imm2_imm3_pre) % 32;
                let imm2 = (imm2_imm3_pre & 3);
                let imm3 = (imm2_imm3_pre >> 2) & 7;

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11101010010011110000000000100000;
                instr |= (Rd & 15) << 8;
                instr |= (Rm & 15) << 0;
                instr |= (imm2 & 3) << 6;
                instr |= (imm3 & 7) << 12;

                let instr_1 = (instr & 0xffff) as u16;
                let instr_2 = ((instr >> 16) & 0xffff) as u16;
                buf.extend(instr_2.to_le_bytes());
                buf.extend(instr_1.to_le_bytes());
                return Ok(4);
            }
            Encoding::Alt1 => {
                // Retrieve all operand values.
                let Rd_pre = instr.op1().as_register()?.encode();
                let Rm_pre = instr.op2().as_register()?.encode();
                let imm2_imm3_pre = instr.op3().as_unsigned_immediate()? as u32;

                // Compute all instruction fields from the operand values.
                let Rd = (Rd_pre & 15);
                let Rm = (Rm_pre & 15);
                let imm2_imm3_pre = (imm2_imm3_pre) % 32;
                let imm2 = (imm2_imm3_pre & 3);
                let imm3 = (imm2_imm3_pre >> 2) & 7;

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11101010010011110000000000100000;
                instr |= (Rd & 15) << 8;
                instr |= (Rm & 15) << 0;
                instr |= (imm2 & 3) << 6;
                instr |= (imm3 & 7) << 12;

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
                Self::encode(instr, buf)
            }
            Encoding::Alt1 => {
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
                
                if let Operand::Register(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt1 => {
                
                if let Operand::Register(r) = op {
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
                
                if let Operand::Register(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt1 => {
                
                if let Operand::Register(r) = op {
                    return Ok(())
                }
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
                if let Operand::SignedImmediate(i) = op {
                    if *i < 1 || *i > 32 {
                        todo!()
                    }
                    return Ok(())
                }
                if let Operand::UnsignedImmediate(i) = op {
                    if !(1..=32).contains(i) {
                        todo!()
                    }
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt1 => {
                if let Operand::SignedImmediate(i) = op {
                    if *i < 1 || *i > 32 {
                        todo!()
                    }
                    return Ok(())
                }
                if let Operand::UnsignedImmediate(i) = op {
                    if !(1..=32).contains(i) {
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
                fmt.format_mnemonic(output, &config.global, &config.instructions.asr_mov_r_t3, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, FormatterQualifier::Wide, true, true)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, FormatterTextKind::Space)?;
                if !instr.op1().is_none() {
    fmt.format_operand(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, 1)?;
    fmt.format_punctuation(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, FormatterTextKind::Comma)?;
};
                fmt.format_operand(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, 2)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, FormatterTextKind::Comma)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, FormatterTextKind::NumSign)?;
                fmt.format_operand(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, 3)?;
                return Ok(());
            }
            Encoding::Alt1 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.asr_mov_r_t3, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, FormatterQualifier::Wide, true, false)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, FormatterTextKind::Space)?;
                if !instr.op1().is_none() {
    fmt.format_operand(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, 1)?;
    fmt.format_punctuation(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, FormatterTextKind::Comma)?;
};
                fmt.format_operand(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, 2)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, FormatterTextKind::Comma)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, FormatterTextKind::NumSign)?;
                fmt.format_operand(output, &config.global, &config.instructions.asr_mov_r_t3, &instr, 3)?;
                return Ok(());
            }
            _ => todo!()
        }
        unreachable!()
    }
}

/// Type that represents alias identifiers for [`AsrMovRT3`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum AsrMovRT3Aliases {
    None,
}

/// Type that represents encoding identifiers for [`AsrMovRT3`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum AsrMovRT3Encodings {
    Alt2,
    Alt1,
}

