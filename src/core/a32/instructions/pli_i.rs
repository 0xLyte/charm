//! # PLI (immediate, literal)
//!
//! Preload Instruction signals the memory system that instruction memory accesses from a specified address are likely in the near future. The memory system can respond by taking actions that are expected to speed up the memory accesses when they do occur, such as pre-loading the cache line containing the specified address into the instruction cache.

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
// Iclass IclassPliIA1
// ---------------------------------------------------------------------------

/// Type that represents the IclassPliIA1 instruction class.
pub(crate) struct IclassPliIA1;

impl IclassPliIA1 {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let R = (data >> 22) & 1;
        let R_post = R;
        let field_31 = (data >> 28) & 15;
        let field_31_post = field_31;
        let U = (data >> 23) & 1;
        let U_post = U;
        let D = (data >> 24) & 1;
        let D_post = D;
        let imm12 = (data >> 0) & 4095;
        let imm12_post = imm12;
        let field_27 = (data >> 27) & 1;
        let field_27_post = field_27;
        let field_20 = (data >> 20) & 1;
        let field_20_post = field_20;
        let field_15 = (data >> 12) & 15;
        let field_15_post = field_15;
        let field_26 = (data >> 26) & 1;
        let field_26_post = field_26;
        let field_21 = (data >> 21) & 1;
        let field_21_post = field_21;
        let field_25 = (data >> 25) & 1;
        let field_25_post = field_25;
        let Rn = (data >> 16) & 15;
        let Rn_post = Rn;


        return PliIA1::decode(data as u32, decoder);

        unreachable!()
    }
}

///   encoding.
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
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="1">U</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="4">Rn</td>
///          <td style="text-align: center; border-right: none" colspan="3">(1)</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="3">(1)</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="3">(1)</td>
///          <td style="text-align: center; border-left: none" colspan="3">(1)</td>
/// <td style="text-align: center" colspan="12">imm12</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">D</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">R</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="12"></td>
///     </tr>
/// </table>
pub struct PliIA1;

impl PliIA1 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(instr: &Instruction) -> Mnemonic {
        match instr.encoding {
            Encoding::Alt1 => Mnemonic::PLI,
            Encoding::Alt2 => Mnemonic::PLI,
            Encoding::Alt3 => Mnemonic::PLI,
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
            Encoding::Alt3 => {
                ConditionalInstruction::Condition(0, false, false)
            }
            _ => todo!()
        }
    }

    /// Returns the instruction size.
    pub fn size(instr: &Instruction) -> usize {
        match instr.encoding {
            Encoding::Alt1 =>  4,
            Encoding::Alt2 =>  4,
            Encoding::Alt3 =>  4,
            _ => todo!()
        }
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are first extracted from the input value.
        let U = (data >> 23) & 1;
        let U_post = U;
        let Rn = (data >> 16) & 15;
        let Rn_post = Rn;
        let imm12 = (data >> 0) & 4095;
        let imm12_post = imm12;
        let imm12_post = (((imm12) as i32) << 20) >> 20;
        let U_post = U;
        let Rn_post = Rn;
        let imm12_post = imm12;

        // Checks if preferred encodings have been configured.
        if let Some(encoding) = decoder.config.instructions.pli_i_a1.encodings {
            match encoding {
                PliIA1Encodings::Alt1 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let Rn_post = Rn;
                    let op_1 = Register::decode(Rn_post)?;
                    let U_post = U;
                    let op_2 = PlusMinus::decode(U_post);
                    let imm12_post = imm12;
                    let op_3 = imm12_post as u32;

                    // The instruction is then created from the operands.
                    let instr = Instruction::builder_multi(Code::PLI_i_A1, Encoding::Alt1)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .operand(3, op_3)?
                        .build();
                    return Ok(instr);
                }
                PliIA1Encodings::Alt2 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let imm12_post = (((imm12) as i32) << 20) >> 20;
                    let op_1 = Label::decode((imm12_post).into(), false);

                    // The instruction is then created from the operands.
                    let instr = Instruction::builder_multi(Code::PLI_i_A1, Encoding::Alt2)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .build();
                    return Ok(instr);
                }
                PliIA1Encodings::Alt3 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let op_1 = Register::PC;
                    let U_post = U;
                    let op_2 = PlusMinus::decode(U_post);
                    let imm12_post = imm12;
                    let op_3 = imm12_post as u32;

                    // The instruction is then created from the operands.
                    let instr = Instruction::builder_multi(Code::PLI_i_A1, Encoding::Alt3)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .operand(3, op_3)?
                        .build();
                    return Ok(instr);
                }
            }
        }
        
        // Operand values are computed from the base fields.
        let op_0 = MnemonicCondition::Al;
        let Rn_post = Rn;
        let op_1 = Register::decode(Rn_post)?;
        let U_post = U;
        let op_2 = PlusMinus::decode(U_post);
        let imm12_post = imm12;
        let op_3 = imm12_post as u32;
        // The instruction is then created from the operands.
        let instr = Instruction::builder_multi(Code::PLI_i_A1, Encoding::Alt1)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .build();
        return Ok(instr);
        
        // Operand values are computed from the base fields.
        let op_0 = MnemonicCondition::Al;
        let imm12_post = (((imm12) as i32) << 20) >> 20;
        let op_1 = Label::decode((imm12_post).into(), false);
        // The instruction is then created from the operands.
        let instr = Instruction::builder_multi(Code::PLI_i_A1, Encoding::Alt2)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .build();
        return Ok(instr);
        
        // Operand values are computed from the base fields.
        let op_0 = MnemonicCondition::Al;
        let op_1 = Register::PC;
        let U_post = U;
        let op_2 = PlusMinus::decode(U_post);
        let imm12_post = imm12;
        let op_3 = imm12_post as u32;
        // The instruction is then created from the operands.
        let instr = Instruction::builder_multi(Code::PLI_i_A1, Encoding::Alt3)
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
            Encoding::Alt1 => {
                // Retrieve all operand values.
                let Rn_pre = instr.op1().as_register()?.encode();
                let U_pre = instr.op2().as_plus_minus()?.encode();
                let imm12_pre = instr.op3().as_unsigned_immediate()? as u32;

                // Compute all instruction fields from the operand values.
                let Rn = (Rn_pre & 15);
                let U = (U_pre & 1);
                let imm12_pre = imm12_pre;
                let imm12 = (imm12_pre & 4095);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11110100010100001111000000000000;
                instr |= (Rn & 15) << 16;
                instr |= (U & 1) << 23;
                instr |= (imm12 & 4095) << 0;

                let bytes = instr.to_le_bytes();
                let len = bytes.len();
                buf.extend(bytes);
                Ok(len)
            }
            Encoding::Alt2 => {
                // Retrieve all operand values.
                let imm12_pre = instr.op1().as_label()?.encode()?;

                // Compute all instruction fields from the operand values.
                let imm12_pre = imm12_pre;
                let imm12 = (imm12_pre & 4095);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11110100010100001111000000000000;
                instr |= (imm12 & 4095) << 0;

                let bytes = instr.to_le_bytes();
                let len = bytes.len();
                buf.extend(bytes);
                Ok(len)
            }
            Encoding::Alt3 => {
                // Retrieve all operand values.
                let U_pre = instr.op2().as_plus_minus()?.encode();
                let imm12_pre = instr.op3().as_unsigned_immediate()? as u32;

                // Compute all instruction fields from the operand values.
                let U = (U_pre & 1);
                let imm12_pre = imm12_pre;
                let imm12 = (imm12_pre & 4095);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11110100010100001111000000000000;
                instr |= (U & 1) << 23;
                instr |= (imm12 & 4095) << 0;

                let bytes = instr.to_le_bytes();
                let len = bytes.len();
                buf.extend(bytes);
                Ok(len)
            }
            _ => todo!()
        }
    }

    /// Encode an instruction part of an instruction block into `buf`.
    pub fn encode_block(instr: &mut Instruction, buf: &mut Vec<u8>, labels: &std::collections::HashMap<u64, u64>) -> Result<usize> {
        Self::encode(instr, buf)
    }
    
    /// Verifies that operand #0 is valid.
    pub fn check_op0(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                if let Operand::MnemonicCondition(MnemonicCondition::Al) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt2 => {
                if let Operand::MnemonicCondition(MnemonicCondition::Al) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt3 => {
                if let Operand::MnemonicCondition(MnemonicCondition::Al) = op {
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
            Encoding::Alt1 => {
                if let Operand::Register(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt2 => {
                if let Operand::Label(Label::LabelName(_)) = op {
                    return Ok(())
                }
                if let Operand::Label(Label::Label(i)) = op {
                    if !(-4095..=4095).contains(i) {
                        todo!()
                    }
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt3 => {
                if let Operand::Register(Register::PC) = op {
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
            Encoding::Alt1 => {
                if let Operand::PlusMinus(_) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt2 => {
                todo!()
            }
            Encoding::Alt3 => {
                if let Operand::PlusMinus(_) = op {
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
            Encoding::Alt1 => {
                if let Operand::SignedImmediate(i) = op {
                    if !(0..=4095).contains(i) {
                        todo!()
                    }
                    return Ok(())
                }
                if let Operand::UnsignedImmediate(i) = op {
                    if !(0..=4095).contains(i) {
                        todo!()
                    }
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt2 => {
                todo!()
            }
            Encoding::Alt3 => {
                if let Operand::SignedImmediate(i) = op {
                    if !(0..=4095).contains(i) {
                        todo!()
                    }
                    return Ok(())
                }
                if let Operand::UnsignedImmediate(i) = op {
                    if !(0..=4095).contains(i) {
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
            Encoding::Alt1 => {
                todo!()
            }
            Encoding::Alt2 => {
                todo!()
            }
            Encoding::Alt3 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #5 is valid.
    pub fn check_op5(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                todo!()
            }
            Encoding::Alt2 => {
                todo!()
            }
            Encoding::Alt3 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #6 is valid.
    pub fn check_op6(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                todo!()
            }
            Encoding::Alt2 => {
                todo!()
            }
            Encoding::Alt3 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }

    /// Formats the instruction.
    pub fn format(instr: &Instruction, fmt: &mut impl Formatter, output: &mut impl FormatterOutput, config: &Config) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.pli_i_a1, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.pli_i_a1, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterQualifier::Wide, true, false)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterTextKind::Space)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterTextKind::BracketLeft)?;
        fmt.format_operand(output, &config.global, &config.instructions.pli_i_a1, &instr, 1)?;
        if *instr.op2().as_plus_minus()? == PlusMinus::Minus || instr.op3().as_unsigned_immediate()? != 0 {
                    fmt.format_punctuation(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterTextKind::Comma)?;
                    fmt.format_punctuation(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterTextKind::NumSign)?;
                    if *instr.op2().as_plus_minus()? == PlusMinus::Minus {
                            fmt.format_operand(output, &config.global, &config.instructions.pli_i_a1, &instr, 2)?;
                        };
                    fmt.format_operand(output, &config.global, &config.instructions.pli_i_a1, &instr, 3)?;
                };
        fmt.format_punctuation(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterTextKind::BracketRight)?;;
                return Ok(());
            }
            Encoding::Alt2 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.pli_i_a1, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.pli_i_a1, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterQualifier::Wide, true, false)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterTextKind::Space)?;
                fmt.format_operand(output, &config.global, &config.instructions.pli_i_a1, &instr, 1)?;
                return Ok(());
            }
            Encoding::Alt3 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.pli_i_a1, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.pli_i_a1, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterQualifier::Wide, true, false)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterTextKind::Space)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterTextKind::BracketLeft)?;
        fmt.format_operand(output, &config.global, &config.instructions.pli_i_a1, &instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterTextKind::NumSign)?;
        if *instr.op2().as_plus_minus()? == PlusMinus::Minus {
                    fmt.format_operand(output, &config.global, &config.instructions.pli_i_a1, &instr, 2)?;
                };
        fmt.format_operand(output, &config.global, &config.instructions.pli_i_a1, &instr, 3)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.pli_i_a1, &instr, FormatterTextKind::BracketRight)?;;
                return Ok(());
            }
            _ => todo!()
        }
        unreachable!()
    }
}

/// Type that represents alias identifiers for [`PliIA1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum PliIA1Aliases {
    None,
}

/// Type that represents encoding identifiers for [`PliIA1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum PliIA1Encodings {
    Alt1,
    Alt2,
    Alt3,
}

