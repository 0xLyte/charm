//! # SUBS (shifted register)
//!
//! This instruction subtracts an optionally-shifted register value from a register value, and writes the result to the destination register. It updates the condition flags based on the result.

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
// Iclass IclassSubs32AddsubShift
// ---------------------------------------------------------------------------

/// Type that represents the IclassSubs32AddsubShift instruction class.
pub(crate) struct IclassSubs32AddsubShift;

impl IclassSubs32AddsubShift {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rm = (data >> 16) & 31;
        let Rm_post = Rm;
        let S = (data >> 29) & 1;
        let S_post = S;
        let shift = (data >> 22) & 3;
        let shift_post = shift;
        let op = (data >> 30) & 1;
        let op_post = op;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let field_21 = (data >> 21) & 1;
        let field_21_post = field_21;
        let imm6 = (data >> 10) & 63;
        let imm6_post = imm6;
        let sf = (data >> 31) & 1;
        let sf_post = sf;
        let field_28 = (data >> 24) & 31;
        let field_28_post = field_28;


        if (sf_post == 0) {
            return Subs32AddsubShift::decode(data as u32, decoder);
        }

        if (sf_post == 1) {
            return Subs64AddsubShift::decode(data as u32, decoder);
        }

        unreachable!()
    }
}

/// 32-bit encoding.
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
/// <td style="text-align: center" colspan="1">sf</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="2">shift</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="5">Rm</td>
/// <td style="text-align: center" colspan="6">imm6</td>
/// <td style="text-align: center" colspan="5">Rn</td>
/// <td style="text-align: center" colspan="5">Rd</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">op</td>
/// <td style="text-align: center; border: none" colspan="1">S</td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="6"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Subs32AddsubShift;

impl Subs32AddsubShift {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::SUBS
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let shift = (data >> 22) & 3;
        let shift_post = shift;
        let Rm = (data >> 16) & 31;
        let Rm_post = Rm;
        let imm6 = (data >> 10) & 63;
        let imm6_post = imm6;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        
        /// Checks are performed in case an alias should be used instead of the current encoding.
        match decoder.config.instructions.subs_32_addsub_shift.aliases {
            // No alias configuration for this instruction, we default to the global one.
            None => match decoder.config.global.aliases {
                // We skip the alias checks and use the base encoding.
                FormatAliasGlobal::Never => {},
                // We go through each alias and their conditions, returning the first
                // one that matches.
                FormatAliasGlobal::Recommended => {
                    if (Rd_post == 31) {
                        return super::CmpSubs32AddsubShift::decode(data, decoder);
                    }
                    if ((Rn_post == 31) && (Rd_post != 31)) {
                        return super::NegsSubs32AddsubShift::decode(data, decoder);
                    }
                },
                // We always use the alias, regardless of its condition.
                FormatAliasGlobal::Always => {
                    return super::CmpSubs32AddsubShift::decode(data, decoder);
                    return super::NegsSubs32AddsubShift::decode(data, decoder);
                }
            }
            Some(pref) => match pref {
                FormatAliasInstruction::Never => {},
                FormatAliasInstruction::Recommended => {
                    if (Rd_post == 31) {
                        return super::CmpSubs32AddsubShift::decode(data, decoder);
                    }
                    if ((Rn_post == 31) && (Rd_post != 31)) {
                        return super::NegsSubs32AddsubShift::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Preferred(alias) => {
                    match alias {
                        Subs32AddsubShiftAliases::CmpSubs32AddsubShift => {
                            if (Rd_post == 31) {
                                return super::CmpSubs32AddsubShift::decode(data, decoder);
                            }
                        }
                        Subs32AddsubShiftAliases::NegsSubs32AddsubShift => {
                            if ((Rn_post == 31) && (Rd_post != 31)) {
                                return super::NegsSubs32AddsubShift::decode(data, decoder);
                            }
                        }
                    };
                    if (Rd_post == 31) {
                        return super::CmpSubs32AddsubShift::decode(data, decoder);
                    }
                    if ((Rn_post == 31) && (Rd_post != 31)) {
                        return super::NegsSubs32AddsubShift::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Always(alias) => {
                    match alias {
                        Subs32AddsubShiftAliases::CmpSubs32AddsubShift => return super::CmpSubs32AddsubShift::decode(data, decoder),
                        Subs32AddsubShiftAliases::NegsSubs32AddsubShift => return super::NegsSubs32AddsubShift::decode(data, decoder),
                    }
                },
            }
        }

        // Operand values are computed from the base fields.
        let Rd_post = Rd;
        let op_0 = Register::aarch32(Rd_post, false)?;
        let Rn_post = Rn;
        let op_1 = Register::aarch32(Rn_post, false)?;
        let Rm_post = Rm;
        let op_2 = Register::aarch32(Rm_post, false)?;
        let imm6_post = imm6;
        let op_3 = match shift {
            0 => Extension::Lsl(imm6_post),
            1 => Extension::Lsr(imm6_post),
            2 => Extension::Asr(imm6_post),
            _ => todo!(),
        };

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::SUBS_32_addsub_shift)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .build();
        
        Ok(instr)
    }

    /// Encodes the instruction into `buf`.
    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let Rd_pre = instr.op0().as_register()?.encode();
        let Rn_pre = instr.op1().as_register()?.encode();
        let Rm_pre = instr.op2().as_register()?.encode();
        let (imm6_pre, shift) = match instr.op3().as_extension()? {
            Extension::Lsl(imm6_pre) => (imm6_pre, 0),
            Extension::Lsr(imm6_pre) => (imm6_pre, 1),
            Extension::Asr(imm6_pre) => (imm6_pre, 2),
            _ => todo!(),
        };

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 31);
        let Rn = (Rn_pre & 31);
        let Rm = (Rm_pre & 31);
        let imm6_pre = imm6_pre;
        let imm6 = (imm6_pre & 63);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b01101011000000000000000000000000;
        instr |= (Rd & 31) << 0;
        instr |= (Rn & 31) << 5;
        instr |= (Rm & 31) << 16;
        instr |= (imm6 & 63) << 10;
        instr |= (imm6 & 63) << 10;
        instr |= (shift & 3) << 22;

        let bytes = instr.to_le_bytes();
        let len = bytes.len();
        buf.extend(bytes);
        Ok(len)
    }

    /// Encode an instruction part of an instruction block into `buf`.
    pub fn encode_block(instr: &mut Instruction, buf: &mut Vec<u8>, labels: &std::collections::HashMap<u64, u64>) -> Result<usize> {
        Self::encode(instr, buf)
    }
    
    /// Verifies that operand #0 is valid.
    pub fn check_op0(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(r) = op {
            if !r.is_aarch32() {
                todo!()
            }
            if *r == Register::WSP {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #1 is valid.
    pub fn check_op1(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(r) = op {
            if !r.is_aarch32() {
                todo!()
            }
            if *r == Register::WSP {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(r) = op {
            if !r.is_aarch32() {
                todo!()
            }
            if *r == Register::WSP {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Extension(s) = op {
            let immediate = s.value();
            if !(0..=31).contains(&immediate) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.subs_32_addsub_shift, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.subs_32_addsub_shift, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.subs_32_addsub_shift, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.subs_32_addsub_shift, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.subs_32_addsub_shift, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.subs_32_addsub_shift, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.subs_32_addsub_shift, instr, 2)?;
        if (!instr.op3().as_extension()?.is_lsl() || instr.op3().as_extension()?.value() != 0) {
    fmt.format_punctuation(output, &config.global, &config.instructions.subs_32_addsub_shift, instr, FormatterTextKind::Comma)?;
    fmt.format_operand(output, &config.global, &config.instructions.subs_32_addsub_shift, instr, 3)?;
};
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Subs32AddsubShift`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Subs32AddsubShiftAliases {
    CmpSubs32AddsubShift,
    NegsSubs32AddsubShift,
}

/// 64-bit encoding.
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
/// <td style="text-align: center" colspan="1">sf</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="2">shift</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="5">Rm</td>
/// <td style="text-align: center" colspan="6">imm6</td>
/// <td style="text-align: center" colspan="5">Rn</td>
/// <td style="text-align: center" colspan="5">Rd</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">op</td>
/// <td style="text-align: center; border: none" colspan="1">S</td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="6"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Subs64AddsubShift;

impl Subs64AddsubShift {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::SUBS
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let shift = (data >> 22) & 3;
        let shift_post = shift;
        let Rm = (data >> 16) & 31;
        let Rm_post = Rm;
        let imm6 = (data >> 10) & 63;
        let imm6_post = imm6;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        
        /// Checks are performed in case an alias should be used instead of the current encoding.
        match decoder.config.instructions.subs_64_addsub_shift.aliases {
            // No alias configuration for this instruction, we default to the global one.
            None => match decoder.config.global.aliases {
                // We skip the alias checks and use the base encoding.
                FormatAliasGlobal::Never => {},
                // We go through each alias and their conditions, returning the first
                // one that matches.
                FormatAliasGlobal::Recommended => {
                    if (Rd_post == 31) {
                        return super::CmpSubs64AddsubShift::decode(data, decoder);
                    }
                    if ((Rn_post == 31) && (Rd_post != 31)) {
                        return super::NegsSubs64AddsubShift::decode(data, decoder);
                    }
                },
                // We always use the alias, regardless of its condition.
                FormatAliasGlobal::Always => {
                    return super::CmpSubs64AddsubShift::decode(data, decoder);
                    return super::NegsSubs64AddsubShift::decode(data, decoder);
                }
            }
            Some(pref) => match pref {
                FormatAliasInstruction::Never => {},
                FormatAliasInstruction::Recommended => {
                    if (Rd_post == 31) {
                        return super::CmpSubs64AddsubShift::decode(data, decoder);
                    }
                    if ((Rn_post == 31) && (Rd_post != 31)) {
                        return super::NegsSubs64AddsubShift::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Preferred(alias) => {
                    match alias {
                        Subs64AddsubShiftAliases::CmpSubs64AddsubShift => {
                            if (Rd_post == 31) {
                                return super::CmpSubs64AddsubShift::decode(data, decoder);
                            }
                        }
                        Subs64AddsubShiftAliases::NegsSubs64AddsubShift => {
                            if ((Rn_post == 31) && (Rd_post != 31)) {
                                return super::NegsSubs64AddsubShift::decode(data, decoder);
                            }
                        }
                    };
                    if (Rd_post == 31) {
                        return super::CmpSubs64AddsubShift::decode(data, decoder);
                    }
                    if ((Rn_post == 31) && (Rd_post != 31)) {
                        return super::NegsSubs64AddsubShift::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Always(alias) => {
                    match alias {
                        Subs64AddsubShiftAliases::CmpSubs64AddsubShift => return super::CmpSubs64AddsubShift::decode(data, decoder),
                        Subs64AddsubShiftAliases::NegsSubs64AddsubShift => return super::NegsSubs64AddsubShift::decode(data, decoder),
                    }
                },
            }
        }

        // Operand values are computed from the base fields.
        let Rd_post = Rd;
        let op_0 = Register::aarch64(Rd_post, false)?;
        let Rn_post = Rn;
        let op_1 = Register::aarch64(Rn_post, false)?;
        let Rm_post = Rm;
        let op_2 = Register::aarch64(Rm_post, false)?;
        let imm6_post = imm6;
        let op_3 = match shift {
            0 => Extension::Lsl(imm6_post),
            1 => Extension::Lsr(imm6_post),
            2 => Extension::Asr(imm6_post),
            _ => todo!(),
        };

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::SUBS_64_addsub_shift)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .build();
        
        Ok(instr)
    }

    /// Encodes the instruction into `buf`.
    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let Rd_pre = instr.op0().as_register()?.encode();
        let Rn_pre = instr.op1().as_register()?.encode();
        let Rm_pre = instr.op2().as_register()?.encode();
        let (imm6_pre, shift) = match instr.op3().as_extension()? {
            Extension::Lsl(imm6_pre) => (imm6_pre, 0),
            Extension::Lsr(imm6_pre) => (imm6_pre, 1),
            Extension::Asr(imm6_pre) => (imm6_pre, 2),
            _ => todo!(),
        };

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 31);
        let Rn = (Rn_pre & 31);
        let Rm = (Rm_pre & 31);
        let imm6_pre = imm6_pre;
        let imm6 = (imm6_pre & 63);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b11101011000000000000000000000000;
        instr |= (Rd & 31) << 0;
        instr |= (Rn & 31) << 5;
        instr |= (Rm & 31) << 16;
        instr |= (imm6 & 63) << 10;
        instr |= (imm6 & 63) << 10;
        instr |= (shift & 3) << 22;

        let bytes = instr.to_le_bytes();
        let len = bytes.len();
        buf.extend(bytes);
        Ok(len)
    }

    /// Encode an instruction part of an instruction block into `buf`.
    pub fn encode_block(instr: &mut Instruction, buf: &mut Vec<u8>, labels: &std::collections::HashMap<u64, u64>) -> Result<usize> {
        Self::encode(instr, buf)
    }
    
    /// Verifies that operand #0 is valid.
    pub fn check_op0(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(r) = op {
            if !r.is_aarch64() {
                todo!()
            }
            
            if *r == Register::SP {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #1 is valid.
    pub fn check_op1(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(r) = op {
            if !r.is_aarch64() {
                todo!()
            }
            
            if *r == Register::SP {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(r) = op {
            if !r.is_aarch64() {
                todo!()
            }
            
            if *r == Register::SP {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Extension(s) = op {
            let immediate = s.value();
            if !(0..=63).contains(&immediate) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.subs_64_addsub_shift, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.subs_64_addsub_shift, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.subs_64_addsub_shift, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.subs_64_addsub_shift, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.subs_64_addsub_shift, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.subs_64_addsub_shift, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.subs_64_addsub_shift, instr, 2)?;
        if (!instr.op3().as_extension()?.is_lsl() || instr.op3().as_extension()?.value() != 0) {
    fmt.format_punctuation(output, &config.global, &config.instructions.subs_64_addsub_shift, instr, FormatterTextKind::Comma)?;
    fmt.format_operand(output, &config.global, &config.instructions.subs_64_addsub_shift, instr, 3)?;
};
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Subs64AddsubShift`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Subs64AddsubShiftAliases {
    CmpSubs64AddsubShift,
    NegsSubs64AddsubShift,
}

