//! # STNP
//!
//! This instruction calculates an address from a base register value and an immediate offset, and stores two 32-bit words or two 64-bit doublewords to the calculated address, from two registers. For information about addressing modes, see *Load/Store addressing modes* . For information about non-temporal pair instructions, see *Load/Store non-temporal pair* .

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
// Iclass IclassStnp32LdstnapairOffs
// ---------------------------------------------------------------------------

/// Type that represents the IclassStnp32LdstnapairOffs instruction class.
pub(crate) struct IclassStnp32LdstnapairOffs;

impl IclassStnp32LdstnapairOffs {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rt2 = (data >> 10) & 31;
        let Rt2_post = Rt2;
        let Rt = (data >> 0) & 31;
        let Rt_post = Rt;
        let imm7 = (data >> 15) & 127;
        let imm7_post = imm7;
        let VR = (data >> 26) & 1;
        let VR_post = VR;
        let field_25 = (data >> 23) & 7;
        let field_25_post = field_25;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let opc = (data >> 30) & 3;
        let opc_post = opc;
        let L = (data >> 22) & 1;
        let L_post = L;
        let field_29 = (data >> 27) & 7;
        let field_29_post = field_29;


        if (opc_post == 0) {
            return Stnp32LdstnapairOffs::decode(data as u32, decoder);
        }

        if (opc_post == 2) {
            return Stnp64LdstnapairOffs::decode(data as u32, decoder);
        }

        unreachable!()
    }
}

/// None-bit encoding.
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
///          <td style="text-align: center; border-right: none" colspan="1">x</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="7">imm7</td>
/// <td style="text-align: center" colspan="5">Rt2</td>
/// <td style="text-align: center" colspan="5">Rn</td>
/// <td style="text-align: center" colspan="5">Rt</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="2">opc</td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="1">VR</td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="1">L</td>
/// <td style="text-align: center; border: none" colspan="7"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Stnp32LdstnapairOffs;

impl Stnp32LdstnapairOffs {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::STNP
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let imm7 = (data >> 15) & 127;
        let imm7_post = imm7;
        let Rt2 = (data >> 10) & 31;
        let Rt2_post = Rt2;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let Rt = (data >> 0) & 31;
        let Rt_post = Rt;
        

        // Operand values are computed from the base fields.
        let Rt_post = Rt;
        let op_0 = Register::aarch32(Rt_post, false)?;
        let Rt2_post = Rt2;
        let op_1 = Register::aarch32(Rt2_post, false)?;
        let Rn_post = Rn;
        let op_2 = Register::aarch64(Rn_post, true)?;
        let imm7_post = ((((imm7) as i32) * 4) << 23) >> 23;
        let op_3 = imm7_post as i32;

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::STNP_32_ldstnapair_offs)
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
        let Rt_pre = instr.op0().as_register()?.encode();
        let Rt2_pre = instr.op1().as_register()?.encode();
        let Rn_pre = instr.op2().as_register()?.encode();
        let imm7_pre = instr.op3().as_signed_immediate()? as u32;

        // Compute all instruction fields from the operand values.
        let Rt = (Rt_pre & 31);
        let Rt2 = (Rt2_pre & 31);
        let Rn = (Rn_pre & 31);
        let imm7_pre = ((imm7_pre) / 4) as u32;
        let imm7 = (imm7_pre & 127);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b00101000000000000000000000000000;
        instr |= (Rt & 31) << 0;
        instr |= (Rt2 & 31) << 10;
        instr |= (Rn & 31) << 5;
        instr |= (imm7 & 127) << 15;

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
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::SignedImmediate(i) = op {
            if !(-256..=252).contains(i) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.stnp_32_ldstnapair_offs, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stnp_32_ldstnapair_offs, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.stnp_32_ldstnapair_offs, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stnp_32_ldstnapair_offs, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.stnp_32_ldstnapair_offs, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stnp_32_ldstnapair_offs, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stnp_32_ldstnapair_offs, instr, FormatterTextKind::BracketLeft)?;
        fmt.format_operand(output, &config.global, &config.instructions.stnp_32_ldstnapair_offs, instr, 2)?;
        if instr.op3().as_unsigned_immediate()? != 0 {
            fmt.format_punctuation(output, &config.global, &config.instructions.stnp_32_ldstnapair_offs, instr, FormatterTextKind::Comma)?;
            fmt.format_punctuation(output, &config.global, &config.instructions.stnp_32_ldstnapair_offs, instr, FormatterTextKind::NumSign)?;
            fmt.format_operand(output, &config.global, &config.instructions.stnp_32_ldstnapair_offs, instr, 3)?;
        };
        fmt.format_punctuation(output, &config.global, &config.instructions.stnp_32_ldstnapair_offs, instr, FormatterTextKind::BracketRight)?;;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Stnp32LdstnapairOffs`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Stnp32LdstnapairOffsAliases {
    None,
}

/// None-bit encoding.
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
///          <td style="text-align: center; border-right: none" colspan="1">x</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="7">imm7</td>
/// <td style="text-align: center" colspan="5">Rt2</td>
/// <td style="text-align: center" colspan="5">Rn</td>
/// <td style="text-align: center" colspan="5">Rt</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="2">opc</td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="1">VR</td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="1">L</td>
/// <td style="text-align: center; border: none" colspan="7"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Stnp64LdstnapairOffs;

impl Stnp64LdstnapairOffs {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::STNP
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let imm7 = (data >> 15) & 127;
        let imm7_post = imm7;
        let Rt2 = (data >> 10) & 31;
        let Rt2_post = Rt2;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let Rt = (data >> 0) & 31;
        let Rt_post = Rt;
        

        // Operand values are computed from the base fields.
        let Rt_post = Rt;
        let op_0 = Register::aarch64(Rt_post, false)?;
        let Rt2_post = Rt2;
        let op_1 = Register::aarch64(Rt2_post, false)?;
        let Rn_post = Rn;
        let op_2 = Register::aarch64(Rn_post, true)?;
        let imm7_post = ((((imm7) as i32) * 8) << 22) >> 22;
        let op_3 = imm7_post as i32;

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::STNP_64_ldstnapair_offs)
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
        let Rt_pre = instr.op0().as_register()?.encode();
        let Rt2_pre = instr.op1().as_register()?.encode();
        let Rn_pre = instr.op2().as_register()?.encode();
        let imm7_pre = instr.op3().as_signed_immediate()? as u32;

        // Compute all instruction fields from the operand values.
        let Rt = (Rt_pre & 31);
        let Rt2 = (Rt2_pre & 31);
        let Rn = (Rn_pre & 31);
        let imm7_pre = ((imm7_pre) / 8) as u32;
        let imm7 = (imm7_pre & 127);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b10101000000000000000000000000000;
        instr |= (Rt & 31) << 0;
        instr |= (Rt2 & 31) << 10;
        instr |= (Rn & 31) << 5;
        instr |= (imm7 & 127) << 15;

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
            
            if *r == Register::XZR {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::SignedImmediate(i) = op {
            if !(-512..=504).contains(i) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.stnp_64_ldstnapair_offs, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stnp_64_ldstnapair_offs, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.stnp_64_ldstnapair_offs, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stnp_64_ldstnapair_offs, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.stnp_64_ldstnapair_offs, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stnp_64_ldstnapair_offs, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stnp_64_ldstnapair_offs, instr, FormatterTextKind::BracketLeft)?;
        fmt.format_operand(output, &config.global, &config.instructions.stnp_64_ldstnapair_offs, instr, 2)?;
        if instr.op3().as_unsigned_immediate()? != 0 {
            fmt.format_punctuation(output, &config.global, &config.instructions.stnp_64_ldstnapair_offs, instr, FormatterTextKind::Comma)?;
            fmt.format_punctuation(output, &config.global, &config.instructions.stnp_64_ldstnapair_offs, instr, FormatterTextKind::NumSign)?;
            fmt.format_operand(output, &config.global, &config.instructions.stnp_64_ldstnapair_offs, instr, 3)?;
        };
        fmt.format_punctuation(output, &config.global, &config.instructions.stnp_64_ldstnapair_offs, instr, FormatterTextKind::BracketRight)?;;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Stnp64LdstnapairOffs`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Stnp64LdstnapairOffsAliases {
    None,
}

