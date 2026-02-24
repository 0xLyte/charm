//! # LDRSH (register)
//!
//! Load Register Signed Halfword (register) calculates an address from a base register value and an offset register value, loads a halfword from memory, sign-extends it to form a 32-bit word, and writes it to a register. The offset register value can be shifted left by 0, 1, 2, or 3 bits. For information about memory accesses see *Memory accesses* .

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
// Iclass IclassLdrshRT1
// ---------------------------------------------------------------------------

/// Type that represents the IclassLdrshRT1 instruction class.
pub(crate) struct IclassLdrshRT1;

impl IclassLdrshRT1 {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let H = (data >> 9) & 1;
        let H_post = H;
        let field_15 = (data >> 12) & 15;
        let field_15_post = field_15;
        let Rn = (data >> 3) & 7;
        let Rn_post = Rn;
        let L = (data >> 11) & 1;
        let L_post = L;
        let Rt = (data >> 0) & 7;
        let Rt_post = Rt;
        let Rm = (data >> 6) & 7;
        let Rm_post = Rm;
        let B = (data >> 10) & 1;
        let B_post = B;


        return LdrshRT1::decode(data as u32, decoder);

        unreachable!()
    }
}

/// LDRSH T1 encoding.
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
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
/// <td style="text-align: center" colspan="3">Rm</td>
/// <td style="text-align: center" colspan="3">Rn</td>
/// <td style="text-align: center" colspan="3">Rt</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1">L</td>
/// <td style="text-align: center; border: none" colspan="1">B</td>
/// <td style="text-align: center; border: none" colspan="1">H</td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
///     </tr>
/// </table>
pub struct LdrshRT1;

impl LdrshRT1 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::LDRSH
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
        let Rm = (data >> 6) & 7;
        let Rm_post = Rm;
        let Rn = (data >> 3) & 7;
        let Rn_post = Rn;
        let Rt = (data >> 0) & 7;
        let Rt_post = Rt;
        
        // Compute the dependency values for the operands.
        let Rt_post = Rt;
        let Rn_post = Rn;
        let Rm_post = Rm;

        // Operand values are computed from the base fields and the dependencies.
        let op_0 = MnemonicCondition::Al;
        let op_1 = Register::decode(Rt_post)?;
        let op_2 = Register::decode(Rn_post)?;
        let op_3 = Register::decode(Rm_post)?;

        // Instruction creation from the operands.
        let mut instr = Instruction::builder(Code::LDRSH_r_T1)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .build();
        
        Ok(instr)
    }

    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        // Retrieve all operand values.
        let Rt_pre = instr.op1().as_register()?.encode();
        let Rn_pre = instr.op2().as_register()?.encode();
        let Rm_pre = instr.op3().as_register()?.encode();

        // Compute all instruction fields from the operand values.
        let Rt = (Rt_pre & 7);
        let Rn = (Rn_pre & 7);
        let Rm = (Rm_pre & 7);

        // Add all fields to the base instruction encoding.
        let mut instr: u32 = 0b0101111000000000;
        instr |= (Rt & 7) << 0;
        instr |= (Rn & 7) << 3;
        instr |= (Rm & 7) << 6;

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
        fmt.format_mnemonic(output, &config.global, &config.instructions.ldrsh_r_t1, &instr)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrsh_r_t1, &instr, 0)?;
        fmt.format_qualifier(output, &config.global, &config.instructions.ldrsh_r_t1, &instr, FormatterQualifier::Narrow, true, false)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t1, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrsh_r_t1, &instr, 1)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t1, &instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t1, &instr, FormatterTextKind::BracketLeft)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrsh_r_t1, &instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t1, &instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t1, &instr, FormatterTextKind::Plus)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrsh_r_t1, &instr, 3)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t1, &instr, FormatterTextKind::BracketRight)?;;
        Ok(())
    }
}

/// Type that represents alias identifiers for [`LdrshRT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum LdrshRT1Aliases {
    None,
}

/// Type that represents encoding identifiers for [`LdrshRT1`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum LdrshRT1Encodings {
    None
}

// ---------------------------------------------------------------------------
// Iclass IclassLdrshRT2
// ---------------------------------------------------------------------------

/// Type that represents the IclassLdrshRT2 instruction class.
pub(crate) struct IclassLdrshRT2;

impl IclassLdrshRT2 {
    /// Tries to decode the instruction in `data`.
    pub(crate) fn decode(data: u32, decoder: &mut Decoder) -> Result<Instruction> {
        let Rt = (data >> 12) & 15;
        let Rt_post = Rt;
        let size = (data >> 21) & 3;
        let size_post = size;
        let field_20 = (data >> 20) & 1;
        let field_20_post = field_20;
        let Rm = (data >> 0) & 15;
        let Rm_post = Rm;
        let field_28 = (data >> 25) & 15;
        let field_28_post = field_28;
        let field_31 = (data >> 29) & 7;
        let field_31_post = field_31;
        let Rn = (data >> 16) & 15;
        let Rn_post = Rn;
        let imm2 = (data >> 4) & 3;
        let imm2_post = imm2;
        let field_24 = (data >> 23) & 3;
        let field_24_post = field_24;
        let field_11 = (data >> 6) & 63;
        let field_11_post = field_11;


        return LdrshRT2::decode(data as u32, decoder);

        unreachable!()
    }
}

/// LDRSH T2 encoding.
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
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="1">1</td>
///          <td style="text-align: center; border-right: none" colspan="4">!= 1111</td>
///          <td style="text-align: center; border-right: none" colspan="4">!= 1111</td>
///          <td style="text-align: center; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
///          <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="2">imm2</td>
/// <td style="text-align: center" colspan="4">Rm</td>
///     </tr>
///     <tr>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="2">size</td>
/// <td style="text-align: center; border: none" colspan="1"></td>
/// <td style="text-align: center; border: none" colspan="4">Rn</td>
/// <td style="text-align: center; border: none" colspan="4">Rt</td>
/// <td style="text-align: center; border: none" colspan="6"></td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
///     </tr>
/// </table>
pub struct LdrshRT2;

impl LdrshRT2 {
    /// Returns the instruction mnemonic.
    pub fn mnemonic(instr: &Instruction) -> Mnemonic {
        match instr.encoding {
            Encoding::Alt1 => Mnemonic::LDRSH,
            Encoding::Alt2 => Mnemonic::LDRSH,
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
        let Rn = (data >> 16) & 15;
        let Rn_post = Rn;
        let Rt = (data >> 12) & 15;
        let Rt_post = Rt;
        let imm2 = (data >> 4) & 3;
        let imm2_post = imm2;
        let Rm = (data >> 0) & 15;
        let Rm_post = Rm;
        let imm2_post = imm2;
        let Rt_post = Rt;
        let Rn_post = Rn;
        let Rm_post = Rm;

        // Checks if preferred encodings have been configured.
        if let Some(encoding) = decoder.config.instructions.ldrsh_r_t2.encodings {
            match encoding {
                LdrshRT2Encodings::Alt2 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let Rt_post = Rt;
                    let op_1 = Register::decode(Rt_post)?;
                    let Rn_post = Rn;
                    let op_2 = Register::decode(Rn_post)?;
                    let Rm_post = Rm;
                    let op_3 = Register::decode(Rm_post)?;

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::LDRSH_r_T2, Encoding::Alt2)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .operand(3, op_3)?
                        .build();
                    
                    return Ok(instr);
                }
                LdrshRT2Encodings::Alt1 => {
                    // Operand values are computed from the base fields.
                    let op_0 = MnemonicCondition::Al;
                    let Rt_post = Rt;
                    let op_1 = Register::decode(Rt_post)?;
                    let Rn_post = Rn;
                    let op_2 = Register::decode(Rn_post)?;
                    let Rm_post = Rm;
                    let op_3 = Register::decode(Rm_post)?;
                    let imm2_post = imm2;
                    let op_4 = if imm2_post == 0 {
    Operand::None
} else {
    Operand::Shift(Shift::LSL(imm2_post))
};

                    // The instruction is then created from the operands.
                    let mut instr = Instruction::builder_multi(Code::LDRSH_r_T2, Encoding::Alt1)
                        .operand(0, op_0)?
                        .operand(1, op_1)?
                        .operand(2, op_2)?
                        .operand(3, op_3)?
                        .operand(4, op_4)?
                        .build();
                    
                    return Ok(instr);
                }
            }
        }
        
        if (imm2_post == 0) && ((Rt_post <= 7 && Rn_post <= 7 && Rm_post <= 7)) {
            // Operand values are computed from the base fields.
            let op_0 = MnemonicCondition::Al;
            let Rt_post = Rt;
            let op_1 = Register::decode(Rt_post)?;
            let Rn_post = Rn;
            let op_2 = Register::decode(Rn_post)?;
            let Rm_post = Rm;
            let op_3 = Register::decode(Rm_post)?;

            // The instruction is then created from the operands.
            let mut instr = Instruction::builder_multi(Code::LDRSH_r_T2, Encoding::Alt2)
                .operand(0, op_0)?
                .operand(1, op_1)?
                .operand(2, op_2)?
                .operand(3, op_3)?
                .build();
            
            return Ok(instr);
        }
        
        
        // Operand values are computed from the base fields.
        let op_0 = MnemonicCondition::Al;
        let Rt_post = Rt;
        let op_1 = Register::decode(Rt_post)?;
        let Rn_post = Rn;
        let op_2 = Register::decode(Rn_post)?;
        let Rm_post = Rm;
        let op_3 = Register::decode(Rm_post)?;
        let imm2_post = imm2;
        let op_4 = if imm2_post == 0 {
    Operand::None
} else {
    Operand::Shift(Shift::LSL(imm2_post))
};
        // The instruction is then created from the operands.
        let mut instr = Instruction::builder_multi(Code::LDRSH_r_T2, Encoding::Alt1)
            .operand(0, op_0)?
            .operand(1, op_1)?
            .operand(2, op_2)?
            .operand(3, op_3)?
            .operand(4, op_4)?
            .build();
        
        return Ok(instr);
        
        unreachable!()
    }

    /// Encodes the instruction into `buf`.
    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        match instr.encoding {
            Encoding::Alt2 => {
                // Retrieve all operand values.
                let Rt_pre = instr.op1().as_register()?.encode();
                let Rn_pre = instr.op2().as_register()?.encode();
                let Rm_pre = instr.op3().as_register()?.encode();

                // Compute all instruction fields from the operand values.
                let Rt = (Rt_pre & 15);
                let Rn = (Rn_pre & 15);
                let Rm = (Rm_pre & 15);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11111001001100000000000000000000;
                instr |= (Rt & 15) << 12;
                instr |= (Rn & 15) << 16;
                instr |= (Rm & 15) << 0;

                let instr_1 = (instr & 0xffff) as u16;
                let instr_2 = ((instr >> 16) & 0xffff) as u16;
                buf.extend(instr_2.to_le_bytes());
                buf.extend(instr_1.to_le_bytes());
                return Ok(4);
            }
            Encoding::Alt1 => {
                // Retrieve all operand values.
                let Rt_pre = instr.op1().as_register()?.encode();
                let Rn_pre = instr.op2().as_register()?.encode();
                let Rm_pre = instr.op3().as_register()?.encode();
                let imm2_pre = match instr.op4() {
    Operand::None => 0,
    Operand::Shift(Shift::LSL(value)) => *value,
    _ => todo!()
};

                // Compute all instruction fields from the operand values.
                let Rt = (Rt_pre & 15);
                let Rn = (Rn_pre & 15);
                let Rm = (Rm_pre & 15);
                let imm2_pre = imm2_pre;
                let imm2 = (imm2_pre & 3);

                // Add all field values to the base instruction encoding.
                let mut instr: u32 = 0b11111001001100000000000000000000;
                instr |= (Rt & 15) << 12;
                instr |= (Rn & 15) << 16;
                instr |= (Rm & 15) << 0;
                instr |= (imm2 & 3) << 4;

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
                if let Operand::None = op {
                    return Ok(())
                }
                if let Operand::Shift(Shift::LSL(_)) = op {
                    return Ok(())
                }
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
                fmt.format_mnemonic(output, &config.global, &config.instructions.ldrsh_r_t2, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterQualifier::Wide, true, true)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterTextKind::Space)?;
                fmt.format_operand(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, 1)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterTextKind::Comma)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterTextKind::BracketLeft)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterTextKind::Plus)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, 3)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterTextKind::BracketRight)?;;
                return Ok(());
            }
            Encoding::Alt1 => {
                fmt.format_mnemonic(output, &config.global, &config.instructions.ldrsh_r_t2, &instr)?;
                fmt.format_operand(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, 0)?;
                fmt.format_qualifier(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterQualifier::Wide, true, false)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterTextKind::Space)?;
                fmt.format_operand(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, 1)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterTextKind::Comma)?;
                fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterTextKind::BracketLeft)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, 2)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterTextKind::Comma)?;
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterTextKind::Plus)?;
        fmt.format_operand(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, 3)?;
        if !instr.op4().is_none() {
            fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterTextKind::Comma)?;
            fmt.format_operand(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, 4)?;
        };
        fmt.format_punctuation(output, &config.global, &config.instructions.ldrsh_r_t2, &instr, FormatterTextKind::BracketRight)?;;
                return Ok(());
            }
            _ => todo!()
        }
        unreachable!()
    }
}

/// Type that represents alias identifiers for [`LdrshRT2`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum LdrshRT2Aliases {
    None,
}

/// Type that represents encoding identifiers for [`LdrshRT2`].
#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum LdrshRT2Encodings {
    Alt2,
    Alt1,
}

