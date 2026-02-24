//! # ORR (immediate)
//!
//! This instruction performs a bitwise (inclusive) OR between a register value and an immediate value, and writes the result to the destination register.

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
// Iclass IclassOrr32LogImm
// ---------------------------------------------------------------------------

/// Type that represents the IclassOrr32LogImm instruction class.
pub(crate) struct IclassOrr32LogImm;

impl IclassOrr32LogImm {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let immr = (data >> 16) & 63;
        let immr_post = immr;
        let N = (data >> 22) & 1;
        let N_post = N;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let opc = (data >> 29) & 3;
        let opc_post = opc;
        let field_28 = (data >> 23) & 63;
        let field_28_post = field_28;
        let sf = (data >> 31) & 1;
        let sf_post = sf;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        let imms = (data >> 10) & 63;
        let imms_post = imms;


        if ((sf_post == 0) && (N_post == 0)) {
            return Orr32LogImm::decode(data as u32, decoder);
        }

        if (sf_post == 1) {
            return Orr64LogImm::decode(data as u32, decoder);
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
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="1">N</td>
/// <td style="text-align: center" colspan="6">immr</td>
/// <td style="text-align: center" colspan="6">imms</td>
/// <td style="text-align: center" colspan="5">Rn</td>
/// <td style="text-align: center" colspan="5">Rd</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2">opc</td>
/// <td style="text-align: center; border: none" colspan="6"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="6"></td>
/// <td style="text-align: center; border: none" colspan="6"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Orr32LogImm;

impl Orr32LogImm {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::ORR
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let sf = (data >> 31) & 1;
        let sf_post = sf;
        let N = (data >> 22) & 1;
        let N_post = N;
        let immr = (data >> 16) & 63;
        let immr_post = immr;
        let imms = (data >> 10) & 63;
        let imms_post = imms;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        
        /// Checks are performed in case an alias should be used instead of the current encoding.
        match decoder.config.instructions.orr_32_log_imm.aliases {
            // No alias configuration for this instruction, we default to the global one.
            None => match decoder.config.global.aliases {
                // We skip the alias checks and use the base encoding.
                FormatAliasGlobal::Never => {},
                // We go through each alias and their conditions, returning the first
                // one that matches.
                FormatAliasGlobal::Recommended => {
                    if ((Rn_post == 31) && !(move_wide_preferred(sf_post, N_post, imms_post, immr_post))) {
                        return super::MovOrr32LogImm::decode(data, decoder);
                    }
                },
                // We always use the alias, regardless of its condition.
                FormatAliasGlobal::Always => {
                    return super::MovOrr32LogImm::decode(data, decoder);
                }
            }
            Some(pref) => match pref {
                FormatAliasInstruction::Never => {},
                FormatAliasInstruction::Recommended => {
                    if ((Rn_post == 31) && !(move_wide_preferred(sf_post, N_post, imms_post, immr_post))) {
                        return super::MovOrr32LogImm::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Preferred(alias) => {
                    match alias {
                        Orr32LogImmAliases::MovOrr32LogImm => {
                            if ((Rn_post == 31) && !(move_wide_preferred(sf_post, N_post, imms_post, immr_post))) {
                                return super::MovOrr32LogImm::decode(data, decoder);
                            }
                        }
                    };
                    if ((Rn_post == 31) && !(move_wide_preferred(sf_post, N_post, imms_post, immr_post))) {
                        return super::MovOrr32LogImm::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Always(alias) => {
                    match alias {
                        Orr32LogImmAliases::MovOrr32LogImm => return super::MovOrr32LogImm::decode(data, decoder),
                    }
                },
            }
        }

        // Operand values are computed from the base fields.
        let Rd_post = Rd;
        let op_0 = Register::aarch32(Rd_post, true)?;
        let Rn_post = Rn;
        let op_1 = Register::aarch32(Rn_post, false)?;
        let op_2 = Operand::Bitmask(0 as u8, imms as u8, immr as u8, true);

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::ORR_32_log_imm)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .build();
        
        Ok(instr)
    }

    /// Encodes the instruction into `buf`.
    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let Rd_pre = instr.op0().as_register()?.encode();
        let Rn_pre = instr.op1().as_register()?.encode();
        let (_, imms, immr, _) = instr.op2().as_bitmask()?;

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 31);
        let Rn = (Rn_pre & 31);
        let immr = immr as u32;
        let imms = imms as u32;

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b00110010000000000000000000000000;
        instr |= (Rd & 31) << 0;
        instr |= (Rn & 31) << 5;
        instr |= (immr & 63) << 16;
        instr |= (imms & 63) << 10;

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
            if *r == Register::WZR {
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
        if let Operand::Bitmask(n, imms, immr, _) = op {
            if *n >= 2 || *imms >= 64 || *immr >= 64 {
                todo!()
            }
            return Ok(())
        }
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.orr_32_log_imm, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.orr_32_log_imm, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.orr_32_log_imm, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.orr_32_log_imm, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.orr_32_log_imm, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.orr_32_log_imm, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.orr_32_log_imm, instr, FormatterTextKind::NumSign)?;
        fmt.format_operand(output, &config.global, &config.instructions.orr_32_log_imm, instr, 2)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Orr32LogImm`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Orr32LogImmAliases {
    MovOrr32LogImm,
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
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="1">N</td>
/// <td style="text-align: center" colspan="6">immr</td>
/// <td style="text-align: center" colspan="6">imms</td>
/// <td style="text-align: center" colspan="5">Rn</td>
/// <td style="text-align: center" colspan="5">Rd</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2">opc</td>
/// <td style="text-align: center; border: none" colspan="6"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="6"></td>
/// <td style="text-align: center; border: none" colspan="6"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Orr64LogImm;

impl Orr64LogImm {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::ORR
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let sf = (data >> 31) & 1;
        let sf_post = sf;
        let N = (data >> 22) & 1;
        let N_post = N;
        let immr = (data >> 16) & 63;
        let immr_post = immr;
        let imms = (data >> 10) & 63;
        let imms_post = imms;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        
        /// Checks are performed in case an alias should be used instead of the current encoding.
        match decoder.config.instructions.orr_64_log_imm.aliases {
            // No alias configuration for this instruction, we default to the global one.
            None => match decoder.config.global.aliases {
                // We skip the alias checks and use the base encoding.
                FormatAliasGlobal::Never => {},
                // We go through each alias and their conditions, returning the first
                // one that matches.
                FormatAliasGlobal::Recommended => {
                    if ((Rn_post == 31) && !(move_wide_preferred(sf_post, N_post, imms_post, immr_post))) {
                        return super::MovOrr64LogImm::decode(data, decoder);
                    }
                },
                // We always use the alias, regardless of its condition.
                FormatAliasGlobal::Always => {
                    return super::MovOrr64LogImm::decode(data, decoder);
                }
            }
            Some(pref) => match pref {
                FormatAliasInstruction::Never => {},
                FormatAliasInstruction::Recommended => {
                    if ((Rn_post == 31) && !(move_wide_preferred(sf_post, N_post, imms_post, immr_post))) {
                        return super::MovOrr64LogImm::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Preferred(alias) => {
                    match alias {
                        Orr64LogImmAliases::MovOrr64LogImm => {
                            if ((Rn_post == 31) && !(move_wide_preferred(sf_post, N_post, imms_post, immr_post))) {
                                return super::MovOrr64LogImm::decode(data, decoder);
                            }
                        }
                    };
                    if ((Rn_post == 31) && !(move_wide_preferred(sf_post, N_post, imms_post, immr_post))) {
                        return super::MovOrr64LogImm::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Always(alias) => {
                    match alias {
                        Orr64LogImmAliases::MovOrr64LogImm => return super::MovOrr64LogImm::decode(data, decoder),
                    }
                },
            }
        }

        // Operand values are computed from the base fields.
        let Rd_post = Rd;
        let op_0 = Register::aarch64(Rd_post, true)?;
        let Rn_post = Rn;
        let op_1 = Register::aarch64(Rn_post, false)?;
        let op_2 = Operand::Bitmask(N as u8, imms as u8, immr as u8, false);

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::ORR_64_log_imm)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .build();
        
        Ok(instr)
    }

    /// Encodes the instruction into `buf`.
    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let Rd_pre = instr.op0().as_register()?.encode();
        let Rn_pre = instr.op1().as_register()?.encode();
        let (N, imms, immr, _) = instr.op2().as_bitmask()?;

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 31);
        let Rn = (Rn_pre & 31);
        let N = N as u32;
        let immr = immr as u32;
        let imms = imms as u32;

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b10110010000000000000000000000000;
        instr |= (Rd & 31) << 0;
        instr |= (Rn & 31) << 5;
        instr |= (N & 1) << 22;
        instr |= (immr & 63) << 16;
        instr |= (imms & 63) << 10;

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
            
            if *r == Register::XZR {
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
        if let Operand::Bitmask(n, imms, immr, _) = op {
            if *n >= 2 || *imms >= 64 || *immr >= 64 {
                todo!()
            }
            return Ok(())
        }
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.orr_64_log_imm, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.orr_64_log_imm, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.orr_64_log_imm, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.orr_64_log_imm, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.orr_64_log_imm, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.orr_64_log_imm, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.orr_64_log_imm, instr, FormatterTextKind::NumSign)?;
        fmt.format_operand(output, &config.global, &config.instructions.orr_64_log_imm, instr, 2)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Orr64LogImm`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Orr64LogImmAliases {
    MovOrr64LogImm,
}

