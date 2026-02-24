//! # STGP
//!
//! This instruction stores an Allocation Tag and two 64-bit doublewords to memory, from two registers. The address used for the store is calculated from the base register and an immediate signed offset scaled by the Tag Granule. The Allocation Tag is calculated from the Logical Address Tag in the base register.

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
// Iclass IclassStgp64LdstpairPost
// ---------------------------------------------------------------------------

/// Type that represents the IclassStgp64LdstpairPost instruction class.
pub(crate) struct IclassStgp64LdstpairPost;

impl IclassStgp64LdstpairPost {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rt2 = (data >> 10) & 31;
        let Rt2_post = Rt2;
        let field_27 = (data >> 27) & 1;
        let field_27_post = field_27;
        let Rt = (data >> 0) & 31;
        let Rt_post = Rt;
        let VR = (data >> 26) & 1;
        let VR_post = VR;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let field_25 = (data >> 25) & 1;
        let field_25_post = field_25;
        let field_29 = (data >> 28) & 3;
        let field_29_post = field_29;
        let opc = (data >> 30) & 3;
        let opc_post = opc;
        let field_24 = (data >> 23) & 3;
        let field_24_post = field_24;
        let simm7 = (data >> 15) & 127;
        let simm7_post = simm7;
        let L = (data >> 22) & 1;
        let L_post = L;


        return Stgp64LdstpairPost::decode(data as u32, decoder);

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
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="7">simm7</td>
/// <td style="text-align: center" colspan="5">Rt2</td>
/// <td style="text-align: center" colspan="5">Rn</td>
/// <td style="text-align: center" colspan="5">Rt</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="2">opc</td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">VR</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1">L</td>
/// <td style="text-align: center; border: none" colspan="7"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Stgp64LdstpairPost;

impl Stgp64LdstpairPost {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::STGP
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let simm7 = (data >> 15) & 127;
        let simm7_post = simm7;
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
        let simm7_post = ((((simm7) as i32) * 16) << 21) >> 21;
        let op_3 = simm7_post as i32;

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::STGP_64_ldstpair_post)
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
        let simm7_pre = instr.op3().as_signed_immediate()? as u32;

        // Compute all instruction fields from the operand values.
        let Rt = (Rt_pre & 31);
        let Rt2 = (Rt2_pre & 31);
        let Rn = (Rn_pre & 31);
        let simm7_pre = ((simm7_pre) / 16) as u32;
        let simm7 = (simm7_pre & 127);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b01101000100000000000000000000000;
        instr |= (Rt & 31) << 0;
        instr |= (Rt2 & 31) << 10;
        instr |= (Rn & 31) << 5;
        instr |= (simm7 & 127) << 15;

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
            if !(-1024..=1008).contains(i) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.stgp_64_ldstpair_post, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_post, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.stgp_64_ldstpair_post, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_post, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.stgp_64_ldstpair_post, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_post, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_post, instr, FormatterTextKind::BracketLeft)?;
        fmt.format_operand(output, &config.global, &config.instructions.stgp_64_ldstpair_post, instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_post, instr, FormatterTextKind::BracketRight)?;;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_post, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_post, instr, FormatterTextKind::NumSign)?;
        fmt.format_operand(output, &config.global, &config.instructions.stgp_64_ldstpair_post, instr, 3)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Stgp64LdstpairPost`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Stgp64LdstpairPostAliases {
    None,
}

// ---------------------------------------------------------------------------
// Iclass IclassStgp64LdstpairPre
// ---------------------------------------------------------------------------

/// Type that represents the IclassStgp64LdstpairPre instruction class.
pub(crate) struct IclassStgp64LdstpairPre;

impl IclassStgp64LdstpairPre {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rt2 = (data >> 10) & 31;
        let Rt2_post = Rt2;
        let field_27 = (data >> 27) & 1;
        let field_27_post = field_27;
        let Rt = (data >> 0) & 31;
        let Rt_post = Rt;
        let VR = (data >> 26) & 1;
        let VR_post = VR;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let field_25 = (data >> 25) & 1;
        let field_25_post = field_25;
        let field_29 = (data >> 28) & 3;
        let field_29_post = field_29;
        let opc = (data >> 30) & 3;
        let opc_post = opc;
        let field_24 = (data >> 23) & 3;
        let field_24_post = field_24;
        let simm7 = (data >> 15) & 127;
        let simm7_post = simm7;
        let L = (data >> 22) & 1;
        let L_post = L;


        return Stgp64LdstpairPre::decode(data as u32, decoder);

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
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="7">simm7</td>
/// <td style="text-align: center" colspan="5">Rt2</td>
/// <td style="text-align: center" colspan="5">Rn</td>
/// <td style="text-align: center" colspan="5">Rt</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="2">opc</td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">VR</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1">L</td>
/// <td style="text-align: center; border: none" colspan="7"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Stgp64LdstpairPre;

impl Stgp64LdstpairPre {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::STGP
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let simm7 = (data >> 15) & 127;
        let simm7_post = simm7;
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
        let simm7_post = ((((simm7) as i32) * 16) << 21) >> 21;
        let op_3 = simm7_post as i32;

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::STGP_64_ldstpair_pre)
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
        let simm7_pre = instr.op3().as_signed_immediate()? as u32;

        // Compute all instruction fields from the operand values.
        let Rt = (Rt_pre & 31);
        let Rt2 = (Rt2_pre & 31);
        let Rn = (Rn_pre & 31);
        let simm7_pre = ((simm7_pre) / 16) as u32;
        let simm7 = (simm7_pre & 127);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b01101001100000000000000000000000;
        instr |= (Rt & 31) << 0;
        instr |= (Rt2 & 31) << 10;
        instr |= (Rn & 31) << 5;
        instr |= (simm7 & 127) << 15;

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
            if !(-1024..=1008).contains(i) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.stgp_64_ldstpair_pre, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_pre, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.stgp_64_ldstpair_pre, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_pre, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.stgp_64_ldstpair_pre, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_pre, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_pre, instr, FormatterTextKind::BracketLeft)?;
        fmt.format_operand(output, &config.global, &config.instructions.stgp_64_ldstpair_pre, instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_pre, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_pre, instr, FormatterTextKind::NumSign)?;
        fmt.format_operand(output, &config.global, &config.instructions.stgp_64_ldstpair_pre, instr, 3)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_pre, instr, FormatterTextKind::BracketRight)?;;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_pre, instr, FormatterTextKind::ExclamationMark)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Stgp64LdstpairPre`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Stgp64LdstpairPreAliases {
    None,
}

// ---------------------------------------------------------------------------
// Iclass IclassStgp64LdstpairOff
// ---------------------------------------------------------------------------

/// Type that represents the IclassStgp64LdstpairOff instruction class.
pub(crate) struct IclassStgp64LdstpairOff;

impl IclassStgp64LdstpairOff {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rt2 = (data >> 10) & 31;
        let Rt2_post = Rt2;
        let field_27 = (data >> 27) & 1;
        let field_27_post = field_27;
        let Rt = (data >> 0) & 31;
        let Rt_post = Rt;
        let VR = (data >> 26) & 1;
        let VR_post = VR;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let field_25 = (data >> 25) & 1;
        let field_25_post = field_25;
        let field_29 = (data >> 28) & 3;
        let field_29_post = field_29;
        let opc = (data >> 30) & 3;
        let opc_post = opc;
        let field_24 = (data >> 23) & 3;
        let field_24_post = field_24;
        let simm7 = (data >> 15) & 127;
        let simm7_post = simm7;
        let L = (data >> 22) & 1;
        let L_post = L;


        return Stgp64LdstpairOff::decode(data as u32, decoder);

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
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="7">simm7</td>
/// <td style="text-align: center" colspan="5">Rt2</td>
/// <td style="text-align: center" colspan="5">Rn</td>
/// <td style="text-align: center" colspan="5">Rt</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="2">opc</td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">VR</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1">L</td>
/// <td style="text-align: center; border: none" colspan="7"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Stgp64LdstpairOff;

impl Stgp64LdstpairOff {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::STGP
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let simm7 = (data >> 15) & 127;
        let simm7_post = simm7;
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
        let simm7_post = ((((simm7) as i32) * 16) << 21) >> 21;
        let op_3 = simm7_post as i32;

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::STGP_64_ldstpair_off)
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
        let simm7_pre = instr.op3().as_signed_immediate()? as u32;

        // Compute all instruction fields from the operand values.
        let Rt = (Rt_pre & 31);
        let Rt2 = (Rt2_pre & 31);
        let Rn = (Rn_pre & 31);
        let simm7_pre = ((simm7_pre) / 16) as u32;
        let simm7 = (simm7_pre & 127);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b01101001000000000000000000000000;
        instr |= (Rt & 31) << 0;
        instr |= (Rt2 & 31) << 10;
        instr |= (Rn & 31) << 5;
        instr |= (simm7 & 127) << 15;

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
            if !(-1024..=1008).contains(i) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.stgp_64_ldstpair_off, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_off, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.stgp_64_ldstpair_off, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_off, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.stgp_64_ldstpair_off, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_off, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_off, instr, FormatterTextKind::BracketLeft)?;
        fmt.format_operand(output, &config.global, &config.instructions.stgp_64_ldstpair_off, instr, 2)?;
        if instr.op3().as_unsigned_immediate()? != 0 {
            fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_off, instr, FormatterTextKind::Comma)?;
            fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_off, instr, FormatterTextKind::NumSign)?;
            fmt.format_operand(output, &config.global, &config.instructions.stgp_64_ldstpair_off, instr, 3)?;
        };
        fmt.format_punctuation(output, &config.global, &config.instructions.stgp_64_ldstpair_off, instr, FormatterTextKind::BracketRight)?;;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Stgp64LdstpairOff`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Stgp64LdstpairOffAliases {
    None,
}

