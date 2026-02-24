//! # LDRD (literal)
//!
//! Load Register Dual (literal) calculates an address from the PC value and an immediate offset, loads two words from memory, and writes them to two registers. For information about memory accesses see *Memory accesses* .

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
// Iclass IclassLdrdLA1
// ---------------------------------------------------------------------------

/// Type that represents the IclassLdrdLA1 instruction class.
pub(crate) struct IclassLdrdLA1;

impl IclassLdrdLA1 {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let field_22 = (data >> 22) & 1;
        let field_22_post = field_22;
        let U = (data >> 23) & 1;
        let U_post = U;
        let Rt = (data >> 12) & 15;
        let Rt_post = Rt;
        let imm4H = (data >> 8) & 15;
        let imm4H_post = imm4H;
        let P = (data >> 24) & 1;
        let P_post = P;
        let Rn = (data >> 16) & 15;
        let Rn_post = Rn;
        let field_25 = (data >> 25) & 1;
        let field_25_post = field_25;
        let o1 = (data >> 20) & 1;
        let o1_post = o1;
        let field_27 = (data >> 26) & 3;
        let field_27_post = field_27;
        let cond = (data >> 28) & 15;
        let cond_post = cond;
        let op2 = (data >> 5) & 3;
        let op2_post = op2;
        let field_4 = (data >> 4) & 1;
        let field_4_post = field_4;
        let imm4L = (data >> 0) & 15;
        let imm4L_post = imm4L;
        let W = (data >> 21) & 1;
        let W_post = W;
        let field_7 = (data >> 7) & 1;
        let field_7_post = field_7;


        if ((P_post == 1) && (W_post == 0)) {
            return LdrdLA1Off::decode(data as u32, decoder);
        }

        if ((P_post == 0) && (W_post == 0)) {
            return LdrdLA1Post::decode(data as u32, decoder);
        }

        if ((P_post == 1) && (W_post == 1)) {
            return LdrdLA1Pre::decode(data as u32, decoder);
        }

        unreachable!()
    }
}

/// LDRD A1 encoding.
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
///          <td style="text-align: center; border-right: none" colspan="4">!= 1111</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="3">(1)</td>
/// <td style="text-align: center" colspan="1">U</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="3">(0)</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="4">Rt</td>
/// <td style="text-align: center" colspan="4">imm4H</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="4">imm4L</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="4">cond</td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">P</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">W</td>
/// <td style="text-align: center; border: none" colspan="1">o1</td>
/// <td style="text-align: center; border: none" colspan="4">Rn</td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2">op2</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
///     </tr>
/// </table>
pub struct LdrdLA1Off;

impl LdrdLA1Off {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::LDRD
    }

    /// Returns the instruction condition information.
    pub fn condition(_instr: &Instruction) -> ConditionalInstruction {
        ConditionalInstruction::Condition(0, false, false)
    }

    /// Returns the instruction size.
    pub fn size(instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let cond = (data >> 28) & 15;
        let cond_post = cond;
        let U = (data >> 23) & 1;
        let U_post = U;
        let Rt = (data >> 12) & 15;
        let Rt_post = Rt;
        let imm4H = (data >> 8) & 15;
        let imm4H_post = imm4H;
        let imm4L = (data >> 0) & 15;
        let imm4L_post = imm4L;

        

        // Operand values are computed from the base fields.
        let cond_post = cond;
        let op_0 = MnemonicCondition::decode(cond_post)?;
        let Rt_post = Rt;
        let op_1 = Register::decode(Rt_post)?;
        let Rt_post = Rt;
        let op_2 = Register::decode(Rt_post + 1)?;
        let op_3 = Register::PC;
        let U_post = U;
        let op_4 = PlusMinus::decode(U_post);
        let imm4H_imm4L_post = (imm4H << 4) | imm4L;
        let op_5 = imm4H_imm4L_post as u32;

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::LDRD_l_A1_off)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .operand(4, op_4)?
            .operand(5, op_5)?
            .build();
        
        Ok(instr)
    }

    /// Encodes the instruction into `buf`.
    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let cond_pre = instr.op0().as_mnemonic_condition()?.encode();
        let Rt_pre = instr.op1().as_register()?.encode();
        let U_pre = instr.op4().as_plus_minus()?.encode();
        let imm4H_imm4L_pre = instr.op5().as_unsigned_immediate()? as u32;

        // Compute all instruction fields from the operand values.
        let cond = (cond_pre & 15);
        let Rt = (Rt_pre & 15);
        let U = (U_pre & 1);
        let imm4H_imm4L_pre = imm4H_imm4L_pre;
        let imm4L = (imm4H_imm4L_pre & 15);
        let imm4H = (imm4H_imm4L_pre >> 4) & 15;

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b00000001010011110000000011010000;
        instr |= (cond & 15) << 28;
        instr |= (Rt & 15) << 12;
        instr |= (U & 1) << 23;
        instr |= (imm4L & 15) << 0;
        instr |= (imm4H & 15) << 8;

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
        if let Operand::MnemonicCondition(r) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #1 is valid.
    pub fn check_op1(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(r) = op {
            if *r == Register::R14 {
                todo!()
            }
            if r.encode() % 2 != 0 {
                todo!()
            }
            if !instr.op2().is_none() && instr.op2().as_register()?.encode() != r.encode() + 1 {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(r) = op {
            if r.encode() % 2 == 0 {
                todo!()
            }
            if !instr.op1().is_none() && instr.op1().as_register()?.encode() != r.encode() - 1 {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(Register::PC) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #4 is valid.
    pub fn check_op4(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::PlusMinus(_) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #5 is valid.
    pub fn check_op5(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::SignedImmediate(i) = op {
            if !(0..=255).contains(i) {
                todo!()
            }
            return Ok(())
        }
        if let Operand::UnsignedImmediate(i) = op {
            if !(0..=255).contains(i) {
                todo!()
            }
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, 0)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, FormatterQualifier::Wide, true, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, FormatterTextKind::BracketLeft)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, 3)?;
        if *instr.op4().as_plus_minus()? == PlusMinus::Minus || instr.op5().as_unsigned_immediate()? != 0 {
                    fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, FormatterTextKind::Comma)?;
                    fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, FormatterTextKind::NumSign)?;
                    if *instr.op4().as_plus_minus()? == PlusMinus::Minus {
                            fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, 4)?;
                        };
                    fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, 5)?;
                };
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_off, &instr, FormatterTextKind::BracketRight)?;;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`LdrdLA1Off`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum LdrdLA1OffAliases {
    None,
}

/// Type that represents encoding identifiers for [`LdrdLA1Off`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum LdrdLA1OffEncodings {
    None
}

/// LDRD A1 encoding.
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
///          <td style="text-align: center; border-right: none" colspan="4">!= 1111</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="3">(1)</td>
/// <td style="text-align: center" colspan="1">U</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="3">(0)</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="4">Rt</td>
/// <td style="text-align: center" colspan="4">imm4H</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="4">imm4L</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="4">cond</td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">P</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">W</td>
/// <td style="text-align: center; border: none" colspan="1">o1</td>
/// <td style="text-align: center; border: none" colspan="4">Rn</td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2">op2</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
///     </tr>
/// </table>
pub struct LdrdLA1Post;

impl LdrdLA1Post {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::LDRD
    }

    /// Returns the instruction condition information.
    pub fn condition(_instr: &Instruction) -> ConditionalInstruction {
        ConditionalInstruction::Condition(0, false, false)
    }

    /// Returns the instruction size.
    pub fn size(instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let cond = (data >> 28) & 15;
        let cond_post = cond;
        let U = (data >> 23) & 1;
        let U_post = U;
        let Rt = (data >> 12) & 15;
        let Rt_post = Rt;
        let imm4H = (data >> 8) & 15;
        let imm4H_post = imm4H;
        let imm4L = (data >> 0) & 15;
        let imm4L_post = imm4L;

        

        // Operand values are computed from the base fields.
        let cond_post = cond;
        let op_0 = MnemonicCondition::decode(cond_post)?;
        let Rt_post = Rt;
        let op_1 = Register::decode(Rt_post)?;
        let Rt_post = Rt;
        let op_2 = Register::decode(Rt_post + 1)?;
        let op_3 = Register::PC;
        let U_post = U;
        let op_4 = PlusMinus::decode(U_post);
        let imm4H_imm4L_post = (imm4H << 4) | imm4L;
        let op_5 = imm4H_imm4L_post as u32;

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::LDRD_l_A1_post)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .operand(4, op_4)?
            .operand(5, op_5)?
            .build();
        
        Ok(instr)
    }

    /// Encodes the instruction into `buf`.
    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let cond_pre = instr.op0().as_mnemonic_condition()?.encode();
        let Rt_pre = instr.op1().as_register()?.encode();
        let U_pre = instr.op4().as_plus_minus()?.encode();
        let imm4H_imm4L_pre = instr.op5().as_unsigned_immediate()? as u32;

        // Compute all instruction fields from the operand values.
        let cond = (cond_pre & 15);
        let Rt = (Rt_pre & 15);
        let U = (U_pre & 1);
        let imm4H_imm4L_pre = imm4H_imm4L_pre;
        let imm4L = (imm4H_imm4L_pre & 15);
        let imm4H = (imm4H_imm4L_pre >> 4) & 15;

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b00000000010011110000000011010000;
        instr |= (cond & 15) << 28;
        instr |= (Rt & 15) << 12;
        instr |= (U & 1) << 23;
        instr |= (imm4L & 15) << 0;
        instr |= (imm4H & 15) << 8;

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
        if let Operand::MnemonicCondition(r) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #1 is valid.
    pub fn check_op1(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(r) = op {
            if *r == Register::R14 {
                todo!()
            }
            if r.encode() % 2 != 0 {
                todo!()
            }
            if !instr.op2().is_none() && instr.op2().as_register()?.encode() != r.encode() + 1 {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(r) = op {
            if r.encode() % 2 == 0 {
                todo!()
            }
            if !instr.op1().is_none() && instr.op1().as_register()?.encode() != r.encode() - 1 {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(Register::PC) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #4 is valid.
    pub fn check_op4(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::PlusMinus(_) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #5 is valid.
    pub fn check_op5(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::SignedImmediate(i) = op {
            if !(0..=255).contains(i) {
                todo!()
            }
            return Ok(())
        }
        if let Operand::UnsignedImmediate(i) = op {
            if !(0..=255).contains(i) {
                todo!()
            }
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, 0)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, FormatterQualifier::Wide, true, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, FormatterTextKind::BracketLeft)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, 3)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, FormatterTextKind::BracketRight)?;;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, FormatterTextKind::NumSign)?;
        if *instr.op4().as_plus_minus()? == PlusMinus::Minus {
            fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, 4)?;
        };
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_post, &instr, 5)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`LdrdLA1Post`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum LdrdLA1PostAliases {
    None,
}

/// Type that represents encoding identifiers for [`LdrdLA1Post`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum LdrdLA1PostEncodings {
    None
}

/// LDRD A1 encoding.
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
///          <td style="text-align: center; border-right: none" colspan="4">!= 1111</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="3">(1)</td>
/// <td style="text-align: center" colspan="1">U</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="3">(0)</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="4">Rt</td>
/// <td style="text-align: center" colspan="4">imm4H</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="4">imm4L</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="4">cond</td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">P</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">W</td>
/// <td style="text-align: center; border: none" colspan="1">o1</td>
/// <td style="text-align: center; border: none" colspan="4">Rn</td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2">op2</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
///     </tr>
/// </table>
pub struct LdrdLA1Pre;

impl LdrdLA1Pre {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::LDRD
    }

    /// Returns the instruction condition information.
    pub fn condition(_instr: &Instruction) -> ConditionalInstruction {
        ConditionalInstruction::Condition(0, false, false)
    }

    /// Returns the instruction size.
    pub fn size(instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let cond = (data >> 28) & 15;
        let cond_post = cond;
        let U = (data >> 23) & 1;
        let U_post = U;
        let Rt = (data >> 12) & 15;
        let Rt_post = Rt;
        let imm4H = (data >> 8) & 15;
        let imm4H_post = imm4H;
        let imm4L = (data >> 0) & 15;
        let imm4L_post = imm4L;

        

        // Operand values are computed from the base fields.
        let cond_post = cond;
        let op_0 = MnemonicCondition::decode(cond_post)?;
        let Rt_post = Rt;
        let op_1 = Register::decode(Rt_post)?;
        let Rt_post = Rt;
        let op_2 = Register::decode(Rt_post + 1)?;
        let op_3 = Register::PC;
        let U_post = U;
        let op_4 = PlusMinus::decode(U_post);
        let imm4H_imm4L_post = (imm4H << 4) | imm4L;
        let op_5 = imm4H_imm4L_post as u32;

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::LDRD_l_A1_pre)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .operand(4, op_4)?
            .operand(5, op_5)?
            .build();
        
        Ok(instr)
    }

    /// Encodes the instruction into `buf`.
    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let cond_pre = instr.op0().as_mnemonic_condition()?.encode();
        let Rt_pre = instr.op1().as_register()?.encode();
        let U_pre = instr.op4().as_plus_minus()?.encode();
        let imm4H_imm4L_pre = instr.op5().as_unsigned_immediate()? as u32;

        // Compute all instruction fields from the operand values.
        let cond = (cond_pre & 15);
        let Rt = (Rt_pre & 15);
        let U = (U_pre & 1);
        let imm4H_imm4L_pre = imm4H_imm4L_pre;
        let imm4L = (imm4H_imm4L_pre & 15);
        let imm4H = (imm4H_imm4L_pre >> 4) & 15;

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b00000001011011110000000011010000;
        instr |= (cond & 15) << 28;
        instr |= (Rt & 15) << 12;
        instr |= (U & 1) << 23;
        instr |= (imm4L & 15) << 0;
        instr |= (imm4H & 15) << 8;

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
        if let Operand::MnemonicCondition(r) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #1 is valid.
    pub fn check_op1(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(r) = op {
            if *r == Register::R14 {
                todo!()
            }
            if r.encode() % 2 != 0 {
                todo!()
            }
            if !instr.op2().is_none() && instr.op2().as_register()?.encode() != r.encode() + 1 {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(r) = op {
            if r.encode() % 2 == 0 {
                todo!()
            }
            if !instr.op1().is_none() && instr.op1().as_register()?.encode() != r.encode() - 1 {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(Register::PC) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #4 is valid.
    pub fn check_op4(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::PlusMinus(_) = op {
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #5 is valid.
    pub fn check_op5(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::SignedImmediate(i) = op {
            if !(0..=255).contains(i) {
                todo!()
            }
            return Ok(())
        }
        if let Operand::UnsignedImmediate(i) = op {
            if !(0..=255).contains(i) {
                todo!()
            }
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, 0)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, FormatterQualifier::Wide, true, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, FormatterTextKind::BracketLeft)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, 3)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, FormatterTextKind::NumSign)?;
        if *instr.op4().as_plus_minus()? == PlusMinus::Minus {
                    fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, 4)?;
                };
        fmt.format_operand(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, 5)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, FormatterTextKind::BracketRight)?;;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrd_l_a1_pre, &instr, FormatterTextKind::ExclamationMark)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`LdrdLA1Pre`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum LdrdLA1PreAliases {
    None,
}

/// Type that represents encoding identifiers for [`LdrdLA1Pre`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum LdrdLA1PreEncodings {
    None
}

