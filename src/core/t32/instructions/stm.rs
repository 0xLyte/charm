//! # STM, STMIA, STMEA
//!
//! Store Multiple (Increment After, Empty Ascending) stores multiple registers to consecutive memory locations using an address from a base register. The consecutive memory locations start at this address, and the address just above the last of those locations can optionally be written back to the base register.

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
// Iclass IclassStmT1
// ---------------------------------------------------------------------------

/// Type that represents the IclassStmT1 instruction class.
pub(crate) struct IclassStmT1;

impl IclassStmT1 {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rn = (data >> 8) & 7;
        let Rn_post = Rn;
        let L = (data >> 11) & 1;
        let L_post = L;
        let register_list = (data >> 0) & 255;
        let register_list_post = register_list;
        let field_15 = (data >> 12) & 15;
        let field_15_post = field_15;


        return StmT1::decode(data as u32, decoder);

        unreachable!()
    }
}

/// STM T1 encoding.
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
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="3">Rn</td>
/// <td style="text-align: center" colspan="8">register_list</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1">L</td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="8"></td>
///     </tr>
/// </table>
pub struct StmT1;

impl StmT1 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(instr: &Instruction) -> Mnemonic {
        match instr.encoding {
            Encoding::Alt1 => Mnemonic::STM,
            Encoding::Alt2 => Mnemonic::STMEA,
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
            Encoding::Alt1 =>  2 ,
            Encoding::Alt2 =>  2 ,
            _ => todo!()
        }
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rn = (data >> 8) & 7;
        let Rn_post = Rn;
        let register_list = (data >> 0) & 255;
        let register_list_post = register_list;
        let Rn_post = Rn;
        let register_list_post = register_list;

        // Checks if preferred encodings have been configured.
        if let Some(encoding) = decoder.config.instructions.stm_t1.encodings {
            match encoding {
                StmT1Encodings::Alt1 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let Rn_post = Rn;
                    let op_1 = Register::decode(Rn_post)?;
                    let register_list_post = register_list;
                    let op_2 = RegisterList::decode(register_list_post);

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::STM_T1, Encoding::Alt1)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .build();
                    
                    return Ok(instr);
                }
                StmT1Encodings::Alt2 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let Rn_post = Rn;
                    let op_1 = Register::decode(Rn_post)?;
                    let register_list_post = register_list;
                    let op_2 = RegisterList::decode(register_list_post);

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::STM_T1, Encoding::Alt2)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .build();
                    
                    return Ok(instr);
                }
            }
        }
        
        // Operand values are computed from the base fields.
        let op_0 = MnemonicCondition::Al;
        let Rn_post = Rn;
        let op_1 = Register::decode(Rn_post)?;
        let register_list_post = register_list;
        let op_2 = RegisterList::decode(register_list_post);
        // The instruction is then created from the operands.
        let mut instr = Instruction::builder_multi(Code::STM_T1, Encoding::Alt1)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .build();
        
        return Ok(instr);
        
        // Operand values are computed from the base fields.
        let op_0 = MnemonicCondition::Al;
        let Rn_post = Rn;
        let op_1 = Register::decode(Rn_post)?;
        let register_list_post = register_list;
        let op_2 = RegisterList::decode(register_list_post);
        // The instruction is then created from the operands.
        let mut instr = Instruction::builder_multi(Code::STM_T1, Encoding::Alt2)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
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
                let register_list_pre = instr.op2().as_register_list()?.encode();

                // Compute all instruction fields from the operand values.
                let Rn = (Rn_pre & 7);
                let register_list = (register_list_pre & 255);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b1100000000000000;
                instr |= (Rn & 7) << 8;
                instr |= (register_list & 255) << 0;

                let instr = instr as u16;
                buf.extend(instr.to_le_bytes());
                return Ok(2);
            }
            Encoding::Alt2 => {
                // Retrieve all operand values.
                let Rn_pre = instr.op1().as_register()?.encode();
                let register_list_pre = instr.op2().as_register_list()?.encode();

                // Compute all instruction fields from the operand values.
                let Rn = (Rn_pre & 7);
                let register_list = (register_list_pre & 255);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b1100000000000000;
                instr |= (Rn & 7) << 8;
                instr |= (register_list & 255) << 0;

                let instr = instr as u16;
                buf.extend(instr.to_le_bytes());
                return Ok(2);
            }
            _ => todo!()
        }
        unreachable!()
    }

    /// Encode an instruction part of an instruction block into `buf`.
    pub fn encode_block(instr: &mut Instruction, buf: &mut Vec<u8>, labels: &std::collections::HashMap<u64, u64>) -> Result<usize> {
        match instr.encoding {
            Encoding::Alt1 => {
                Self::encode(instr, buf)
            }
            Encoding::Alt2 => {
                Self::encode(instr, buf)
            }
            _ => todo!()
        }
    }
    
    /// Verifies that operand #0 is valid.
    pub fn check_op0(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                if let Operand::MnemonicCondition(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt2 => {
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
            Encoding::Alt1 => {
                
                if let Operand::Register(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt2 => {
                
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
            Encoding::Alt1 => {
                if let Operand::RegisterList(_) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt2 => {
                if let Operand::RegisterList(_) = op {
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
                todo!()
            }
            Encoding::Alt2 => {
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
            _ => todo!()
        }
        unreachable!()
    }

    /// Formats the instruction.
    pub fn format(instr: &Instruction, fmt: &mut impl Formatter, output: &mut impl FormatterOutput, config: &Config) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.stm_t1, &instr)?;
                if !config.instructions.stm_t1.syntax.get_omit_address_mode(&config.global.syntax) {
    fmt.format_text(output, &config.global, &config.instructions.stm_t1, &instr, "ia")?;
};
                fmt.format_operand(output, &config.global, &config.instructions.stm_t1, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.stm_t1, &instr, FormatterQualifier::Narrow, true, false)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t1, &instr, FormatterTextKind::Space)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t1, &instr, 1)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t1, &instr, FormatterTextKind::ExclamationMark)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t1, &instr, FormatterTextKind::Comma)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t1, &instr, 2)?;
                return Ok(());
            }
            Encoding::Alt2 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.stm_t1, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t1, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.stm_t1, &instr, FormatterQualifier::Narrow, true, false)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t1, &instr, FormatterTextKind::Space)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t1, &instr, 1)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t1, &instr, FormatterTextKind::ExclamationMark)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t1, &instr, FormatterTextKind::Comma)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t1, &instr, 2)?;
                return Ok(());
            }
            _ => todo!()
        }
        unreachable!()
    }
}

/// Type that represents alias identifiers for [`StmT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum StmT1Aliases {
    None,
}

/// Type that represents encoding identifiers for [`StmT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum StmT1Encodings {
    Alt1,
    Alt2,
}

// ---------------------------------------------------------------------------
// Iclass IclassStmT2
// ---------------------------------------------------------------------------

/// Type that represents the IclassStmT2 instruction class.
pub(crate) struct IclassStmT2;

impl IclassStmT2 {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let field_22 = (data >> 22) & 1;
        let field_22_post = field_22;
        let field_28 = (data >> 25) & 15;
        let field_28_post = field_28;
        let opc = (data >> 23) & 3;
        let opc_post = opc;
        let field_31 = (data >> 29) & 7;
        let field_31_post = field_31;
        let Rn = (data >> 16) & 15;
        let Rn_post = Rn;
        let L = (data >> 20) & 1;
        let L_post = L;
        let P = (data >> 15) & 1;
        let P_post = P;
        let W = (data >> 21) & 1;
        let W_post = W;
        let M = (data >> 14) & 1;
        let M_post = M;
        let register_list = (data >> 0) & 16383;
        let register_list_post = register_list;


        return StmT2::decode(data as u32, decoder);

        unreachable!()
    }
}

/// STM T2 encoding.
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
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="1">W</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="4">Rn</td>
///          <td style="text-align: center; border-right: none" colspan="3">(0)</td>
/// <td style="text-align: center" colspan="1">M</td>
/// <td style="text-align: center" colspan="14">register_list</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="2">opc</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="1">L</td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1">P</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="14"></td>
///     </tr>
/// </table>
pub struct StmT2;

impl StmT2 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(instr: &Instruction) -> Mnemonic {
        match instr.encoding {
            Encoding::Alt1 => Mnemonic::STM,
            Encoding::Alt2 => Mnemonic::STMEA,
            Encoding::Alt3 => Mnemonic::STM,
            Encoding::Alt4 => Mnemonic::STMEA,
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
            Encoding::Alt4 => {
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
            Encoding::Alt4 =>  4,
            _ => todo!()
        }
    }

    /// Decodes the instruction in `data`.
    pub fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let W = (data >> 21) & 1;
        let W_post = W;
        let Rn = (data >> 16) & 15;
        let Rn_post = Rn;
        let M = (data >> 14) & 1;
        let M_post = M;
        let register_list = (data >> 0) & 16383;
        let register_list_post = register_list;
        let W_post = W;
        let Rn_post = Rn;
        let M_post = M;
        let M_register_list_post = (M << 14) | register_list;
        let register_list_post = register_list;

        // Checks if preferred encodings have been configured.
        if let Some(encoding) = decoder.config.instructions.stm_t2.encodings {
            match encoding {
                StmT2Encodings::Alt1 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let Rn_post = Rn;
                    let op_1 = Register::decode(Rn_post)?;
                    let W_post = W;
                    let op_2 = WriteBack::decode(W_post);
                    let M_register_list_post = (M << 14) | register_list;
                    let register_list_post = register_list;
                    let M_post = M;
                    let op_3 = RegisterList::decode((0 << 15) | (M_post << 14) | register_list_post);

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::STM_T2, Encoding::Alt1)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .operand(3, op_3)?
                        .build();
                    
                    return Ok(instr);
                }
                StmT2Encodings::Alt2 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let Rn_post = Rn;
                    let op_1 = Register::decode(Rn_post)?;
                    let W_post = W;
                    let op_2 = WriteBack::decode(W_post);
                    let M_register_list_post = (M << 14) | register_list;
                    let register_list_post = register_list;
                    let M_post = M;
                    let op_3 = RegisterList::decode((0 << 15) | (M_post << 14) | register_list_post);

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::STM_T2, Encoding::Alt2)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .operand(3, op_3)?
                        .build();
                    
                    return Ok(instr);
                }
                StmT2Encodings::Alt3 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let Rn_post = Rn;
                    let op_1 = Register::decode(Rn_post)?;
                    let W_post = W;
                    let op_2 = WriteBack::decode(W_post);
                    let M_register_list_post = (M << 14) | register_list;
                    let register_list_post = register_list;
                    let M_post = M;
                    let op_3 = RegisterList::decode((0 << 15) | (M_post << 14) | register_list_post);

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::STM_T2, Encoding::Alt3)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .operand(3, op_3)?
                        .build();
                    
                    return Ok(instr);
                }
                StmT2Encodings::Alt4 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let Rn_post = Rn;
                    let op_1 = Register::decode(Rn_post)?;
                    let W_post = W;
                    let op_2 = WriteBack::decode(W_post);
                    let M_register_list_post = (M << 14) | register_list;
                    let register_list_post = register_list;
                    let M_post = M;
                    let op_3 = RegisterList::decode((0 << 15) | (M_post << 14) | register_list_post);

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::STM_T2, Encoding::Alt4)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .operand(3, op_3)?
                        .build();
                    
                    return Ok(instr);
                }
            }
        }
        
        if ((Rn_post <= 7)) {
            // Operand values are computed from the base fields.
            let op_0 = MnemonicCondition::Al;
            let Rn_post = Rn;
            let op_1 = Register::decode(Rn_post)?;
            let W_post = W;
            let op_2 = WriteBack::decode(W_post);
            let M_register_list_post = (M << 14) | register_list;
            let register_list_post = register_list;
            let M_post = M;
            let op_3 = RegisterList::decode((0 << 15) | (M_post << 14) | register_list_post);

            // The instruction is then created from the operands.
            let mut instr = Instruction::builder_multi(Code::STM_T2, Encoding::Alt1)
                .operand(0, op_0)?
                .operand(1, op_1)?
                .operand(2, op_2)?
                .operand(3, op_3)?
                .build();
            
            return Ok(instr);
        }
        
        
        if ((Rn_post <= 7)) {
            // Operand values are computed from the base fields.
            let op_0 = MnemonicCondition::Al;
            let Rn_post = Rn;
            let op_1 = Register::decode(Rn_post)?;
            let W_post = W;
            let op_2 = WriteBack::decode(W_post);
            let M_register_list_post = (M << 14) | register_list;
            let register_list_post = register_list;
            let M_post = M;
            let op_3 = RegisterList::decode((0 << 15) | (M_post << 14) | register_list_post);

            // The instruction is then created from the operands.
            let mut instr = Instruction::builder_multi(Code::STM_T2, Encoding::Alt2)
                .operand(0, op_0)?
                .operand(1, op_1)?
                .operand(2, op_2)?
                .operand(3, op_3)?
                .build();
            
            return Ok(instr);
        }
        
        
        // Operand values are computed from the base fields.
        let op_0 = MnemonicCondition::Al;
        let Rn_post = Rn;
        let op_1 = Register::decode(Rn_post)?;
        let W_post = W;
        let op_2 = WriteBack::decode(W_post);
        let M_register_list_post = (M << 14) | register_list;
        let register_list_post = register_list;
        let M_post = M;
        let op_3 = RegisterList::decode((0 << 15) | (M_post << 14) | register_list_post);
        // The instruction is then created from the operands.
        let mut instr = Instruction::builder_multi(Code::STM_T2, Encoding::Alt3)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .build();
        
        return Ok(instr);
        
        // Operand values are computed from the base fields.
        let op_0 = MnemonicCondition::Al;
        let Rn_post = Rn;
        let op_1 = Register::decode(Rn_post)?;
        let W_post = W;
        let op_2 = WriteBack::decode(W_post);
        let M_register_list_post = (M << 14) | register_list;
        let register_list_post = register_list;
        let M_post = M;
        let op_3 = RegisterList::decode((0 << 15) | (M_post << 14) | register_list_post);
        // The instruction is then created from the operands.
        let mut instr = Instruction::builder_multi(Code::STM_T2, Encoding::Alt4)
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
                let W_pre = instr.op2().as_write_back()?.encode();
                let (_, M_pre, register_list_pre) = {
    let value = instr.op3().as_register_list()?.encode();
    ((value >> 15) & 1, (value >> 14) & 1, value & 0x3fff)
};

                // Compute all instruction fields from the operand values.
                let Rn = (Rn_pre & 15);
                let W = (W_pre & 1);
                let register_list = (register_list_pre & 16383);
                let M = (M_pre & 1);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11101000100000000000000000000000;
                instr |= (Rn & 15) << 16;
                instr |= (W & 1) << 21;
                instr |= (register_list & 16383) << 0;
                instr |= (M & 1) << 14;

                let instr_1 = (instr & 0xffff) as u16;
                let instr_2 = ((instr >> 16) & 0xffff) as u16;
                buf.extend(instr_2.to_le_bytes());
                buf.extend(instr_1.to_le_bytes());
                return Ok(4);
            }
            Encoding::Alt2 => {
                // Retrieve all operand values.
                let Rn_pre = instr.op1().as_register()?.encode();
                let W_pre = instr.op2().as_write_back()?.encode();
                let (_, M_pre, register_list_pre) = {
    let value = instr.op3().as_register_list()?.encode();
    ((value >> 15) & 1, (value >> 14) & 1, value & 0x3fff)
};

                // Compute all instruction fields from the operand values.
                let Rn = (Rn_pre & 15);
                let W = (W_pre & 1);
                let register_list = (register_list_pre & 16383);
                let M = (M_pre & 1);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11101000100000000000000000000000;
                instr |= (Rn & 15) << 16;
                instr |= (W & 1) << 21;
                instr |= (register_list & 16383) << 0;
                instr |= (M & 1) << 14;

                let instr_1 = (instr & 0xffff) as u16;
                let instr_2 = ((instr >> 16) & 0xffff) as u16;
                buf.extend(instr_2.to_le_bytes());
                buf.extend(instr_1.to_le_bytes());
                return Ok(4);
            }
            Encoding::Alt3 => {
                // Retrieve all operand values.
                let Rn_pre = instr.op1().as_register()?.encode();
                let W_pre = instr.op2().as_write_back()?.encode();
                let (_, M_pre, register_list_pre) = {
    let value = instr.op3().as_register_list()?.encode();
    ((value >> 15) & 1, (value >> 14) & 1, value & 0x3fff)
};

                // Compute all instruction fields from the operand values.
                let Rn = (Rn_pre & 15);
                let W = (W_pre & 1);
                let register_list = (register_list_pre & 16383);
                let M = (M_pre & 1);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11101000100000000000000000000000;
                instr |= (Rn & 15) << 16;
                instr |= (W & 1) << 21;
                instr |= (register_list & 16383) << 0;
                instr |= (M & 1) << 14;

                let instr_1 = (instr & 0xffff) as u16;
                let instr_2 = ((instr >> 16) & 0xffff) as u16;
                buf.extend(instr_2.to_le_bytes());
                buf.extend(instr_1.to_le_bytes());
                return Ok(4);
            }
            Encoding::Alt4 => {
                // Retrieve all operand values.
                let Rn_pre = instr.op1().as_register()?.encode();
                let W_pre = instr.op2().as_write_back()?.encode();
                let (_, M_pre, register_list_pre) = {
    let value = instr.op3().as_register_list()?.encode();
    ((value >> 15) & 1, (value >> 14) & 1, value & 0x3fff)
};

                // Compute all instruction fields from the operand values.
                let Rn = (Rn_pre & 15);
                let W = (W_pre & 1);
                let register_list = (register_list_pre & 16383);
                let M = (M_pre & 1);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11101000100000000000000000000000;
                instr |= (Rn & 15) << 16;
                instr |= (W & 1) << 21;
                instr |= (register_list & 16383) << 0;
                instr |= (M & 1) << 14;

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
            Encoding::Alt1 => {
                Self::encode(instr, buf)
            }
            Encoding::Alt2 => {
                Self::encode(instr, buf)
            }
            Encoding::Alt3 => {
                Self::encode(instr, buf)
            }
            Encoding::Alt4 => {
                Self::encode(instr, buf)
            }
            _ => todo!()
        }
    }
    
    /// Verifies that operand #0 is valid.
    pub fn check_op0(instr: &Instruction, op: &Operand) -> Result<()> {
        match instr.encoding {
            Encoding::Alt1 => {
                if let Operand::MnemonicCondition(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt2 => {
                if let Operand::MnemonicCondition(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt3 => {
                if let Operand::MnemonicCondition(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt4 => {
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
            Encoding::Alt1 => {
                
                if let Operand::Register(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt2 => {
                
                if let Operand::Register(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt3 => {
                
                if let Operand::Register(r) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt4 => {
                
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
            Encoding::Alt1 => {
                if let Operand::WriteBack(_) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt2 => {
                if let Operand::WriteBack(_) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt3 => {
                if let Operand::WriteBack(_) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt4 => {
                if let Operand::WriteBack(_) = op {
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
                if let Operand::RegisterList(_) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt2 => {
                if let Operand::RegisterList(_) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt3 => {
                if let Operand::RegisterList(_) = op {
                    return Ok(())
                }
                todo!()
            }
            Encoding::Alt4 => {
                if let Operand::RegisterList(_) = op {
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
            Encoding::Alt4 => {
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
            Encoding::Alt4 => {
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
            Encoding::Alt4 => {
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
                fmt.format_mnemonic(output, &config.global, &config.instructions.stm_t2, &instr)?;
                if !config.instructions.stm_t2.syntax.get_omit_address_mode(&config.global.syntax) {
    fmt.format_text(output, &config.global, &config.instructions.stm_t2, &instr, "ia")?;
};
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.stm_t2, &instr, FormatterQualifier::Wide, true, true)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t2, &instr, FormatterTextKind::Space)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 1)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 2)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t2, &instr, FormatterTextKind::Comma)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 3)?;
                return Ok(());
            }
            Encoding::Alt2 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.stm_t2, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.stm_t2, &instr, FormatterQualifier::Wide, true, true)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t2, &instr, FormatterTextKind::Space)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 1)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 2)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t2, &instr, FormatterTextKind::Comma)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 3)?;
                return Ok(());
            }
            Encoding::Alt3 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.stm_t2, &instr)?;
                if !config.instructions.stm_t2.syntax.get_omit_address_mode(&config.global.syntax) {
    fmt.format_text(output, &config.global, &config.instructions.stm_t2, &instr, "ia")?;
};
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.stm_t2, &instr, FormatterQualifier::Wide, true, false)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t2, &instr, FormatterTextKind::Space)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 1)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 2)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t2, &instr, FormatterTextKind::Comma)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 3)?;
                return Ok(());
            }
            Encoding::Alt4 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.stm_t2, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.stm_t2, &instr, FormatterQualifier::Wide, true, false)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t2, &instr, FormatterTextKind::Space)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 1)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 2)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.stm_t2, &instr, FormatterTextKind::Comma)?;
                fmt.format_operand(output, &config.global, &config.instructions.stm_t2, &instr, 3)?;
                return Ok(());
            }
            _ => todo!()
        }
        unreachable!()
    }
}

/// Type that represents alias identifiers for [`StmT2`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum StmT2Aliases {
    None,
}

/// Type that represents encoding identifiers for [`StmT2`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum StmT2Encodings {
    Alt1,
    Alt2,
    Alt3,
    Alt4,
}

