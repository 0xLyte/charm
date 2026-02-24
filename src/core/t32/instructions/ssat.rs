//! # SSAT
//!
//! Signed Saturate saturates an optionally-shifted signed value to a selectable signed range.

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
// Iclass IclassSsatT1Asr
// ---------------------------------------------------------------------------

/// Type that represents the IclassSsatT1Asr instruction class.
pub(crate) struct IclassSsatT1Asr;

impl IclassSsatT1Asr {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let sh = (data >> 21) & 1;
        let sh_post = sh;
        let field_5 = (data >> 5) & 1;
        let field_5_post = field_5;
        let field_20 = (data >> 20) & 1;
        let field_20_post = field_20;
        let imm3 = (data >> 12) & 7;
        let imm3_post = imm3;
        let imm2 = (data >> 6) & 3;
        let imm2_post = imm2;
        let sat_imm = (data >> 0) & 31;
        let sat_imm_post = sat_imm;
        let Rn = (data >> 16) & 15;
        let Rn_post = Rn;
        let Rd = (data >> 8) & 15;
        let Rd_post = Rd;
        let field_15 = (data >> 15) & 1;
        let field_15_post = field_15;
        let field_31 = (data >> 22) & 1023;
        let field_31_post = field_31;


        if ((sh_post == 1) && !((((imm3_post == 0) && (imm2_post == 0))))) {
            return SsatT1Asr::decode(data as u32, decoder);
        }

        if (sh_post == 0) {
            return SsatT1Lsl::decode(data as u32, decoder);
        }

        unreachable!()
    }
}

/// SSAT T1 encoding.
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
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="3">(0)</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="1">sh</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="4">Rn</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="3">imm3</td>
/// <td style="text-align: center" colspan="4">Rd</td>
/// <td style="text-align: center" colspan="2">imm2</td>
///          <td style="text-align: center; border-right: none" colspan="3">(0)</td>
/// <td style="text-align: center" colspan="5">sat_imm</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="10"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct SsatT1Asr;

impl SsatT1Asr {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::SSAT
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
        let Rn = (data >> 16) & 15;
        let Rn_post = Rn;
        let imm3 = (data >> 12) & 7;
        let imm3_post = imm3;
        let Rd = (data >> 8) & 15;
        let Rd_post = Rd;
        let imm2 = (data >> 6) & 3;
        let imm2_post = imm2;
        let sat_imm = (data >> 0) & 31;
        let sat_imm_post = sat_imm;
        
        // Compute the dependency values for the operands.
        let Rn_post = Rn;
        let Rd_post = Rd;
        let imm2_imm3_post = ((((imm3 << 2) | imm2) as i32 - 1) as u32) % 32 + 1;
        let sat_imm_post = (sat_imm) + 1;

        // Operand values are computed from the base fields and the dependencies.
        let op_0 = MnemonicCondition::Al;
        let op_1 = Register::decode(Rd_post)?;
        let op_2 = sat_imm_post as u32;
        let op_3 = Register::decode(Rn_post)?;
        let op_4 = if imm2_imm3_post == 0 {
    Operand::None
} else {
    Operand::Shift(Shift::ASR(imm2_imm3_post))
};

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::SSAT_T1_ASR)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .operand(4, op_4)?
            .build();
        
        Ok(instr)
    }

    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let Rd_pre = instr.op1().as_register()?.encode();
        let sat_imm_pre = instr.op2().as_unsigned_immediate()? as u32;
        let Rn_pre = instr.op3().as_register()?.encode();
        let imm2_imm3_pre = match instr.op4() {
    Operand::None => 0,
    Operand::Shift(Shift::ASR(value)) => *value,
    _ => todo!()
};

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 15);
        let sat_imm_pre = (sat_imm_pre) - 1;
        let sat_imm = (sat_imm_pre & 31);
        let Rn = (Rn_pre & 15);
        let imm2_imm3_pre = (imm2_imm3_pre) % 32;
        let imm2 = (imm2_imm3_pre & 3);
        let imm3 = (imm2_imm3_pre >> 2) & 7;

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b11110011001000000000000000000000;
        instr |= (Rd & 15) << 8;
        instr |= (sat_imm & 31) << 0;
        instr |= (Rn & 15) << 16;
        instr |= (imm2 & 3) << 6;
        instr |= (imm3 & 7) << 12;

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
        
        if let Operand::Register(r) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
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
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        
        if let Operand::Register(r) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #4 is valid.
    pub fn check_op4(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::None = op {
            return Ok(())
        }
        if let Operand::Shift(Shift::ASR(_)) = op {
            return Ok(())
        }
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.ssat_t1_asr, &instr)?;
        fmt.format_operand(output, &config.global, &config.instructions.ssat_t1_asr, &instr, 0)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.ssat_t1_asr, &instr, FormatterQualifier::Wide, true, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ssat_t1_asr, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.ssat_t1_asr, &instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ssat_t1_asr, &instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ssat_t1_asr, &instr, FormatterTextKind::NumSign)?;
        fmt.format_operand(output, &config.global, &config.instructions.ssat_t1_asr, &instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ssat_t1_asr, &instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.ssat_t1_asr, &instr, 3)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ssat_t1_asr, &instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.ssat_t1_asr, &instr, 4)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`SsatT1Asr`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum SsatT1AsrAliases {
    None,
}

/// Type that represents encoding identifiers for [`SsatT1Asr`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum SsatT1AsrEncodings {
    None
}

/// SSAT T1 encoding.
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
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="3">(0)</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="1">sh</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="4">Rn</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="3">imm3</td>
/// <td style="text-align: center" colspan="4">Rd</td>
/// <td style="text-align: center" colspan="2">imm2</td>
///          <td style="text-align: center; border-right: none" colspan="3">(0)</td>
/// <td style="text-align: center" colspan="5">sat_imm</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="10"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct SsatT1Lsl;

impl SsatT1Lsl {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::SSAT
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
        let Rn = (data >> 16) & 15;
        let Rn_post = Rn;
        let imm3 = (data >> 12) & 7;
        let imm3_post = imm3;
        let Rd = (data >> 8) & 15;
        let Rd_post = Rd;
        let imm2 = (data >> 6) & 3;
        let imm2_post = imm2;
        let sat_imm = (data >> 0) & 31;
        let sat_imm_post = sat_imm;
        
        // Compute the dependency values for the operands.
        let imm2_imm3_post = (imm3 << 2) | imm2;
        let Rn_post = Rn;
        let Rd_post = Rd;
        let sat_imm_post = (sat_imm) + 1;

        // Operand values are computed from the base fields and the dependencies.
        let op_0 = MnemonicCondition::Al;
        let op_1 = Register::decode(Rd_post)?;
        let op_2 = sat_imm_post as u32;
        let op_3 = Register::decode(Rn_post)?;
        let op_4 = if imm2_imm3_post == 0 {
    Operand::None
} else {
    Operand::Shift(Shift::LSL(imm2_imm3_post))
};

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::SSAT_T1_LSL)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .operand(4, op_4)?
            .build();
        
        Ok(instr)
    }

    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let Rd_pre = instr.op1().as_register()?.encode();
        let sat_imm_pre = instr.op2().as_unsigned_immediate()? as u32;
        let Rn_pre = instr.op3().as_register()?.encode();
        let imm2_imm3_pre = match instr.op4() {
    Operand::None => 0,
    Operand::Shift(Shift::LSL(value)) => *value,
    _ => todo!()
};

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 15);
        let sat_imm_pre = (sat_imm_pre) - 1;
        let sat_imm = (sat_imm_pre & 31);
        let Rn = (Rn_pre & 15);
        let imm2_imm3_pre = imm2_imm3_pre;
        let imm2 = (imm2_imm3_pre & 3);
        let imm3 = (imm2_imm3_pre >> 2) & 7;

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b11110011000000000000000000000000;
        instr |= (Rd & 15) << 8;
        instr |= (sat_imm & 31) << 0;
        instr |= (Rn & 15) << 16;
        instr |= (imm2 & 3) << 6;
        instr |= (imm3 & 7) << 12;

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
        
        if let Operand::Register(r) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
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
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        
        if let Operand::Register(r) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #4 is valid.
    pub fn check_op4(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::None = op {
            return Ok(())
        }
        if let Operand::Shift(Shift::LSL(_)) = op {
            return Ok(())
        }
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.ssat_t1_lsl, &instr)?;
        fmt.format_operand(output, &config.global, &config.instructions.ssat_t1_lsl, &instr, 0)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.ssat_t1_lsl, &instr, FormatterQualifier::Wide, true, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ssat_t1_lsl, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.ssat_t1_lsl, &instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ssat_t1_lsl, &instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ssat_t1_lsl, &instr, FormatterTextKind::NumSign)?;
        fmt.format_operand(output, &config.global, &config.instructions.ssat_t1_lsl, &instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ssat_t1_lsl, &instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.ssat_t1_lsl, &instr, 3)?;
        if !instr.op4().is_none() {
    fmt.format_punctuation(output, &config.global, &config.instructions.ssat_t1_lsl, &instr, FormatterTextKind::Comma)?;
    fmt.format_operand(output, &config.global, &config.instructions.ssat_t1_lsl, &instr, 4)?;
};
        Ok(())
    }
}

/// Type that represents alias identifiers for [`SsatT1Lsl`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum SsatT1LslAliases {
    None,
}

/// Type that represents encoding identifiers for [`SsatT1Lsl`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum SsatT1LslEncodings {
    None
}

