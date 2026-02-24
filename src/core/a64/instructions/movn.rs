//! # MOVN
//!
//! This instruction moves the inverse of an optionally-shifted 16-bit immediate value to a register.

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
// Iclass IclassMovn32Movewide
// ---------------------------------------------------------------------------

/// Type that represents the IclassMovn32Movewide instruction class.
pub(crate) struct IclassMovn32Movewide;

impl IclassMovn32Movewide {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let imm16 = (data >> 5) & 65535;
        let imm16_post = imm16;
        let sf = (data >> 31) & 1;
        let sf_post = sf;
        let opc = (data >> 29) & 3;
        let opc_post = opc;
        let field_28 = (data >> 23) & 63;
        let field_28_post = field_28;
        let hw = (data >> 21) & 3;
        let hw_post = hw;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;


        if ((sf_post == 0) && ((hw_post & 2) == 0)) {
            return Movn32Movewide::decode(data as u32, decoder);
        }

        if (sf_post == 1) {
            return Movn64Movewide::decode(data as u32, decoder);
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
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="2">hw</td>
/// <td style="text-align: center" colspan="16">imm16</td>
/// <td style="text-align: center" colspan="5">Rd</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2">opc</td>
/// <td style="text-align: center; border: none" colspan="6"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="16"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Movn32Movewide;

impl Movn32Movewide {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::MOVN
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let hw = (data >> 21) & 3;
        let hw_post = hw;
        let imm16 = (data >> 5) & 65535;
        let imm16_post = imm16;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        
        /// Checks are performed in case an alias should be used instead of the current encoding.
        match decoder.config.instructions.movn_32_movewide.aliases {
            // No alias configuration for this instruction, we default to the global one.
            None => match decoder.config.global.aliases {
                // We skip the alias checks and use the base encoding.
                FormatAliasGlobal::Never => {},
                // We go through each alias and their conditions, returning the first
                // one that matches.
                FormatAliasGlobal::Recommended => {
                    if (!((((imm16_post == 0) && (hw_post != 0)))) && !((imm16_post == 0b1111111111111111))) {
                        return super::MovMovn32Movewide::decode(data, decoder);
                    }
                },
                // We always use the alias, regardless of its condition.
                FormatAliasGlobal::Always => {
                    return super::MovMovn32Movewide::decode(data, decoder);
                }
            }
            Some(pref) => match pref {
                FormatAliasInstruction::Never => {},
                FormatAliasInstruction::Recommended => {
                    if (!((((imm16_post == 0) && (hw_post != 0)))) && !((imm16_post == 0b1111111111111111))) {
                        return super::MovMovn32Movewide::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Preferred(alias) => {
                    match alias {
                        Movn32MovewideAliases::MovMovn32Movewide => {
                            if (!((((imm16_post == 0) && (hw_post != 0)))) && !((imm16_post == 0b1111111111111111))) {
                                return super::MovMovn32Movewide::decode(data, decoder);
                            }
                        }
                    };
                    if (!((((imm16_post == 0) && (hw_post != 0)))) && !((imm16_post == 0b1111111111111111))) {
                        return super::MovMovn32Movewide::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Always(alias) => {
                    match alias {
                        Movn32MovewideAliases::MovMovn32Movewide => return super::MovMovn32Movewide::decode(data, decoder),
                    }
                },
            }
        }

        // Operand values are computed from the base fields.
        let Rd_post = Rd;
        let op_0 = Register::aarch32(Rd_post, false)?;
        let imm16_post = imm16;
        let op_1 = imm16_post as u32;
        let hw_post = hw;
        let op_2 = match hw_post {
            0 => Extension::Lsl(0),
            1 => Extension::Lsl(16),
            _ => todo!(),
        };

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::MOVN_32_movewide)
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
        let imm16_pre = instr.op1().as_unsigned_immediate()? as u32;
        let hw_pre = match instr.op2().as_extension()? {
            Extension::Lsl(0) => 0,
            Extension::Lsl(16) => 1,
            _ => todo!(),
        };

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 31);
        let imm16_pre = imm16_pre;
        let imm16 = (imm16_pre & 65535);
        let hw_pre = hw_pre;
        let hw = (hw_pre & 3);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b00010010100000000000000000000000;
        instr |= (Rd & 31) << 0;
        instr |= (imm16 & 65535) << 5;
        instr |= (hw & 3) << 21;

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
        if let Operand::UnsignedImmediate(i) = op {
            if !(0..=65535).contains(i) {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        match op.as_extension()? {
                    Extension::Lsl(0) => {},
                    Extension::Lsl(16) => {},
                    _ => todo!(),
                }
                Ok(())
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.movn_32_movewide, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.movn_32_movewide, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.movn_32_movewide, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.movn_32_movewide, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.movn_32_movewide, instr, FormatterTextKind::NumSign)?;
        fmt.format_operand(output, &config.global, &config.instructions.movn_32_movewide, instr, 1)?;
        if instr.op2().as_extension()?.value() != 0 {
    fmt.format_punctuation(output, &config.global, &config.instructions.movn_32_movewide, instr, FormatterTextKind::Comma)?;
    fmt.format_operand(output, &config.global, &config.instructions.movn_32_movewide, instr, 2)?;
};
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Movn32Movewide`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Movn32MovewideAliases {
    MovMovn32Movewide,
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
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="2">hw</td>
/// <td style="text-align: center" colspan="16">imm16</td>
/// <td style="text-align: center" colspan="5">Rd</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2">opc</td>
/// <td style="text-align: center; border: none" colspan="6"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="16"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Movn64Movewide;

impl Movn64Movewide {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::MOVN
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let hw = (data >> 21) & 3;
        let hw_post = hw;
        let imm16 = (data >> 5) & 65535;
        let imm16_post = imm16;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        
        /// Checks are performed in case an alias should be used instead of the current encoding.
        match decoder.config.instructions.movn_64_movewide.aliases {
            // No alias configuration for this instruction, we default to the global one.
            None => match decoder.config.global.aliases {
                // We skip the alias checks and use the base encoding.
                FormatAliasGlobal::Never => {},
                // We go through each alias and their conditions, returning the first
                // one that matches.
                FormatAliasGlobal::Recommended => {
                    if !((((imm16_post == 0) && (hw_post != 0)))) {
                        return super::MovMovn64Movewide::decode(data, decoder);
                    }
                },
                // We always use the alias, regardless of its condition.
                FormatAliasGlobal::Always => {
                    return super::MovMovn64Movewide::decode(data, decoder);
                }
            }
            Some(pref) => match pref {
                FormatAliasInstruction::Never => {},
                FormatAliasInstruction::Recommended => {
                    if !((((imm16_post == 0) && (hw_post != 0)))) {
                        return super::MovMovn64Movewide::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Preferred(alias) => {
                    match alias {
                        Movn64MovewideAliases::MovMovn64Movewide => {
                            if !((((imm16_post == 0) && (hw_post != 0)))) {
                                return super::MovMovn64Movewide::decode(data, decoder);
                            }
                        }
                    };
                    if !((((imm16_post == 0) && (hw_post != 0)))) {
                        return super::MovMovn64Movewide::decode(data, decoder);
                    }
                },
                FormatAliasInstruction::Always(alias) => {
                    match alias {
                        Movn64MovewideAliases::MovMovn64Movewide => return super::MovMovn64Movewide::decode(data, decoder),
                    }
                },
            }
        }

        // Operand values are computed from the base fields.
        let Rd_post = Rd;
        let op_0 = Register::aarch64(Rd_post, false)?;
        let imm16_post = imm16;
        let op_1 = imm16_post as u32;
        let hw_post = hw;
        let op_2 = match hw_post {
            0 => Extension::Lsl(0),
            1 => Extension::Lsl(16),
            2 => Extension::Lsl(32),
            3 => Extension::Lsl(48),
            _ => todo!(),
        };

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::MOVN_64_movewide)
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
        let imm16_pre = instr.op1().as_unsigned_immediate()? as u32;
        let hw_pre = match instr.op2().as_extension()? {
            Extension::Lsl(0) => 0,
            Extension::Lsl(16) => 1,
            Extension::Lsl(32) => 2,
            Extension::Lsl(48) => 3,
            _ => todo!(),
        };

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 31);
        let imm16_pre = imm16_pre;
        let imm16 = (imm16_pre & 65535);
        let hw_pre = hw_pre;
        let hw = (hw_pre & 3);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b10010010100000000000000000000000;
        instr |= (Rd & 31) << 0;
        instr |= (imm16 & 65535) << 5;
        instr |= (hw & 3) << 21;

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
        if let Operand::UnsignedImmediate(i) = op {
            if !(0..=65535).contains(i) {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        match op.as_extension()? {
                    Extension::Lsl(0) => {},
                    Extension::Lsl(16) => {},
                    Extension::Lsl(32) => {},
                    Extension::Lsl(48) => {},
                    _ => todo!(),
                }
                Ok(())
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.movn_64_movewide, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.movn_64_movewide, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.movn_64_movewide, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.movn_64_movewide, instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.movn_64_movewide, instr, FormatterTextKind::NumSign)?;
        fmt.format_operand(output, &config.global, &config.instructions.movn_64_movewide, instr, 1)?;
        if instr.op2().as_extension()?.value() != 0 {
    fmt.format_punctuation(output, &config.global, &config.instructions.movn_64_movewide, instr, FormatterTextKind::Comma)?;
    fmt.format_operand(output, &config.global, &config.instructions.movn_64_movewide, instr, 2)?;
};
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Movn64Movewide`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Movn64MovewideAliases {
    MovMovn64Movewide,
}

