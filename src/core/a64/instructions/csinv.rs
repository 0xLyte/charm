//! # CSINV
//!
//! This instruction returns, in the destination register, the value of the first source register if the condition is TRUE, and otherwise returns the bitwise inversion value of the second source register.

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
// Iclass IclassCsinv32Condsel
// ---------------------------------------------------------------------------

/// Type that represents the IclassCsinv32Condsel instruction class.
pub(crate) struct IclassCsinv32Condsel;

impl IclassCsinv32Condsel {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rm = (data >> 16) & 31;
        let Rm_post = Rm;
        let S = (data >> 29) & 1;
        let S_post = S;
        let field_11 = (data >> 11) & 1;
        let field_11_post = field_11;
        let op = (data >> 30) & 1;
        let op_post = op;
        let cond = (data >> 12) & 15;
        let cond_post = cond;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let sf = (data >> 31) & 1;
        let sf_post = sf;
        let field_28 = (data >> 21) & 255;
        let field_28_post = field_28;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        let o2 = (data >> 10) & 1;
        let o2_post = o2;


        if (sf_post == 0) {
            return Csinv32Condsel::decode(data as u32, decoder);
        }

        if (sf_post == 1) {
            return Csinv64Condsel::decode(data as u32, decoder);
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
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="5">Rm</td>
/// <td style="text-align: center" colspan="4">cond</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="5">Rn</td>
/// <td style="text-align: center" colspan="5">Rd</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">op</td>
/// <td style="text-align: center; border: none" colspan="1">S</td>
/// <td style="text-align: center; border: none" colspan="8"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">o2</td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Csinv32Condsel;

impl Csinv32Condsel {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::CSINV
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let Rm = (data >> 16) & 31;
        let Rm_post = Rm;
        let cond = (data >> 12) & 15;
        let cond_post = cond;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        
        /// Checks are performed in case an alias should be used instead of the current encoding.
        match decoder.config.instructions.csinv_32_condsel.aliases {
            // No alias configuration for this instruction, we default to the global one.
            None => match decoder.config.global.aliases {
                // We skip the alias checks and use the base encoding.
                FormatAliasGlobal::Never => {},
                // We go through each alias and their conditions, returning the first
                // one that matches.
                FormatAliasGlobal::Recommended => {
                    if ((Rm_post != 31) && ((Rn_post != 31) && (!(((cond_post == 14) || (cond_post == 15))) && (Rn_post == Rm_post)))) {
                        return super::CinvCsinv32Condsel::decode(data, decoder);
                    }
                    if ((Rm_post == 31) && ((Rn_post == 31) && !(((cond_post == 14) || (cond_post == 15))))) {
                        return super::CsetmCsinv32Condsel::decode(data, decoder);
                    }
                },
                // We always use the alias, regardless of its condition.
                FormatAliasGlobal::Always => {
                    return super::CinvCsinv32Condsel::decode(data, decoder);
                    return super::CsetmCsinv32Condsel::decode(data, decoder);
                }
            }
            Some(pref) => match pref {
                FormatAliasInstruction::Never => {},
                FormatAliasInstruction::Recommended => {
                    if ((Rm_post != 31) && ((Rn_post != 31) && (!(((cond_post == 14) || (cond_post == 15))) && (Rn_post == Rm_post)))) {
                        return super::CinvCsinv32Condsel::decode(data, decoder);
                    }
                    if ((Rm_post == 31) && ((Rn_post == 31) && !(((cond_post == 14) || (cond_post == 15))))) {
                        return super::CsetmCsinv32Condsel::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Preferred(alias) => {
                    match alias {
                        Csinv32CondselAliases::CinvCsinv32Condsel => {
                            if ((Rm_post != 31) && ((Rn_post != 31) && (!(((cond_post == 14) || (cond_post == 15))) && (Rn_post == Rm_post)))) {
                                return super::CinvCsinv32Condsel::decode(data, decoder);
                            }
                        }
                        Csinv32CondselAliases::CsetmCsinv32Condsel => {
                            if ((Rm_post == 31) && ((Rn_post == 31) && !(((cond_post == 14) || (cond_post == 15))))) {
                                return super::CsetmCsinv32Condsel::decode(data, decoder);
                            }
                        }
                    };
                    if ((Rm_post != 31) && ((Rn_post != 31) && (!(((cond_post == 14) || (cond_post == 15))) && (Rn_post == Rm_post)))) {
                        return super::CinvCsinv32Condsel::decode(data, decoder);
                    }
                    if ((Rm_post == 31) && ((Rn_post == 31) && !(((cond_post == 14) || (cond_post == 15))))) {
                        return super::CsetmCsinv32Condsel::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Always(alias) => {
                    match alias {
                        Csinv32CondselAliases::CinvCsinv32Condsel => return super::CinvCsinv32Condsel::decode(data, decoder),
                        Csinv32CondselAliases::CsetmCsinv32Condsel => return super::CsetmCsinv32Condsel::decode(data, decoder),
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
        let op_3 = match cond {
            0 => Condition::Eq,
            1 => Condition::Ne,
            2 => Condition::Cs,
            3 => Condition::Cc,
            4 => Condition::Mi,
            5 => Condition::Pl,
            6 => Condition::Vs,
            7 => Condition::Vc,
            8 => Condition::Hi,
            9 => Condition::Ls,
            10 => Condition::Ge,
            11 => Condition::Lt,
            12 => Condition::Gt,
            13 => Condition::Le,
            14 => Condition::Al,
            15 => Condition::Nv,
            _ => todo!(),
        };

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::CSINV_32_condsel)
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
        let cond_pre = match instr.op3().as_condition()? {
            Condition::Eq => 0,
            Condition::Ne => 1,
            Condition::Cs => 2,
            Condition::Cc => 3,
            Condition::Mi => 4,
            Condition::Pl => 5,
            Condition::Vs => 6,
            Condition::Vc => 7,
            Condition::Hi => 8,
            Condition::Ls => 9,
            Condition::Ge => 10,
            Condition::Lt => 11,
            Condition::Gt => 12,
            Condition::Le => 13,
            Condition::Al => 14,
            Condition::Nv => 15,
            _ => todo!(),
        };

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 31);
        let Rn = (Rn_pre & 31);
        let Rm = (Rm_pre & 31);
        let cond = (cond_pre & 15);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b01011010100000000000000000000000;
        instr |= (Rd & 31) << 0;
        instr |= (Rn & 31) << 5;
        instr |= (Rm & 31) << 16;
        instr |= (cond & 15) << 12;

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
        if let Operand::Condition(c) = op {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.csinv_32_condsel, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.csinv_32_condsel, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.csinv_32_condsel, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.csinv_32_condsel, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.csinv_32_condsel, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.csinv_32_condsel, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.csinv_32_condsel, instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.csinv_32_condsel, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.csinv_32_condsel, instr, 3)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Csinv32Condsel`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Csinv32CondselAliases {
    CinvCsinv32Condsel,
    CsetmCsinv32Condsel,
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
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="5">Rm</td>
/// <td style="text-align: center" colspan="4">cond</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="5">Rn</td>
/// <td style="text-align: center" colspan="5">Rd</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">op</td>
/// <td style="text-align: center; border: none" colspan="1">S</td>
/// <td style="text-align: center; border: none" colspan="8"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">o2</td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Csinv64Condsel;

impl Csinv64Condsel {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::CSINV
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let Rm = (data >> 16) & 31;
        let Rm_post = Rm;
        let cond = (data >> 12) & 15;
        let cond_post = cond;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        
        /// Checks are performed in case an alias should be used instead of the current encoding.
        match decoder.config.instructions.csinv_64_condsel.aliases {
            // No alias configuration for this instruction, we default to the global one.
            None => match decoder.config.global.aliases {
                // We skip the alias checks and use the base encoding.
                FormatAliasGlobal::Never => {},
                // We go through each alias and their conditions, returning the first
                // one that matches.
                FormatAliasGlobal::Recommended => {
                    if ((Rm_post != 31) && ((Rn_post != 31) && (!(((cond_post == 14) || (cond_post == 15))) && (Rn_post == Rm_post)))) {
                        return super::CinvCsinv64Condsel::decode(data, decoder);
                    }
                    if ((Rm_post == 31) && ((Rn_post == 31) && !(((cond_post == 14) || (cond_post == 15))))) {
                        return super::CsetmCsinv64Condsel::decode(data, decoder);
                    }
                },
                // We always use the alias, regardless of its condition.
                FormatAliasGlobal::Always => {
                    return super::CinvCsinv64Condsel::decode(data, decoder);
                    return super::CsetmCsinv64Condsel::decode(data, decoder);
                }
            }
            Some(pref) => match pref {
                FormatAliasInstruction::Never => {},
                FormatAliasInstruction::Recommended => {
                    if ((Rm_post != 31) && ((Rn_post != 31) && (!(((cond_post == 14) || (cond_post == 15))) && (Rn_post == Rm_post)))) {
                        return super::CinvCsinv64Condsel::decode(data, decoder);
                    }
                    if ((Rm_post == 31) && ((Rn_post == 31) && !(((cond_post == 14) || (cond_post == 15))))) {
                        return super::CsetmCsinv64Condsel::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Preferred(alias) => {
                    match alias {
                        Csinv64CondselAliases::CinvCsinv64Condsel => {
                            if ((Rm_post != 31) && ((Rn_post != 31) && (!(((cond_post == 14) || (cond_post == 15))) && (Rn_post == Rm_post)))) {
                                return super::CinvCsinv64Condsel::decode(data, decoder);
                            }
                        }
                        Csinv64CondselAliases::CsetmCsinv64Condsel => {
                            if ((Rm_post == 31) && ((Rn_post == 31) && !(((cond_post == 14) || (cond_post == 15))))) {
                                return super::CsetmCsinv64Condsel::decode(data, decoder);
                            }
                        }
                    };
                    if ((Rm_post != 31) && ((Rn_post != 31) && (!(((cond_post == 14) || (cond_post == 15))) && (Rn_post == Rm_post)))) {
                        return super::CinvCsinv64Condsel::decode(data, decoder);
                    }
                    if ((Rm_post == 31) && ((Rn_post == 31) && !(((cond_post == 14) || (cond_post == 15))))) {
                        return super::CsetmCsinv64Condsel::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Always(alias) => {
                    match alias {
                        Csinv64CondselAliases::CinvCsinv64Condsel => return super::CinvCsinv64Condsel::decode(data, decoder),
                        Csinv64CondselAliases::CsetmCsinv64Condsel => return super::CsetmCsinv64Condsel::decode(data, decoder),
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
        let op_3 = match cond {
            0 => Condition::Eq,
            1 => Condition::Ne,
            2 => Condition::Cs,
            3 => Condition::Cc,
            4 => Condition::Mi,
            5 => Condition::Pl,
            6 => Condition::Vs,
            7 => Condition::Vc,
            8 => Condition::Hi,
            9 => Condition::Ls,
            10 => Condition::Ge,
            11 => Condition::Lt,
            12 => Condition::Gt,
            13 => Condition::Le,
            14 => Condition::Al,
            15 => Condition::Nv,
            _ => todo!(),
        };

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::CSINV_64_condsel)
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
        let cond_pre = match instr.op3().as_condition()? {
            Condition::Eq => 0,
            Condition::Ne => 1,
            Condition::Cs => 2,
            Condition::Cc => 3,
            Condition::Mi => 4,
            Condition::Pl => 5,
            Condition::Vs => 6,
            Condition::Vc => 7,
            Condition::Hi => 8,
            Condition::Ls => 9,
            Condition::Ge => 10,
            Condition::Lt => 11,
            Condition::Gt => 12,
            Condition::Le => 13,
            Condition::Al => 14,
            Condition::Nv => 15,
            _ => todo!(),
        };

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 31);
        let Rn = (Rn_pre & 31);
        let Rm = (Rm_pre & 31);
        let cond = (cond_pre & 15);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b11011010100000000000000000000000;
        instr |= (Rd & 31) << 0;
        instr |= (Rn & 31) << 5;
        instr |= (Rm & 31) << 16;
        instr |= (cond & 15) << 12;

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
        if let Operand::Condition(c) = op {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.csinv_64_condsel, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.csinv_64_condsel, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.csinv_64_condsel, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.csinv_64_condsel, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.csinv_64_condsel, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.csinv_64_condsel, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.csinv_64_condsel, instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.csinv_64_condsel, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.csinv_64_condsel, instr, 3)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Csinv64Condsel`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Csinv64CondselAliases {
    CinvCsinv64Condsel,
    CsetmCsinv64Condsel,
}

