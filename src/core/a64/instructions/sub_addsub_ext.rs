//! # SUB (extended register)
//!
//! This instruction subtracts a sign or zero-extended register value, followed by an optional left shift amount, from a register value, and writes the result to the destination register. The argument that is extended from the `<Rm>` register can be a byte, halfword, word, or doubleword.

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
// Iclass IclassSub32AddsubExt
// ---------------------------------------------------------------------------

/// Type that represents the IclassSub32AddsubExt instruction class.
pub(crate) struct IclassSub32AddsubExt;

impl IclassSub32AddsubExt {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rm = (data >> 16) & 31;
        let Rm_post = Rm;
        let S = (data >> 29) & 1;
        let S_post = S;
        let imm3 = (data >> 10) & 7;
        let imm3_post = imm3;
        let op = (data >> 30) & 1;
        let op_post = op;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let field_21 = (data >> 21) & 1;
        let field_21_post = field_21;
        let option = (data >> 13) & 7;
        let option_post = option;
        let sf = (data >> 31) & 1;
        let sf_post = sf;
        let field_28 = (data >> 24) & 31;
        let field_28_post = field_28;
        let opt = (data >> 22) & 3;
        let opt_post = opt;


        if (sf_post == 0) {
            return Sub32AddsubExt::decode(data as u32, decoder);
        }

        if (sf_post == 1) {
            return Sub64AddsubExt::decode(data as u32, decoder);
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
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="5">Rm</td>
/// <td style="text-align: center" colspan="3">option</td>
/// <td style="text-align: center" colspan="3">imm3</td>
/// <td style="text-align: center" colspan="5">Rn</td>
/// <td style="text-align: center" colspan="5">Rd</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">op</td>
/// <td style="text-align: center; border: none" colspan="1">S</td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="2">opt</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Sub32AddsubExt;

impl Sub32AddsubExt {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::SUB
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
        let option = (data >> 13) & 7;
        let option_post = option;
        let imm3 = (data >> 10) & 7;
        let imm3_post = imm3;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        

        // Operand values are computed from the base fields.
        let Rd_post = Rd;
        let op_0 = Register::aarch32(Rd_post, true)?;
        let Rn_post = Rn;
        let op_1 = Register::aarch32(Rn_post, true)?;
        let Rm_post = Rm;
        let op_2 = Register::aarch32(Rm_post, false)?;
        let op_3 = match option {0 => Operand::Extension(Extension::Uxtb(imm3)),1 => Operand::Extension(Extension::Uxth(imm3)),2 => if Rd == 0b11111 || Rn == 0b11111 {
                    if imm3 == 0b000 {
                        Operand::None
                    } else {
                        Operand::Extension(Extension::Lsl(imm3))
                    }
                } else {
                    Operand::Extension(Extension::Uxtw(imm3))
                }3 => Operand::Extension(Extension::Uxtx(imm3)),4 => Operand::Extension(Extension::Sxtb(imm3)),5 => Operand::Extension(Extension::Sxth(imm3)),6 => Operand::Extension(Extension::Sxtw(imm3)),7 => Operand::Extension(Extension::Sxtx(imm3)),
            _ => todo!(),
        };

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::SUB_32_addsub_ext)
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
        let (option, imm3) = match instr.op3() {Operand::Extension(Extension::Uxtb(imm3)) => (0, *imm3),Operand::Extension(Extension::Uxth(imm3)) => (1, *imm3),Operand::None => (2, 0),
            Operand::Extension(Extension::Lsl(imm3)) => (2, *imm3),
            Operand::Extension(Extension::Uxtw(imm3)) => (2, *imm3),Operand::Extension(Extension::Uxtx(imm3)) => (3, *imm3),Operand::Extension(Extension::Sxtb(imm3)) => (4, *imm3),Operand::Extension(Extension::Sxth(imm3)) => (5, *imm3),Operand::Extension(Extension::Sxtw(imm3)) => (6, *imm3),Operand::Extension(Extension::Sxtx(imm3)) => (7, *imm3),
            _ => todo!(),
        };

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 31);
        let Rn = (Rn_pre & 31);
        let Rm = (Rm_pre & 31);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b01001011001000000000000000000000;
        instr |= (Rd & 31) << 0;
        instr |= (Rn & 31) << 5;
        instr |= (Rm & 31) << 16;
        instr |= (option & 7) << 13;
        instr |= (imm3 & 7) << 10;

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
            if *r == Register::WZR {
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
        if let Operand::None = op {
            return Ok(())
        }
        if let Operand::Extension(e) = op {
            let amount = e.value();
            if !(0..=4).contains(&amount) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.sub_32_addsub_ext, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sub_32_addsub_ext, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.sub_32_addsub_ext, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sub_32_addsub_ext, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.sub_32_addsub_ext, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sub_32_addsub_ext, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.sub_32_addsub_ext, instr, 2)?;
        if !instr.op3().is_none() {
    fmt.format_punctuation(output, &config.global, &config.instructions.sub_32_addsub_ext, instr, FormatterTextKind::Comma)?;
    fmt.format_operand(output, &config.global, &config.instructions.sub_32_addsub_ext, instr, 3)?;
};
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Sub32AddsubExt`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Sub32AddsubExtAliases {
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
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="5">Rm</td>
/// <td style="text-align: center" colspan="3">option</td>
/// <td style="text-align: center" colspan="3">imm3</td>
/// <td style="text-align: center" colspan="5">Rn</td>
/// <td style="text-align: center" colspan="5">Rd</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">op</td>
/// <td style="text-align: center; border: none" colspan="1">S</td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="2">opt</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
///     </tr>
/// </table>
pub struct Sub64AddsubExt;

impl Sub64AddsubExt {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::SUB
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
        let option = (data >> 13) & 7;
        let option_post = option;
        let imm3 = (data >> 10) & 7;
        let imm3_post = imm3;
        let Rn = (data >> 5) & 31;
        let Rn_post = Rn;
        let Rd = (data >> 0) & 31;
        let Rd_post = Rd;
        

        // Operand values are computed from the base fields.
        let Rd_post = Rd;
        let op_0 = Register::aarch64(Rd_post, true)?;
        let Rn_post = Rn;
        let op_1 = Register::aarch64(Rn_post, true)?;
        let Rm_post = Rm;
        let op_2 = match option {x if (x & 0b110) == 0b0 => Register::aarch32(Rm_post, false)?,2 => Register::aarch32(Rm_post, false)?,x if (x & 0b11) == 0b11 => Register::aarch64(Rm_post, false)?,x if (x & 0b110) == 0b100 => Register::aarch32(Rm_post, false)?,6 => Register::aarch32(Rm_post, false)?,
            _ => todo!(),
        };
        let op_3 = match option {0 => Operand::Extension(Extension::Uxtb(imm3)),1 => Operand::Extension(Extension::Uxth(imm3)),2 => Operand::Extension(Extension::Uxtw(imm3)),3 => if Rd == 0b11111 || Rn == 0b11111 {
                    if imm3 == 0b000 {
                        Operand::None
                    } else {
                        Operand::Extension(Extension::Lsl(imm3))
                    }
                } else {
                    Operand::Extension(Extension::Uxtx(imm3))
                }4 => Operand::Extension(Extension::Sxtb(imm3)),5 => Operand::Extension(Extension::Sxth(imm3)),6 => Operand::Extension(Extension::Sxtw(imm3)),7 => Operand::Extension(Extension::Sxtx(imm3)),
            _ => todo!(),
        };

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::SUB_64_addsub_ext)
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
        let (option, imm3) = match instr.op3() {Operand::Extension(Extension::Uxtb(imm3)) => (0, *imm3),Operand::Extension(Extension::Uxth(imm3)) => (1, *imm3),Operand::Extension(Extension::Uxtw(imm3)) => (2, *imm3),Operand::None => (3, 0),
            Operand::Extension(Extension::Lsl(imm3)) => (3, *imm3),
            Operand::Extension(Extension::Uxtx(imm3)) => (3, *imm3),Operand::Extension(Extension::Sxtb(imm3)) => (4, *imm3),Operand::Extension(Extension::Sxth(imm3)) => (5, *imm3),Operand::Extension(Extension::Sxtw(imm3)) => (6, *imm3),Operand::Extension(Extension::Sxtx(imm3)) => (7, *imm3),
            _ => todo!(),
        };

        // Compute all instruction fields from the operand values.
        let Rd = (Rd_pre & 31);
        let Rn = (Rn_pre & 31);
        let Rm = (Rm_pre & 31);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b11001011001000000000000000000000;
        instr |= (Rd & 31) << 0;
        instr |= (Rn & 31) << 5;
        instr |= (Rm & 31) << 16;
        instr |= (option & 7) << 13;
        instr |= (imm3 & 7) << 10;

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
            
            if *r == Register::XZR {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::Register(r) = op {
            if *r == Register::SP || *r == Register::WSP {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #3 is valid.
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        if let Operand::None = op {
            return Ok(())
        }
        if let Operand::Extension(e) = op {
            let amount = e.value();
            if !(0..=4).contains(&amount) {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.sub_64_addsub_ext, instr)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sub_64_addsub_ext, instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.sub_64_addsub_ext, instr, 0)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sub_64_addsub_ext, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.sub_64_addsub_ext, instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.sub_64_addsub_ext, instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.sub_64_addsub_ext, instr, 2)?;
        if !instr.op3().is_none() {
    fmt.format_punctuation(output, &config.global, &config.instructions.sub_64_addsub_ext, instr, FormatterTextKind::Comma)?;
    fmt.format_operand(output, &config.global, &config.instructions.sub_64_addsub_ext, instr, 3)?;
};
        Ok(())
    }
}

/// Type that represents alias identifiers for [`Sub64AddsubExt`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum Sub64AddsubExtAliases {
    None,
}

