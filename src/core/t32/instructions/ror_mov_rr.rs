//! # ROR (register)
//!
//! Rotate Right (register) provides the value of the contents of a register rotated by a variable number of bits. The bits that are rotated off the right end are inserted into the vacated bit positions on the left. The variable number of bits is read from the bottom byte of a register.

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
// Iclass IclassMovRrT1RorAlias
// ---------------------------------------------------------------------------

/// Type that represents the IclassMovRrT1RorAlias instruction class.
pub(crate) struct IclassMovRrT1RorAlias;

impl IclassMovRrT1RorAlias {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rs = (data >> 3) & 7;
        let Rs_post = Rs;
        let op = (data >> 6) & 15;
        let op_post = op;
        let field_15 = (data >> 10) & 63;
        let field_15_post = field_15;
        let Rdm = (data >> 0) & 7;
        let Rdm_post = Rdm;


        return RorMovRrT1Ror::decode(data as u32, decoder);

        unreachable!()
    }
}

/// ROR T1 encoding.
///
/// # Encoding
///
/// <table style="font-family: courier, monospace">
///     <tr>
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
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="3">Rs</td>
/// <td style="text-align: center" colspan="3">Rdm</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="6"></td>
/// <td style="text-align: center; border: none" colspan="4">op</td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
///     </tr>
/// </table>
pub struct RorMovRrT1Ror;

impl RorMovRrT1Ror {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::ROR
    }

    /// Returns the instruction condition information.
    pub fn condition(instr: &Instruction) -> ConditionalInstruction {
        ConditionalInstruction::Condition(0, false, false)
    }

    /// Returns the instruction size.
    pub fn size(_instr: &Instruction) -> usize {2}

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        // Fields are extracted from the input value.
        let Rs = (data >> 3) & 7;
        let Rs_post = Rs;
        let Rdm = (data >> 0) & 7;
        let Rdm_post = Rdm;
        
        // Compute the dependency values for the operands.
        let Rs_post = Rs;
        let Rdm_post = Rdm;

        // Operand values are computed from the base fields and the dependencies.
        let op_0 = MnemonicCondition::Al;
        let op_1 = Register::decode(Rdm_post)?;
        let op_2 = Register::decode(Rdm_post)?;
        let op_3 = Register::decode(Rs_post)?;

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::ROR_MOV_rr_T1_ROR)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .build();
        
        Ok(instr)
    }

    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let Rdm_pre = instr.op1().as_register()?.encode();
        let Rdm_pre = instr.op2().as_register()?.encode();
        let Rs_pre = instr.op3().as_register()?.encode();

        // Compute all instruction fields from the operand values.
        let Rdm = (Rdm_pre & 7);
        let Rdm = (Rdm_pre & 7);
        let Rs = (Rs_pre & 7);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b0100000111000000;
        instr |= (Rdm & 7) << 0;
        instr |= (Rdm & 7) << 0;
        instr |= (Rs & 7) << 3;

        let instr = instr as u16;
        buf.extend(instr.to_le_bytes());
        Ok(2)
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
            if !instr.op2().is_none() && instr.op2().as_register()? != r {
                todo!()
            }
            return Ok(())
        }
        todo!()
    }
    
    /// Verifies that operand #2 is valid.
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        
        if let Operand::Register(r) = op {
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
        fmt.format_mnemonic(output, &config.global, &config.instructions.ror_mov_rr_t1_ror, &instr)?;
        fmt.format_operand(output, &config.global, &config.instructions.ror_mov_rr_t1_ror, &instr, 0)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.ror_mov_rr_t1_ror, &instr, FormatterQualifier::Narrow, true, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ror_mov_rr_t1_ror, &instr, FormatterTextKind::Space)?;
        if !config.global.syntax.omit_src_dst_same_reg {
    fmt.format_operand(output, &config.global, &config.instructions.ror_mov_rr_t1_ror, &instr, 1)?;
    fmt.format_punctuation(output, &config.global, &config.instructions.ror_mov_rr_t1_ror, &instr, FormatterTextKind::Comma)?;
};
        fmt.format_operand(output, &config.global, &config.instructions.ror_mov_rr_t1_ror, &instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ror_mov_rr_t1_ror, &instr, FormatterTextKind::Comma)?;
        fmt.format_operand(output, &config.global, &config.instructions.ror_mov_rr_t1_ror, &instr, 3)?;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`RorMovRrT1Ror`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum RorMovRrT1RorAliases {
    None,
}

/// Type that represents encoding identifiers for [`RorMovRrT1Ror`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum RorMovRrT1RorEncodings {
    None
}

// ---------------------------------------------------------------------------
// Iclass IclassMovRrT2Alias
// ---------------------------------------------------------------------------

/// Type that represents the IclassMovRrT2Alias instruction class.
pub(crate) struct IclassMovRrT2Alias;

impl IclassMovRrT2Alias {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rm = (data >> 16) & 15;
        let Rm_post = Rm;
        let field_15 = (data >> 12) & 15;
        let field_15_post = field_15;
        let field_7 = (data >> 4) & 15;
        let field_7_post = field_7;
        let S = (data >> 20) & 1;
        let S_post = S;
        let Rs = (data >> 0) & 15;
        let Rs_post = Rs;
        let field_31 = (data >> 29) & 7;
        let field_31_post = field_31;
        let stype = (data >> 21) & 3;
        let stype_post = stype;
        let Rd = (data >> 8) & 15;
        let Rd_post = Rd;
        let field_23 = (data >> 23) & 1;
        let field_23_post = field_23;
        let field_28 = (data >> 24) & 31;
        let field_28_post = field_28;


        return RorMovRrT2::decode(data as u32, decoder);

        unreachable!()
    }
}

/// ROR T2 encoding.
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
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="4">Rm</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="4">Rd</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="4">Rs</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="2">stype</td>
/// <td style="text-align: center; border: none" colspan="1">S</td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
///     </tr>
/// </table>
pub struct RorMovRrT2;

impl RorMovRrT2 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(instr: &Instruction) -> Mnemonic {
        match instr.encoding {
            Encoding::Alt1 => Mnemonic::ROR,
            Encoding::Alt2 => Mnemonic::ROR,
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
            _ => todo!()
        }
    }

    /// Returns the instruction size.
    pub fn size(instr: &Instruction) -> usize {
        match instr.encoding {
            Encoding::Alt2 =>  4,
            Encoding::Alt1 =>  4,
            _ => todo!()
        }
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rm = (data >> 16) & 15;
        let Rm_post = Rm;
        let Rd = (data >> 8) & 15;
        let Rd_post = Rd;
        let Rs = (data >> 0) & 15;
        let Rs_post = Rs;
        let Rs_post = Rs;
        let Rd_post = Rd;
        let Rm_post = Rm;

        // Checks if preferred encodings have been configured.
        if let Some(encoding) = decoder.config.instructions.ror_mov_rr_t2.encodings {
            match encoding {
                RorMovRrT2Encodings::Alt2 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let Rd_post = Rd;
                    let op_1 = Register::decode(Rd_post)?;
                    let Rm_post = Rm;
                    let op_2 = Register::decode(Rm_post)?;
                    let Rs_post = Rs;
                    let op_3 = Register::decode(Rs_post)?;

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::ROR_MOV_rr_T2, Encoding::Alt2)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .operand(3, op_3)?
                        .build();
                    
                    return Ok(instr);
                }
                RorMovRrT2Encodings::Alt1 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let Rd_post = Rd;
                    let op_1 = Register::decode(Rd_post)?;
                    let Rm_post = Rm;
                    let op_2 = Register::decode(Rm_post)?;
                    let Rs_post = Rs;
                    let op_3 = Register::decode(Rs_post)?;

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::ROR_MOV_rr_T2, Encoding::Alt1)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .operand(3, op_3)?
                        .build();
                    
                    return Ok(instr);
                }
            }
        }
        
        if (!decoder.it_block.is_none()) && (Rd_post < 8) && (Rd == Rm) && (Rs_post < 8) {
            // Operand values are computed from the base fields.
            let op_0 = MnemonicCondition::Al;
            let Rd_post = Rd;
            let op_1 = Register::decode(Rd_post)?;
            let Rm_post = Rm;
            let op_2 = Register::decode(Rm_post)?;
            let Rs_post = Rs;
            let op_3 = Register::decode(Rs_post)?;

            // The instruction is then created from the operands.
            let mut instr = Instruction::builder_multi(Code::ROR_MOV_rr_T2, Encoding::Alt2)
                .operand(0, op_0)?
                .operand(1, op_1)?
                .operand(2, op_2)?
                .operand(3, op_3)?
                .build();
            
            return Ok(instr);
        }
        
        
        // Operand values are computed from the base fields.
        let op_0 = MnemonicCondition::Al;
        let Rd_post = Rd;
        let op_1 = Register::decode(Rd_post)?;
        let Rm_post = Rm;
        let op_2 = Register::decode(Rm_post)?;
        let Rs_post = Rs;
        let op_3 = Register::decode(Rs_post)?;
        // The instruction is then created from the operands.
        let mut instr = Instruction::builder_multi(Code::ROR_MOV_rr_T2, Encoding::Alt1)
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
            Encoding::Alt2 => {
                // Retrieve all operand values.
                let Rd_pre = instr.op1().as_register()?.encode();
                let Rm_pre = instr.op2().as_register()?.encode();
                let Rs_pre = instr.op3().as_register()?.encode();

                // Compute all instruction fields from the operand values.
                let Rd = (Rd_pre & 15);
                let Rm = (Rm_pre & 15);
                let Rs = (Rs_pre & 15);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11111010011000001111000000000000;
                instr |= (Rd & 15) << 8;
                instr |= (Rm & 15) << 16;
                instr |= (Rs & 15) << 0;

                let instr_1 = (instr & 0xffff) as u16;
                let instr_2 = ((instr >> 16) & 0xffff) as u16;
                buf.extend(instr_2.to_le_bytes());
                buf.extend(instr_1.to_le_bytes());
                return Ok(4);
            }
            Encoding::Alt1 => {
                // Retrieve all operand values.
                let Rd_pre = instr.op1().as_register()?.encode();
                let Rm_pre = instr.op2().as_register()?.encode();
                let Rs_pre = instr.op3().as_register()?.encode();

                // Compute all instruction fields from the operand values.
                let Rd = (Rd_pre & 15);
                let Rm = (Rm_pre & 15);
                let Rs = (Rs_pre & 15);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11111010011000001111000000000000;
                instr |= (Rd & 15) << 8;
                instr |= (Rm & 15) << 16;
                instr |= (Rs & 15) << 0;

                let instr_1 = (instr & 0xffff) as u16;
                let instr_2 = ((instr >> 16) & 0xffff) as u16;
                buf.extend(instr_2.to_le_bytes());
                buf.extend(instr_1.to_le_bytes());
                return Ok(4);
            }
            _ => todo!()
        }
        unreachable!()
    }

    /// Encode an instruction part of an instruction block into `buf`.
    pub fn encode_block(instr: &mut Instruction, buf: &mut Vec<u8>, labels: &std::collections::HashMap<u64, u64>) -> Result<usize> {
        match instr.encoding {
            Encoding::Alt2 => {
                Self::encode(instr, buf)
            }
            Encoding::Alt1 => {
                Self::encode(instr, buf)
            }
            _ => todo!()
        }
    }
    
    /// Verifies that operand #0 is valid.
    pub fn check_op0(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt2 => {
                if let Operand::MnemonicCondition(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt1 => {
                if let Operand::MnemonicCondition(r) = op {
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
            Encoding::Alt2 => {
                
                if let Operand::Register(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt1 => {
                
                if let Operand::Register(r) = op {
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
            Encoding::Alt2 => {
                
                if let Operand::Register(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt1 => {
                
                if let Operand::Register(r) = op {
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
            Encoding::Alt2 => {
                
                if let Operand::Register(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt1 => {
                
                if let Operand::Register(r) = op {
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
            Encoding::Alt2 => {
                todo!()
            }
            Encoding::Alt1 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #5 is valid.
    pub fn check_op5(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt2 => {
                todo!()
            }
            Encoding::Alt1 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }
    
    /// Verifies that operand #6 is valid.
    pub fn check_op6(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt2 => {
                todo!()
            }
            Encoding::Alt1 => {
                todo!()
            }
            _ => todo!()
        }
        unreachable!()
    }

    /// Formats the instruction.
    pub fn format(instr: &Instruction, fmt: &mut impl Formatter, output: &mut impl FormatterOutput, config: &Config) -> Result<()> {
        match instr.encoding {
            Encoding::Alt2 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, FormatterQualifier::Wide, true, true)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, FormatterTextKind::Space)?;
                if !instr.op1().is_none() {
    fmt.format_operand(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, 1)?;
    fmt.format_punctuation(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, FormatterTextKind::Comma)?;
};
                fmt.format_operand(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, 2)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, FormatterTextKind::Comma)?;
                fmt.format_operand(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, 3)?;
                return Ok(());
            }
            Encoding::Alt1 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, FormatterQualifier::Wide, true, false)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, FormatterTextKind::Space)?;
                if !instr.op1().is_none() {
    fmt.format_operand(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, 1)?;
    fmt.format_punctuation(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, FormatterTextKind::Comma)?;
};
                fmt.format_operand(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, 2)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, FormatterTextKind::Comma)?;
                fmt.format_operand(output, &config.global, &config.instructions.ror_mov_rr_t2, &instr, 3)?;
                return Ok(());
            }
            _ => todo!()
        }
        unreachable!()
    }
}

/// Type that represents alias identifiers for [`RorMovRrT2`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum RorMovRrT2Aliases {
    None,
}

/// Type that represents encoding identifiers for [`RorMovRrT2`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum RorMovRrT2Encodings {
    Alt2,
    Alt1,
}

