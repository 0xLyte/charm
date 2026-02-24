//! # MCRR
//!
//! Move to System register from two general-purpose registers. This instruction copies the values of two general-purpose registers to a System register.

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
// Iclass IclassMcrrT1
// ---------------------------------------------------------------------------

/// Type that represents the IclassMcrrT1 instruction class.
pub(crate) struct IclassMcrrT1;

impl IclassMcrrT1 {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rt = (data >> 12) & 15;
        let Rt_post = Rt;
        let D = (data >> 22) & 1;
        let D_post = D;
        let field_11 = (data >> 11) & 1;
        let field_11_post = field_11;
        let field_10 = (data >> 9) & 3;
        let field_10_post = field_10;
        let cp15 = (data >> 8) & 1;
        let cp15_post = cp15;
        let field_31 = (data >> 29) & 7;
        let field_31_post = field_31;
        let field_21 = (data >> 21) & 1;
        let field_21_post = field_21;
        let field_25 = (data >> 25) & 1;
        let field_25_post = field_25;
        let CRm = (data >> 0) & 15;
        let CRm_post = CRm;
        let field_27 = (data >> 26) & 3;
        let field_27_post = field_27;
        let field_24 = (data >> 23) & 3;
        let field_24_post = field_24;
        let L = (data >> 20) & 1;
        let L_post = L;
        let field_28 = (data >> 28) & 1;
        let field_28_post = field_28;
        let Rt2 = (data >> 16) & 15;
        let Rt2_post = Rt2;
        let opc1 = (data >> 4) & 15;
        let opc1_post = opc1;


        return McrrT1::decode(data as u32, decoder);

        unreachable!()
    }
}

/// MCRR T1 encoding.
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
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="4">Rt2</td>
/// <td style="text-align: center" colspan="4">Rt</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="1">cp15</td>
/// <td style="text-align: center" colspan="4">opc1</td>
/// <td style="text-align: center" colspan="4">CRm</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1">D</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">L</td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
///     </tr>
/// </table>
pub struct McrrT1;

impl McrrT1 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::MCRR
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
        let Rt2 = (data >> 16) & 15;
        let Rt2_post = Rt2;
        let Rt = (data >> 12) & 15;
        let Rt_post = Rt;
        let cp15 = (data >> 8) & 1;
        let cp15_post = cp15;
        let opc1 = (data >> 4) & 15;
        let opc1_post = opc1;
        let CRm = (data >> 0) & 15;
        let CRm_post = CRm;
        
        // Compute the dependency values for the operands.
        let Rt2_post = Rt2;
        let Rt_post = Rt;
        let cp15_post = cp15;
        let opc1_post = opc1;
        let CRm_post = CRm;

        // Operand values are computed from the base fields and the dependencies.
        let op_0 = MnemonicCondition::Al;
        let op_1 = SysRegEncodingSpace::decode(cp15_post)?;
        let op_2 = opc1_post as u32;
        let op_3 = Register::decode(Rt_post)?;
        let op_4 = Register::decode(Rt2_post)?;
        let op_5 = SysRegRegister::decode(CRm_post)?;

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::MCRR_T1)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .operand(4, op_4)?
            .operand(5, op_5)?
            .build();
        
        Ok(instr)
    }

    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let cp15_pre = instr.op1().as_sysreg_encoding_space()?.encode();
        let opc1_pre = instr.op2().as_unsigned_immediate()? as u32;
        let Rt_pre = instr.op3().as_register()?.encode();
        let Rt2_pre = instr.op4().as_register()?.encode();
        let CRm_pre = instr.op5().as_sysreg_register()?.encode();

        // Compute all instruction fields from the operand values.
        let cp15 = (cp15_pre & 1);
        let opc1_pre = opc1_pre;
        let opc1 = (opc1_pre & 15);
        let Rt = (Rt_pre & 15);
        let Rt2 = (Rt2_pre & 15);
        let CRm = (CRm_pre & 15);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b11101100010000000000111000000000;
        instr |= (cp15 & 1) << 8;
        instr |= (opc1 & 15) << 4;
        instr |= (Rt & 15) << 12;
        instr |= (Rt2 & 15) << 16;
        instr |= (CRm & 15) << 0;

        let instr_1 = (instr & 0xffff) as u16;
        let instr_2 = ((instr >> 16) & 0xffff) as u16;
        buf.extend(instr_2.to_le_bytes());
        buf.extend(instr_1.to_le_bytes());
        Ok(4)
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
        if let Operand::SysRegEncodingSpace(_) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::SignedImmediate(i) = op {
            if *i < 0 || *i > 15 {
                todo!()
            }
            return Ok(())
        }
        if let Operand::UnsignedImmediate(i) = op {
            if !(0..=15).contains(i) {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        
        if let Operand::Register(r) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #4 is valid.
    pub fn check_op4(instr: &Instruction, op: &Operand) -> Result<()> {
        
        if let Operand::Register(r) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #5 is valid.
    pub fn check_op5(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::SysRegRegister(_) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #6 is valid.
    pub fn check_op6(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }

    /// Formats the instruction.
    pub fn format(instr: &Instruction, fmt: &mut impl Formatter, output: &mut impl FormatterOutput, config: &Config) -> Result<()> {
        fmt.format_mnemonic(output, &config.global, &config.instructions.mcrr_t1, &instr)?;
        fmt.format_operand(output, &config.global, &config.instructions.mcrr_t1, &instr, 0)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.mcrr_t1, &instr, FormatterQualifier::Wide, false, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.mcrr_t1, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.mcrr_t1, &instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.mcrr_t1, &instr, FormatterTextKind::Comma)?;
        
    fmt.format_punctuation(output, &config.global, &config.instructions.mcrr_t1, &instr, FormatterTextKind::NumSign)?;
;
        fmt.format_operand(output, &config.global, &config.instructions.mcrr_t1, &instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.mcrr_t1, &instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.mcrr_t1, &instr, 3)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.mcrr_t1, &instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.mcrr_t1, &instr, 4)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.mcrr_t1, &instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.mcrr_t1, &instr, 5)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`McrrT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum McrrT1Aliases {
    None,
}

/// Type that represents encoding identifiers for [`McrrT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum McrrT1Encodings {
    None
}

