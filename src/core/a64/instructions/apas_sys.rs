//! # APAS
//!
//! This instruction associates a physical address space with a memory-mapped location that is protected by a memory-side physical address space filter.
//! 

#![allow(non_snake_case)]
#![allow(unused)]
use crate::*;
use crate::error::Result;
use super::super::formatter::*;
use super::super::instruction::*;
use super::super::operand::*;
use super::super::consts::*;
use super::super::config::*;
use super::super::decoder::*;

// ---------------------------------------------------------------------------
// Iclass IclassSysCrSysteminstrsAlias
// ---------------------------------------------------------------------------

pub(crate) struct IclassSysCrSysteminstrsAlias;

impl IclassSysCrSysteminstrsAlias {
    pub(crate) fn decode(data: u32, decoder: &Decoder) -> Result<Instruction> {
        let field_28 = (data >> 26) & 7;
        let CRn = (data >> 12) & 15;
        let op1 = (data >> 16) & 7;
        let field_31 = (data >> 29) & 7;
        let CRm = (data >> 8) & 15;
        let op2 = (data >> 5) & 7;
        let L = (data >> 21) & 1;
        let Rt = (data >> 0) & 31;
        let field_20 = (data >> 19) & 3;
        let field_25 = (data >> 22) & 15;


        return ApasSysCrSysteminstrs::decode(data as u32, decoder);

        unreachable!()
    }
}

/// None-bit encoding.
///
/// # Encoding
///
/// <table style="font-family: courier, monospace">
/// 	<tr>
/// 		<td style="border: none">31</td>
/// 		<td style="border: none">30</td>
/// 		<td style="border: none">29</td>
/// 		<td style="border: none">28</td>
/// 		<td style="border: none">27</td>
/// 		<td style="border: none">26</td>
/// 		<td style="border: none">25</td>
/// 		<td style="border: none">24</td>
/// 		<td style="border: none">23</td>
/// 		<td style="border: none">22</td>
/// 		<td style="border: none">21</td>
/// 		<td style="border: none">20</td>
/// 		<td style="border: none">19</td>
/// 		<td style="border: none">18</td>
/// 		<td style="border: none">17</td>
/// 		<td style="border: none">16</td>
/// 		<td style="border: none">15</td>
/// 		<td style="border: none">14</td>
/// 		<td style="border: none">13</td>
/// 		<td style="border: none">12</td>
/// 		<td style="border: none">11</td>
/// 		<td style="border: none">10</td>
/// 		<td style="border: none">9</td>
/// 		<td style="border: none">8</td>
/// 		<td style="border: none">7</td>
/// 		<td style="border: none">6</td>
/// 		<td style="border: none">5</td>
/// 		<td style="border: none">4</td>
/// 		<td style="border: none">3</td>
/// 		<td style="border: none">2</td>
/// 		<td style="border: none">1</td>
/// 		<td style="border: none">0</td>
/// 	</tr>
/// 	<tr>
/// 		 <td style="text-align: center; border-right: none" colspan="1">1</td>
/// 		 <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
/// 		 <td style="text-align: center; border-left: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-right: none" colspan="1">1</td>
/// 		 <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-left: none" colspan="1">1</td>
/// 		 <td style="text-align: center; border-right: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
/// 		 <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-left: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-right: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-right: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-left: none" colspan="1">1</td>
/// 		 <td style="text-align: center; border-right: none" colspan="1">1</td>
/// 		 <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
/// 		 <td style="text-align: center; border-left: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-right: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
/// 		 <td style="text-align: center; border-left: none; border-right: none" colspan="1">1</td>
/// 		 <td style="text-align: center; border-left: none" colspan="1">1</td>
/// 		 <td style="text-align: center; border-right: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-left: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-right: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-left: none; border-right: none" colspan="1">0</td>
/// 		 <td style="text-align: center; border-left: none" colspan="1">0</td>
/// <td style="text-align: center" colspan="5">Rt</td>
/// 	</tr>
/// 	<tr>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="3"></td>
/// <td style="text-align: center; border: none" colspan="4"></td>
/// <td style="text-align: center; border: none" colspan="1">L</td>
/// <td style="text-align: center; border: none" colspan="2"></td>
/// <td style="text-align: center; border: none" colspan="3">op1</td>
/// <td style="text-align: center; border: none" colspan="4">CRn</td>
/// <td style="text-align: center; border: none" colspan="4">CRm</td>
/// <td style="text-align: center; border: none" colspan="3">op2</td>
/// <td style="text-align: center; border: none" colspan="5"></td>
/// 	</tr>
/// </table>

pub struct ApasSysCrSysteminstrs;

impl ApasSysCrSysteminstrs {
    pub fn mnemonic(_instr: &Instruction) -> Mnemonic {
        Mnemonic::APAS
    }

    pub fn size(_instr: &Instruction) -> usize {
        4
    }

    pub fn decode(data: u32, decoder: &Decoder) -> Result<Instruction> {
        let Rt = (data >> 0) & 31;
        let Rt_post = Rt;
        let Rt_post = Rt;
        let op_0 = Register::aarch64(Rt_post, false)?;
        

        let instr = Instruction::builder(Code::APAS_SYS_CR_systeminstrs)
            .operand(0, op_0)?
            .build();
        Ok(instr)
    }

    pub fn encode(instr: &Instruction, buf: &mut Vec<u8>) -> Result<usize> {
        let Rt_pre = instr.op0().as_register()?.encode();
        let Rt = (Rt_pre & 31);
        let mut instr: u32 = 0b11010101000011100111000000000000;
        instr |= (Rt & 31) << 0;
        let bytes = instr.to_le_bytes();
        let len = bytes.len();
        buf.extend(bytes);
        Ok(len)
    }

    pub fn encode_block(instr: &mut Instruction, buf: &mut Vec<u8>, labels: &std::collections::HashMap<u64, u64>) -> Result<usize> {
        Self::encode(&instr, buf)
    }
    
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
    
    pub fn check_op1(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }
    
    pub fn check_op2(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }
    
    pub fn check_op3(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }
    
    pub fn check_op4(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }
    
    pub fn check_op5(instr: &Instruction, op: &Operand) -> Result<()> {
        todo!()
    }

    pub fn format(instr: &Instruction, fmt: &mut impl Formatter, output: &mut impl FormatterOutput, config: &Config) -> Result<()> {
        fmt.format_mnemonic(output, config, &instr)?;
        fmt.format_punctuation(output, config, &instr, FormatterTextKind::Space)?;
        fmt.format_operand(output, config, &instr, 0)?;
        Ok(())
    }
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Debug, Hash)]
pub enum ApasSysCrSysteminstrsAliases {
    None,
}

