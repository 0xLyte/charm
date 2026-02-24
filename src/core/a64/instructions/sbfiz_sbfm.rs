//! # SBFIZ
//!
//! This instruction copies a bitfield of `<width>` bits from the least significant bits of the source register to bit position `<lsb>` of the destination register, setting the destination bits below the bitfield to zero, and the bits above the bitfield to a copy of the most significant bit of the bitfield.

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
// Iclass IclassSbfm32mBitfieldAlias
// ---------------------------------------------------------------------------

/// Type that represents the IclassSbfm32mBitfieldAlias instruction class.
pub(crate) struct IclassSbfm32mBitfieldAlias;

impl IclassSbfm32mBitfieldAlias {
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
            return SbfizSbfm32mBitfield::decode(data as u32, decoder);
        }

        if ((sf_post == 1) && (N_post == 1)) {
            return SbfizSbfm64mBitfield::decode(data as u32, decoder);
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
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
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
pub struct SbfizSbfm32mBitfield;

impl SbfizSbfm32mBitfield {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::SBFIZ
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let immr = (data >> 16) & 63;
        let immr_post = immr;
        let imms = (data >> 10) & 63;
        let imms_post = imms;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        

        // Operand values are computed from the base fields.
        let Rd_post = Rd;
        let op_0 = Register::aarch32(Rd_post, false)?;
        let Rn_post = Rn;
        let op_1 = Register::aarch32(Rn_post, false)?;
        let immr_post = immr;
        let op_2 = Operand::UnsignedImmediate((32 - immr_post) % 32);
        let imms_post = imms;
        let immr_post = immr;
        let op_3 = Operand::UnsignedImmediate(imms_post + 1);

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::SBFIZ_SBFM_32M_bitfield)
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
        let immr_pre = ((instr.op2().as_unsigned_immediate()? as i32 * -1) as u32) % 32;
        let imms_pre = instr.op3().as_unsigned_immediate()? - 1;

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 31);
        let Rn = (Rn_pre & 31);
        let immr = (immr_pre & 63);
        let imms = (imms_pre & 63);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b00010011000000000000000000000000;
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
        if let Operand::UnsignedImmediate(i) = op {
            let pair = if let Operand::UnsignedImmediate(pair) = instr.op3() {
                *pair
            } else {
                1
            };
            if *i + pair - 1 > 31 {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::UnsignedImmediate(i) = op {
            let pair = if let Operand::UnsignedImmediate(pair) = instr.op2() {
                *pair
            } else {
                0
            };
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.sbfiz_sbfm_32m_bitfield, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sbfiz_sbfm_32m_bitfield, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.sbfiz_sbfm_32m_bitfield, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sbfiz_sbfm_32m_bitfield, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.sbfiz_sbfm_32m_bitfield, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sbfiz_sbfm_32m_bitfield, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sbfiz_sbfm_32m_bitfield, instr, FormatterTextKind::NumSign)?;
        fmt.format_operand(output, &config.global, &config.instructions.sbfiz_sbfm_32m_bitfield, instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sbfiz_sbfm_32m_bitfield, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sbfiz_sbfm_32m_bitfield, instr, FormatterTextKind::NumSign)?;
        fmt.format_operand(output, &config.global, &config.instructions.sbfiz_sbfm_32m_bitfield, instr, 3)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`SbfizSbfm32mBitfield`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum SbfizSbfm32mBitfieldAliases {
    None,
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
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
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
pub struct SbfizSbfm64mBitfield;

impl SbfizSbfm64mBitfield {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::SBFIZ
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let immr = (data >> 16) & 63;
        let immr_post = immr;
        let imms = (data >> 10) & 63;
        let imms_post = imms;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        

        // Operand values are computed from the base fields.
        let Rd_post = Rd;
        let op_0 = Register::aarch64(Rd_post, false)?;
        let Rn_post = Rn;
        let op_1 = Register::aarch64(Rn_post, false)?;
        let immr_post = immr;
        let op_2 = Operand::UnsignedImmediate((64 - immr_post) % 64);
        let imms_post = imms;
        let immr_post = immr;
        let op_3 = Operand::UnsignedImmediate(imms_post + 1);

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::SBFIZ_SBFM_64M_bitfield)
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
        let immr_pre = ((instr.op2().as_unsigned_immediate()? as i32 * -1) as u32) % 64;
        let imms_pre = instr.op3().as_unsigned_immediate()? - 1;

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 31);
        let Rn = (Rn_pre & 31);
        let immr = (immr_pre & 63);
        let imms = (imms_pre & 63);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b10010011010000000000000000000000;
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
        if let Operand::UnsignedImmediate(i) = op {
            let pair = if let Operand::UnsignedImmediate(pair) = instr.op3() {
                *pair
            } else {
                1
            };
            if *i + pair - 1 > 63 {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::UnsignedImmediate(i) = op {
            let pair = if let Operand::UnsignedImmediate(pair) = instr.op2() {
                *pair
            } else {
                0
            };
            if !(1..=64).contains(i) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.sbfiz_sbfm_64m_bitfield, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sbfiz_sbfm_64m_bitfield, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.sbfiz_sbfm_64m_bitfield, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sbfiz_sbfm_64m_bitfield, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.sbfiz_sbfm_64m_bitfield, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sbfiz_sbfm_64m_bitfield, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sbfiz_sbfm_64m_bitfield, instr, FormatterTextKind::NumSign)?;
        fmt.format_operand(output, &config.global, &config.instructions.sbfiz_sbfm_64m_bitfield, instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sbfiz_sbfm_64m_bitfield, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sbfiz_sbfm_64m_bitfield, instr, FormatterTextKind::NumSign)?;
        fmt.format_operand(output, &config.global, &config.instructions.sbfiz_sbfm_64m_bitfield, instr, 3)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`SbfizSbfm64mBitfield`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum SbfizSbfm64mBitfieldAliases {
    None,
}

