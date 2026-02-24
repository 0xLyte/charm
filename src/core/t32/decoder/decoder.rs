#![allow(non_snake_case)]
#![allow(unused)]
use crate::error::*;
use super::super::instructions::*;
use super::super::instruction::Instruction;
use super::super::decoder::Decoder;


pub fn decode(decoder: &mut Decoder) -> Result<Instruction> {
    let (bytes, decoder_data) = decoder.data.split_at(2);
    decoder.data = decoder_data;
    let data = u16::from_le_bytes(bytes.try_into().unwrap());

    let op0 = (data >> 13) & 7;
    let op1 = (data >> 11) & 3;
    match (op0, op1) {
        (0b111, 0b0) => {
            let imm11 = (data >> 0) & 2047;
            IclassBT2::decode(data as u32, decoder)
        }
        (0b111, op1) if op1 != 0b0 => {
            let (bytes, decoder_data) = decoder.data.split_at(2);
            decoder.data = decoder_data;
            let data = (u16::from_le_bytes(bytes.try_into().unwrap()) as u32) | ((data as u32) << 16);
            let op0 = (data >> 25) & 15;
            let op1 = (data >> 20) & 31;
            let op3 = (data >> 15) & 1;
            match (op0, op1, op3) {
                (0b1101, op1, _) if op1 & 0b11000 == 0b10000 => {
                    let op0 = (data >> 6) & 3;
                    match op0 {
                        0b0 => {
                            let op1 = (data >> 20) & 7;
                            let Rn = (data >> 16) & 15;
                            let Ra = (data >> 12) & 15;
                            let Rd = (data >> 8) & 15;
                            let op2 = (data >> 4) & 3;
                            let Rm = (data >> 0) & 15;
                            match (op1, Ra, op2) {
                                (0b0, 0b1111, 0b0) => {
                                    IclassMulT2::decode(data as u32, decoder)
                                }
                                (0b1, 0b1111, 0b0) => {
                                    IclassSmulbbT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1111, 0b1) => {
                                    IclassSmulbbT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1111, 0b10) => {
                                    IclassSmulbbT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1111, 0b11) => {
                                    IclassSmulbbT1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1111, 0b0) => {
                                    IclassSmuadT1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1111, 0b1) => {
                                    IclassSmuadT1::decode(data as u32, decoder)
                                }
                                (0b11, 0b1111, 0b0) => {
                                    IclassSmulwbT1::decode(data as u32, decoder)
                                }
                                (0b11, 0b1111, 0b1) => {
                                    IclassSmulwbT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1111, 0b0) => {
                                    IclassSmusdT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1111, 0b1) => {
                                    IclassSmusdT1::decode(data as u32, decoder)
                                }
                                (0b101, 0b1111, 0b0) => {
                                    IclassSmmulT1::decode(data as u32, decoder)
                                }
                                (0b101, 0b1111, 0b1) => {
                                    IclassSmmulT1::decode(data as u32, decoder)
                                }
                                (0b111, 0b1111, 0b0) => {
                                    IclassUsad8T1::decode(data as u32, decoder)
                                }
                                (0b0, Ra, 0b0) if Ra != 0b1111 => {
                                    IclassMlaT1::decode(data as u32, decoder)
                                }
                                (0b1, Ra, 0b0) if Ra != 0b1111 => {
                                    IclassSmlabbT1::decode(data as u32, decoder)
                                }
                                (0b1, Ra, 0b1) if Ra != 0b1111 => {
                                    IclassSmlabbT1::decode(data as u32, decoder)
                                }
                                (0b1, Ra, 0b10) if Ra != 0b1111 => {
                                    IclassSmlabbT1::decode(data as u32, decoder)
                                }
                                (0b1, Ra, 0b11) if Ra != 0b1111 => {
                                    IclassSmlabbT1::decode(data as u32, decoder)
                                }
                                (0b10, Ra, 0b0) if Ra != 0b1111 => {
                                    IclassSmladT1::decode(data as u32, decoder)
                                }
                                (0b10, Ra, 0b1) if Ra != 0b1111 => {
                                    IclassSmladT1::decode(data as u32, decoder)
                                }
                                (0b11, Ra, 0b0) if Ra != 0b1111 => {
                                    IclassSmlawbT1::decode(data as u32, decoder)
                                }
                                (0b11, Ra, 0b1) if Ra != 0b1111 => {
                                    IclassSmlawbT1::decode(data as u32, decoder)
                                }
                                (0b100, Ra, 0b0) if Ra != 0b1111 => {
                                    IclassSmlsdT1::decode(data as u32, decoder)
                                }
                                (0b100, Ra, 0b1) if Ra != 0b1111 => {
                                    IclassSmlsdT1::decode(data as u32, decoder)
                                }
                                (0b101, Ra, 0b0) if Ra != 0b1111 => {
                                    IclassSmmlaT1::decode(data as u32, decoder)
                                }
                                (0b101, Ra, 0b1) if Ra != 0b1111 => {
                                    IclassSmmlaT1::decode(data as u32, decoder)
                                }
                                (0b111, Ra, 0b0) if Ra != 0b1111 => {
                                    IclassUsada8T1::decode(data as u32, decoder)
                                }
                                (0b0, _, 0b1) => {
                                    IclassMlsT1::decode(data as u32, decoder)
                                }
                                (0b110, _, 0b0) => {
                                    IclassSmmlsT1::decode(data as u32, decoder)
                                }
                                (0b110, _, 0b1) => {
                                    IclassSmmlsT1::decode(data as u32, decoder)
                                }
                                (0b111, _, 0b1) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (op1, _, op2) if op1 != 0b1 && op2 & 0b10 == 0b10 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        op0 if op0 != 0b0 => {
                            unreachable!("unallocated")}
                        _ => todo!(),
                    }}
                (0b1101, op1, _) if op1 & 0b11000 == 0b11000 => {
                    let op1 = (data >> 20) & 7;
                    match op1 {
                        op1 if op1 & 0b101 == 0b001 => {
                            let op1 = (data >> 20) & 7;
                            let Rn = (data >> 16) & 15;
                            let Ra = (data >> 12) & 15;
                            let Rd = (data >> 8) & 15;
                            let op2 = (data >> 4) & 15;
                            let Rm = (data >> 0) & 15;
                            match (op1, op2) {
                                (0b1, 0b1111) => {
                                    IclassSdivT1::decode(data as u32, decoder)
                                }
                                (0b11, 0b1111) => {
                                    IclassUdivT1::decode(data as u32, decoder)
                                }
                                (op1, op2) if op1 & 0b101 == 0b001 && op2 != 0b1111 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        op1 if op1 & 0b101 != 0b001 => {
                            let op1 = (data >> 20) & 7;
                            let Rn = (data >> 16) & 15;
                            let RdLo = (data >> 12) & 15;
                            let RdHi = (data >> 8) & 15;
                            let op2 = (data >> 4) & 15;
                            let Rm = (data >> 0) & 15;
                            match (op1, op2) {
                                (0b0, 0b00) => {
                                    IclassSmullT1::decode(data as u32, decoder)
                                }
                                (0b10, 0b00) => {
                                    IclassUmullT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b00) => {
                                    IclassSmlalT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1000) => {
                                    IclassSmlalbbT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1001) => {
                                    IclassSmlalbbT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1010) => {
                                    IclassSmlalbbT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1011) => {
                                    IclassSmlalbbT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1100) => {
                                    IclassSmlaldT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1101) => {
                                    IclassSmlaldT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b101, 0b1100) => {
                                    IclassSmlsldT1::decode(data as u32, decoder)
                                }
                                (0b101, 0b1101) => {
                                    IclassSmlsldT1::decode(data as u32, decoder)
                                }
                                (0b110, 0b00) => {
                                    IclassUmlalT1::decode(data as u32, decoder)
                                }
                                (0b110, 0b110) => {
                                    IclassUmaalT1::decode(data as u32, decoder)
                                }
                                (0b101, op2) if op2 & 0b1110 == 0b1110 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b101, op2) if op2 & 0b1100 == 0b1000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b100, op2) if op2 & 0b111 == 0b110 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (op1, op2) if op1 & 0b110 == 0b110 && op2 & 0b1000 == 0b1000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (op1, 0b101) if op1 & 0b101 == 0b101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (op1, op2) if op1 & 0b101 == 0b101 && op2 & 0b1110 == 0b0110 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (op1, op2) if op1 & 0b101 == 0b100 && op2 & 0b1101 == 0b0101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (op1, op2) if op1 & 0b101 == 0b000 && op2 & 0b1100 != 0b0000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (op1, op2) if op1 & 0b101 == 0b101 && op2 & 0b1100 == 0b0000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (op1, 0b100) if op1 & 0b100 == 0b100 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (op1, 0b10) if op1 & 0b1 == 0b0 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (op1, op2) if op1 & 0b1 == 0b0 && op2 & 0b1101 == 0b0001 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                (0b1100, op1, _) if op1 & 0b10001 == 0b10000 => {
                    let op0 = (data >> 23) & 1;
                    let op1 = (data >> 10) & 3;
                    match (op0, op1) {
                        (0b1, 0b11) => {
                            let D = (data >> 22) & 1;
                            let L = (data >> 21) & 1;
                            let Rn = (data >> 16) & 15;
                            let Vd = (data >> 12) & 15;
                            let N = (data >> 8) & 3;
                            let size = (data >> 6) & 3;
                            let T = (data >> 5) & 1;
                            let a = (data >> 4) & 1;
                            let Rm = (data >> 0) & 15;
                            match (L, N, a, Rm) {
                                (0b1, 0b10, 0b0, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b0, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b0, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b1, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, _, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, _, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, _, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, _, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b11, _, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b11, _, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, _, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, _, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b11, _, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, _, _, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b1, op1) if op1 != 0b11 => {
                            let D = (data >> 22) & 1;
                            let L = (data >> 21) & 1;
                            let Rn = (data >> 16) & 15;
                            let Vd = (data >> 12) & 15;
                            let size = (data >> 10) & 3;
                            let N = (data >> 8) & 3;
                            let index_align = (data >> 4) & 15;
                            let Rm = (data >> 0) & 15;
                            match (L, size, N, Rm) {
                                (0b0, 0b0, 0b0, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b0, 0b0, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b0, 0b1, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b0, 0b1, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b0, 0b10, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b0, 0b10, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b0, 0b11, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b0, 0b11, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, 0b0, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, 0b0, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, 0b1, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, 0b1, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, 0b10, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, 0b10, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, 0b11, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, 0b11, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, 0b0, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, 0b0, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, 0b1, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, 0b1, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, 0b10, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, 0b10, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, 0b11, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, 0b11, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, 0b0, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, 0b0, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, 0b1, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, 0b1, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, 0b10, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, 0b10, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, 0b11, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, 0b11, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, 0b0, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, 0b0, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, 0b1, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, 0b1, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, 0b10, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, 0b10, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, 0b11, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, 0b11, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b0, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b0, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b1, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b1, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b10, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b10, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b11, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b11, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b0, 0b0, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b0, 0b1, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b0, 0b10, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b0, 0b11, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, 0b0, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, 0b1, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, 0b10, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, 0b11, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, 0b0, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, 0b1, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, 0b10, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, 0b11, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, 0b0, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, 0b1, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, 0b10, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, 0b11, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, 0b0, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, 0b1, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, 0b10, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1, 0b11, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b0, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b1, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b10, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b11, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b0, _) => {
                            let D = (data >> 22) & 1;
                            let L = (data >> 21) & 1;
                            let Rn = (data >> 16) & 15;
                            let Vd = (data >> 12) & 15;
                            let itype = (data >> 8) & 15;
                            let size = (data >> 6) & 3;
                            let align = (data >> 4) & 3;
                            let Rm = (data >> 0) & 15;
                            match (L, itype, Rm) {
                                (0b0, 0b10, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b11, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b11, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b110, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b110, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b111, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b111, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1010, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1010, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b11, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b11, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b110, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b110, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b111, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b111, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1010, 0b1101) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1010, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b10, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b11, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b110, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b111, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1010, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b10, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b11, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b110, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b111, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b1010, Rm) if Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, itype, 0b1101) if itype & 0b1110 == 0b0000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, itype, 0b1111) if itype & 0b1110 == 0b0000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, itype, 0b1101) if itype & 0b1110 == 0b0100 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, itype, 0b1111) if itype & 0b1110 == 0b0100 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, itype, 0b1101) if itype & 0b1110 == 0b1000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, itype, 0b1111) if itype & 0b1110 == 0b1000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, itype, 0b1101) if itype & 0b1110 == 0b0000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, itype, 0b1111) if itype & 0b1110 == 0b0000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, itype, 0b1101) if itype & 0b1110 == 0b0100 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, itype, 0b1111) if itype & 0b1110 == 0b0100 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, itype, 0b1101) if itype & 0b1110 == 0b1000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, itype, 0b1111) if itype & 0b1110 == 0b1000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, itype, Rm) if itype & 0b1110 == 0b0000 && Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, itype, Rm) if itype & 0b1110 == 0b0100 && Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, itype, Rm) if itype & 0b1110 == 0b1000 && Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, itype, Rm) if itype & 0b1110 == 0b0000 && Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, itype, Rm) if itype & 0b1110 == 0b0100 && Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, itype, Rm) if itype & 0b1110 == 0b1000 && Rm & 0b1101 != 0b1101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, 0b1011, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, itype, _) if itype & 0b1100 == 0b1100 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                (0b1100, op1, _) if op1 & 0b10001 != 0b10000 => {
                    let op0 = (data >> 23) & 3;
                    let op1 = (data >> 20) & 1;
                    let op2 = (data >> 16) & 15;
                    let op3 = (data >> 6) & 63;
                    match (op0, op1, op2, op3) {
                        (0b10, 0b1, op2, 0b0000) if op2 != 0b1111 => {
                            let size = (data >> 21) & 3;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let imm2 = (data >> 4) & 3;
                            let Rm = (data >> 0) & 15;
                            match (size, Rt) {
                                (0b0, 0b1111) => {
                                    IclassPliRT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, Rt) if Rt != 0b1111 => {
                                    IclassLdrsbRT2::decode(data as u32, decoder)
                                }
                                (0b1, Rt) if Rt != 0b1111 => {
                                    IclassLdrshRT2::decode(data as u32, decoder)
                                }
                                (size, _) if size & 0b10 == 0b10 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b10, 0b1, op2, 0b0001) if op2 != 0b1111 => {
                            unreachable!("unallocated")}
                        (0b10, 0b1, op2, op3) if op2 != 0b1111 && op3 & 0b111110 == 0b000010 => {
                            unreachable!("unallocated")}
                        (0b10, 0b1, op2, op3) if op2 != 0b1111 && op3 & 0b111100 == 0b000100 => {
                            unreachable!("unallocated")}
                        (0b10, 0b1, op2, op3) if op2 != 0b1111 && op3 & 0b111100 == 0b110000 => {
                            let size = (data >> 21) & 3;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let imm8 = (data >> 0) & 255;
                            match (size, Rt) {
                                (0b0, 0b1111) => {
                                    IclassPliIT2::decode(data as u32, decoder)
                                }
                                (0b1, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, Rt) if Rt != 0b1111 => {
                                    IclassLdrsbIT2Off::decode(data as u32, decoder)
                                }
                                (0b1, Rt) if Rt != 0b1111 => {
                                    IclassLdrshIT2Off::decode(data as u32, decoder)
                                }
                                (size, _) if size & 0b10 == 0b10 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b10, 0b1, op2, op3) if op2 != 0b1111 && op3 & 0b111100 == 0b111000 => {
                            let size = (data >> 21) & 3;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let imm8 = (data >> 0) & 255;
                            match size {
                                0b0 => {
                                    IclassLdrsbtT1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassLdrshtT1::decode(data as u32, decoder)
                                }
                                size if size & 0b10 == 0b10 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b10, 0b1, op2, op3) if op2 != 0b1111 && op3 & 0b111000 == 0b001000 => {
                            unreachable!("unallocated")}
                        (0b10, 0b1, op2, op3) if op2 != 0b1111 && op3 & 0b110100 == 0b100000 => {
                            unreachable!("unallocated")}
                        (0b10, 0b1, op2, op3) if op2 != 0b1111 && op3 & 0b110100 == 0b100100 => {
                            let size = (data >> 21) & 3;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let U = (data >> 9) & 1;
                            let imm8 = (data >> 0) & 255;
                            match size {
                                0b0 => {
                                    IclassLdrsbIT2Off::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassLdrshIT2Off::decode(data as u32, decoder)
                                }
                                size if size & 0b10 == 0b10 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b10, 0b1, op2, op3) if op2 != 0b1111 && op3 & 0b110100 == 0b110100 => {
                            let size = (data >> 21) & 3;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let U = (data >> 9) & 1;
                            let imm8 = (data >> 0) & 255;
                            match size {
                                0b0 => {
                                    IclassLdrsbIT2Off::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassLdrshIT2Off::decode(data as u32, decoder)
                                }
                                size if size & 0b10 == 0b10 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b10, 0b1, op2, op3) if op2 != 0b1111 && op3 & 0b110000 == 0b010000 => {
                            unreachable!("unallocated")}
                        (0b11, 0b1, op2, _) if op2 != 0b1111 => {
                            let size = (data >> 21) & 3;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let imm12 = (data >> 0) & 4095;
                            match (size, Rt) {
                                (0b0, 0b1111) => {
                                    IclassPliIT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, Rt) if Rt != 0b1111 => {
                                    IclassLdrsbIT1::decode(data as u32, decoder)
                                }
                                (0b1, Rt) if Rt != 0b1111 => {
                                    IclassLdrshIT1::decode(data as u32, decoder)
                                }
                                (size, _) if size & 0b10 == 0b10 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b0, _, op2, 0b0000) if op2 != 0b1111 => {
                            let size = (data >> 21) & 3;
                            let L = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let imm2 = (data >> 4) & 3;
                            let Rm = (data >> 0) & 15;
                            match (size, L, Rt) {
                                (0b0, 0b1, 0b1111) => {
                                    IclassPldRT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b1111) => {
                                    IclassPldRT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, Rt) if Rt != 0b1111 => {
                                    IclassLdrbRT2::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, Rt) if Rt != 0b1111 => {
                                    IclassLdrhRT2::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, _) => {
                                    IclassStrbRT2::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, _) => {
                                    IclassStrhRT2::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, _) => {
                                    IclassStrRT2::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, _) => {
                                    IclassLdrRT2::decode(data as u32, decoder)
                                }
                                (0b11, _, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b0, _, op2, 0b0001) if op2 != 0b1111 => {
                            unreachable!("unallocated")}
                        (0b0, _, op2, op3) if op2 != 0b1111 && op3 & 0b111110 == 0b000010 => {
                            unreachable!("unallocated")}
                        (0b0, _, op2, op3) if op2 != 0b1111 && op3 & 0b111100 == 0b000100 => {
                            unreachable!("unallocated")}
                        (0b0, _, op2, op3) if op2 != 0b1111 && op3 & 0b111100 == 0b110000 => {
                            let size = (data >> 21) & 3;
                            let L = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let imm8 = (data >> 0) & 255;
                            match (size, L, Rt) {
                                (0b0, 0b1, 0b1111) => {
                                    IclassPldIT2::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b1111) => {
                                    IclassPldIT2::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, Rt) if Rt != 0b1111 => {
                                    IclassLdrbIT3Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, Rt) if Rt != 0b1111 => {
                                    IclassLdrhIT3Off::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, _) => {
                                    IclassStrbIT3Offn::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, _) => {
                                    IclassStrhIT3Offn::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, _) => {
                                    IclassStrIT4Off::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, _) => {
                                    IclassLdrIT4Off::decode(data as u32, decoder)
                                }
                                (0b11, _, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b0, _, op2, op3) if op2 != 0b1111 && op3 & 0b111100 == 0b111000 => {
                            let size = (data >> 21) & 3;
                            let L = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let imm8 = (data >> 0) & 255;
                            match (size, L) {
                                (0b0, 0b0) => {
                                    IclassStrbtT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1) => {
                                    IclassLdrbtT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0) => {
                                    IclassStrhtT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1) => {
                                    IclassLdrhtT1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0) => {
                                    IclassStrtT1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1) => {
                                    IclassLdrtT1::decode(data as u32, decoder)
                                }
                                (0b11, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b0, _, op2, op3) if op2 != 0b1111 && op3 & 0b111000 == 0b001000 => {
                            unreachable!("unallocated")}
                        (0b0, _, op2, op3) if op2 != 0b1111 && op3 & 0b110100 == 0b100000 => {
                            unreachable!("unallocated")}
                        (0b0, _, op2, op3) if op2 != 0b1111 && op3 & 0b110100 == 0b100100 => {
                            let size = (data >> 21) & 3;
                            let L = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let U = (data >> 9) & 1;
                            let imm8 = (data >> 0) & 255;
                            match (size, L) {
                                (0b0, 0b0) => {
                                    IclassStrbIT3Offn::decode(data as u32, decoder)
                                }
                                (0b0, 0b1) => {
                                    IclassLdrbIT3Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b0) => {
                                    IclassStrhIT3Offn::decode(data as u32, decoder)
                                }
                                (0b1, 0b1) => {
                                    IclassLdrhIT3Off::decode(data as u32, decoder)
                                }
                                (0b10, 0b0) => {
                                    IclassStrIT4Off::decode(data as u32, decoder)
                                }
                                (0b10, 0b1) => {
                                    IclassLdrIT4Off::decode(data as u32, decoder)
                                }
                                (0b11, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b0, _, op2, op3) if op2 != 0b1111 && op3 & 0b110100 == 0b110100 => {
                            let size = (data >> 21) & 3;
                            let L = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let U = (data >> 9) & 1;
                            let imm8 = (data >> 0) & 255;
                            match (size, L) {
                                (0b0, 0b0) => {
                                    IclassStrbIT3Offn::decode(data as u32, decoder)
                                }
                                (0b0, 0b1) => {
                                    IclassLdrbIT3Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b0) => {
                                    IclassStrhIT3Offn::decode(data as u32, decoder)
                                }
                                (0b1, 0b1) => {
                                    IclassLdrhIT3Off::decode(data as u32, decoder)
                                }
                                (0b10, 0b0) => {
                                    IclassStrIT4Off::decode(data as u32, decoder)
                                }
                                (0b10, 0b1) => {
                                    IclassLdrIT4Off::decode(data as u32, decoder)
                                }
                                (0b11, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b0, _, op2, op3) if op2 != 0b1111 && op3 & 0b110000 == 0b010000 => {
                            unreachable!("unallocated")}
                        (0b1, _, op2, _) if op2 != 0b1111 => {
                            let size = (data >> 21) & 3;
                            let L = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let imm12 = (data >> 0) & 4095;
                            match (size, L, Rt) {
                                (0b0, 0b1, 0b1111) => {
                                    IclassPldIT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b1111) => {
                                    IclassPldIT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, Rt) if Rt != 0b1111 => {
                                    IclassLdrbIT2::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, Rt) if Rt != 0b1111 => {
                                    IclassLdrhIT2::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, _) => {
                                    IclassStrbIT2::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, _) => {
                                    IclassStrhIT2::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, _) => {
                                    IclassStrIT3::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, _) => {
                                    IclassLdrIT3::decode(data as u32, decoder)
                                }
                                (0b11, _, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (op0, 0b1, 0b1111, _) if op0 & 0b10 == 0b10 => {
                            let U = (data >> 23) & 1;
                            let size = (data >> 21) & 3;
                            let Rt = (data >> 12) & 15;
                            let imm12 = (data >> 0) & 4095;
                            match (size, Rt) {
                                (0b0, 0b1111) => {
                                    IclassPliIT3::decode(data as u32, decoder)
                                }
                                (0b1, 0b1111) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, Rt) if Rt != 0b1111 => {
                                    IclassLdrsbLT1::decode(data as u32, decoder)
                                }
                                (0b1, Rt) if Rt != 0b1111 => {
                                    IclassLdrshLT1::decode(data as u32, decoder)
                                }
                                (size, _) if size & 0b10 == 0b10 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (op0, _, 0b1111, _) if op0 & 0b10 == 0b00 => {
                            let U = (data >> 23) & 1;
                            let size = (data >> 21) & 3;
                            let L = (data >> 20) & 1;
                            let Rt = (data >> 12) & 15;
                            let imm12 = (data >> 0) & 4095;
                            match (size, L, Rt) {
                                (0b0, 0b1, Rt) if Rt != 0b1111 => {
                                    IclassLdrbLT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, Rt) if Rt != 0b1111 => {
                                    IclassLdrhLT1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, _) => {
                                    IclassLdrLT1::decode(data as u32, decoder)
                                }
                                (0b11, 0b1, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (size, 0b1, 0b1111) if size & 0b10 == 0b00 => {
                                    IclassPldLT1::decode(data as u32, decoder)
                                }
                                (_, 0b0, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                (0b1101, op1, _) if op1 & 0b10000 == 0b00000 => {
                    let op0 = (data >> 23) & 1;
                    let op1 = (data >> 12) & 15;
                    let op2 = (data >> 4) & 15;
                    match (op0, op1, op2) {
                        (0b0, 0b1111, 0b00) => {
                            let stype = (data >> 21) & 3;
                            let S = (data >> 20) & 1;
                            let Rm = (data >> 16) & 15;
                            let Rd = (data >> 8) & 15;
                            let Rs = (data >> 0) & 15;
                            match S {
                                0b0 => {
                                    IclassMovsRrT2::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassMovsRrT2::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b0, 0b1111, 0b01) => {
                            unreachable!("unallocated")}
                        (0b0, 0b1111, op2) if op2 & 0b1110 == 0b0010 => {
                            unreachable!("unallocated")}
                        (0b0, 0b1111, op2) if op2 & 0b1100 == 0b0100 => {
                            unreachable!("unallocated")}
                        (0b1, 0b1111, op2) if op2 & 0b1100 == 0b1000 => {
                            let op1 = (data >> 20) & 7;
                            let Rn = (data >> 16) & 15;
                            let Rd = (data >> 8) & 15;
                            let op2 = (data >> 4) & 3;
                            let Rm = (data >> 0) & 15;
                            match (op1, op2) {
                                (0b0, 0b0) => {
                                    IclassQaddT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1) => {
                                    IclassQdaddT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b10) => {
                                    IclassQsubT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b11) => {
                                    IclassQdsubT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0) => {
                                    IclassRevT2::decode(data as u32, decoder)
                                }
                                (0b1, 0b1) => {
                                    IclassRev16T2::decode(data as u32, decoder)
                                }
                                (0b1, 0b10) => {
                                    IclassRbitT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b11) => {
                                    IclassRevshT2::decode(data as u32, decoder)
                                }
                                (0b10, 0b0) => {
                                    IclassSelT1::decode(data as u32, decoder)
                                }
                                (0b11, 0b0) => {
                                    IclassClzT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b0) => {
                                    IclassCrc32bT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1) => {
                                    IclassCrc32bT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b10) => {
                                    IclassCrc32bT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b11) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b101, 0b0) => {
                                    IclassCrc32cbT1::decode(data as u32, decoder)
                                }
                                (0b101, 0b1) => {
                                    IclassCrc32cbT1::decode(data as u32, decoder)
                                }
                                (0b101, 0b10) => {
                                    IclassCrc32cbT1::decode(data as u32, decoder)
                                }
                                (0b101, 0b11) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (op1, op2) if op1 & 0b110 == 0b010 && op2 != 0b0 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (op1, _) if op1 & 0b110 == 0b110 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b1, 0b1111, op2) if op2 & 0b1100 == 0b1100 => {
                            unreachable!("unallocated")}
                        (0b0, 0b1111, op2) if op2 & 0b1000 == 0b1000 => {
                            let op1 = (data >> 21) & 3;
                            let U = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rd = (data >> 8) & 15;
                            let rotate = (data >> 4) & 3;
                            let Rm = (data >> 0) & 15;
                            match (op1, U, Rn) {
                                (0b0, 0b0, 0b1111) => {
                                    IclassSxthT2::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b1111) => {
                                    IclassUxthT2::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b1111) => {
                                    IclassSxtb16T1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b1111) => {
                                    IclassUxtb16T1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, 0b1111) => {
                                    IclassSxtbT2::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, 0b1111) => {
                                    IclassUxtbT2::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, Rn) if Rn != 0b1111 => {
                                    IclassSxtahT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, Rn) if Rn != 0b1111 => {
                                    IclassUxtahT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, Rn) if Rn != 0b1111 => {
                                    IclassSxtab16T1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, Rn) if Rn != 0b1111 => {
                                    IclassUxtab16T1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, Rn) if Rn != 0b1111 => {
                                    IclassSxtabT1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, Rn) if Rn != 0b1111 => {
                                    IclassUxtabT1::decode(data as u32, decoder)
                                }
                                (0b11, _, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b1, 0b1111, op2) if op2 & 0b1000 == 0b0000 => {
                            let op1 = (data >> 20) & 7;
                            let Rn = (data >> 16) & 15;
                            let Rd = (data >> 8) & 15;
                            let U = (data >> 6) & 1;
                            let H = (data >> 5) & 1;
                            let S = (data >> 4) & 1;
                            let Rm = (data >> 0) & 15;
                            match (op1, U, H, S) {
                                (0b0, 0b0, 0b0, 0b0) => {
                                    IclassSadd8T1::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, 0b0, 0b1) => {
                                    IclassQadd8T1::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, 0b1, 0b0) => {
                                    IclassShadd8T1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b0, 0b0) => {
                                    IclassUadd8T1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b0, 0b1) => {
                                    IclassUqadd8T1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b1, 0b0) => {
                                    IclassUhadd8T1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b0, 0b0) => {
                                    IclassSadd16T1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b0, 0b1) => {
                                    IclassQadd16T1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b1, 0b0) => {
                                    IclassShadd16T1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b0, 0b0) => {
                                    IclassUadd16T1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b0, 0b1) => {
                                    IclassUqadd16T1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b1, 0b0) => {
                                    IclassUhadd16T1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, 0b0, 0b0) => {
                                    IclassSasxT1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, 0b0, 0b1) => {
                                    IclassQasxT1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, 0b1, 0b0) => {
                                    IclassShasxT1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, 0b0, 0b0) => {
                                    IclassUasxT1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, 0b0, 0b1) => {
                                    IclassUqasxT1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, 0b1, 0b0) => {
                                    IclassUhasxT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b0, 0b0, 0b0) => {
                                    IclassSsub8T1::decode(data as u32, decoder)
                                }
                                (0b100, 0b0, 0b0, 0b1) => {
                                    IclassQsub8T1::decode(data as u32, decoder)
                                }
                                (0b100, 0b0, 0b1, 0b0) => {
                                    IclassShsub8T1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1, 0b0, 0b0) => {
                                    IclassUsub8T1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1, 0b0, 0b1) => {
                                    IclassUqsub8T1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1, 0b1, 0b0) => {
                                    IclassUhsub8T1::decode(data as u32, decoder)
                                }
                                (0b101, 0b0, 0b0, 0b0) => {
                                    IclassSsub16T1::decode(data as u32, decoder)
                                }
                                (0b101, 0b0, 0b0, 0b1) => {
                                    IclassQsub16T1::decode(data as u32, decoder)
                                }
                                (0b101, 0b0, 0b1, 0b0) => {
                                    IclassShsub16T1::decode(data as u32, decoder)
                                }
                                (0b101, 0b1, 0b0, 0b0) => {
                                    IclassUsub16T1::decode(data as u32, decoder)
                                }
                                (0b101, 0b1, 0b0, 0b1) => {
                                    IclassUqsub16T1::decode(data as u32, decoder)
                                }
                                (0b101, 0b1, 0b1, 0b0) => {
                                    IclassUhsub16T1::decode(data as u32, decoder)
                                }
                                (0b110, 0b0, 0b0, 0b0) => {
                                    IclassSsaxT1::decode(data as u32, decoder)
                                }
                                (0b110, 0b0, 0b0, 0b1) => {
                                    IclassQsaxT1::decode(data as u32, decoder)
                                }
                                (0b110, 0b0, 0b1, 0b0) => {
                                    IclassShsaxT1::decode(data as u32, decoder)
                                }
                                (0b110, 0b1, 0b0, 0b0) => {
                                    IclassUsaxT1::decode(data as u32, decoder)
                                }
                                (0b110, 0b1, 0b0, 0b1) => {
                                    IclassUqsaxT1::decode(data as u32, decoder)
                                }
                                (0b110, 0b1, 0b1, 0b0) => {
                                    IclassUhsaxT1::decode(data as u32, decoder)
                                }
                                (op1, _, 0b1, 0b1) if op1 & 0b11 != 0b11 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (op1, _, _, _) if op1 & 0b11 == 0b11 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (_, op1, _) if op1 != 0b1111 => {
                            unreachable!("unallocated")}
                        _ => todo!(),
                    }}
                (0b100, op1, _) if op1 & 0b100 == 0b000 => {
                    let opc = (data >> 23) & 3;
                    let W = (data >> 21) & 1;
                    let L = (data >> 20) & 1;
                    let Rn = (data >> 16) & 15;
                    let P = (data >> 15) & 1;
                    let M = (data >> 14) & 1;
                    let register_list = (data >> 0) & 16383;
                    match (opc, L) {
                        (0b0, 0b0) => {
                            IclassSrsT1As::decode(data as u32, decoder)
                        }
                        (0b0, 0b1) => {
                            IclassRfeT1As::decode(data as u32, decoder)
                        }
                        (0b1, 0b0) => {
                            IclassStmT2::decode(data as u32, decoder)
                        }
                        (0b1, 0b1) => {
                            IclassLdmT2::decode(data as u32, decoder)
                        }
                        (0b10, 0b0) => {
                            IclassStmdbT1::decode(data as u32, decoder)
                        }
                        (0b10, 0b1) => {
                            IclassLdmdbT1::decode(data as u32, decoder)
                        }
                        (0b11, 0b0) => {
                            IclassSrsT2As::decode(data as u32, decoder)
                        }
                        (0b11, 0b1) => {
                            IclassRfeT2As::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                (0b100, op1, _) if op1 & 0b100 == 0b100 => {
                    let op0 = (data >> 21) & 15;
                    let op1 = (data >> 20) & 1;
                    let op2 = (data >> 16) & 15;
                    let op3 = (data >> 5) & 7;
                    match (op0, op1, op2, op3) {
                        (0b110, 0b1, _, 0b0) => {
                            let Rn = (data >> 16) & 15;
                            let H = (data >> 4) & 1;
                            let Rm = (data >> 0) & 15;
                            match H {
                                0b0 => {
                                    IclassTbbT1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassTbbT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b110, 0b1, _, 0b1) => {
                            unreachable!("unallocated")}
                        (0b110, 0b0, _, op3) if op3 & 0b110 == 0b000 => {
                            unreachable!("unallocated")}
                        (0b110, _, _, op3) if op3 & 0b110 == 0b010 => {
                            let L = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let Rt2 = (data >> 8) & 15;
                            let sz = (data >> 4) & 3;
                            let Rd = (data >> 0) & 15;
                            match (L, sz) {
                                (0b0, 0b0) => {
                                    IclassStrexbT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1) => {
                                    IclassStrexhT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b11) => {
                                    IclassStrexdT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0) => {
                                    IclassLdrexbT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1) => {
                                    IclassLdrexhT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b11) => {
                                    IclassLdrexdT1::decode(data as u32, decoder)
                                }
                                (_, 0b10) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b110, _, _, op3) if op3 & 0b100 == 0b100 => {
                            let L = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let Rt2 = (data >> 8) & 15;
                            let op = (data >> 6) & 1;
                            let sz = (data >> 4) & 3;
                            let Rd = (data >> 0) & 15;
                            match (L, op, sz) {
                                (0b0, 0b0, 0b0) => {
                                    IclassStlbT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, 0b1) => {
                                    IclassStlhT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, 0b10) => {
                                    IclassStlT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b0) => {
                                    IclassStlexbT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b1) => {
                                    IclassStlexhT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b10) => {
                                    IclassStlexT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b11) => {
                                    IclassStlexdT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b0) => {
                                    IclassLdabT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b1) => {
                                    IclassLdahT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b10) => {
                                    IclassLdaT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b0) => {
                                    IclassLdaexbT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b1) => {
                                    IclassLdaexhT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b10) => {
                                    IclassLdaexT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b11) => {
                                    IclassLdaexdT1::decode(data as u32, decoder)
                                }
                                (_, 0b0, 0b11) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b10, _, _, _) => {
                            let L = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let Rd = (data >> 8) & 15;
                            let imm8 = (data >> 0) & 255;
                            match L {
                                0b0 => {
                                    IclassStrexT1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassLdrexT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (op0, _, 0b1111, _) if op0 & 0b1011 == 0b0011 => {
                            let P = (data >> 24) & 1;
                            let U = (data >> 23) & 1;
                            let W = (data >> 21) & 1;
                            let L = (data >> 20) & 1;
                            let Rt = (data >> 12) & 15;
                            let Rt2 = (data >> 8) & 15;
                            let imm8 = (data >> 0) & 255;
                            match L {
                                0b0 => {
                                    Err(DecoderError::Unknown)?
                                }
                                0b1 => {
                                    IclassLdrdLT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (op0, _, op2, _) if op0 & 0b1011 == 0b0011 && op2 != 0b1111 => {
                            let U = (data >> 23) & 1;
                            let L = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let Rt2 = (data >> 8) & 15;
                            let imm8 = (data >> 0) & 255;
                            match L {
                                0b0 => {
                                    IclassStrdIT1Off::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassLdrdIT1Off::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (op0, _, op2, _) if op0 & 0b1011 == 0b1010 && op2 != 0b1111 => {
                            let U = (data >> 23) & 1;
                            let L = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let Rt2 = (data >> 8) & 15;
                            let imm8 = (data >> 0) & 255;
                            match L {
                                0b0 => {
                                    IclassStrdIT1Off::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassLdrdIT1Off::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (op0, _, op2, _) if op0 & 0b1011 == 0b1011 && op2 != 0b1111 => {
                            let U = (data >> 23) & 1;
                            let L = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let Rt2 = (data >> 8) & 15;
                            let imm8 = (data >> 0) & 255;
                            match L {
                                0b0 => {
                                    IclassStrdIT1Off::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassLdrdIT1Off::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (op0, _, 0b1111, _) if op0 & 0b1010 == 0b1010 => {
                            let P = (data >> 24) & 1;
                            let U = (data >> 23) & 1;
                            let W = (data >> 21) & 1;
                            let L = (data >> 20) & 1;
                            let Rt = (data >> 12) & 15;
                            let Rt2 = (data >> 8) & 15;
                            let imm8 = (data >> 0) & 255;
                            match L {
                                0b0 => {
                                    Err(DecoderError::Unknown)?
                                }
                                0b1 => {
                                    IclassLdrdLT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                (0b101, _, _) => {
                    let op1 = (data >> 21) & 15;
                    let S = (data >> 20) & 1;
                    let Rn = (data >> 16) & 15;
                    let imm3 = (data >> 12) & 7;
                    let Rd = (data >> 8) & 15;
                    let imm2 = (data >> 6) & 3;
                    let stype = (data >> 4) & 3;
                    let Rm = (data >> 0) & 15;
                    match (op1, S, Rn, imm3, Rd, imm2, stype) {
                        (0b1000, 0b1, 0b1101, _, Rd, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 && Rd != 0b1111 => {
                            IclassAddSpRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b1000, 0b1, 0b1101, _, Rd, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 && Rd != 0b1111 => {
                            IclassAddSpRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b1101, 0b1, 0b1101, _, Rd, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 && Rd != 0b1111 => {
                            IclassSubSpRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b1101, 0b1, 0b1101, _, Rd, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 && Rd != 0b1111 => {
                            IclassSubSpRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b10, 0b0, 0b1111, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassMovRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b10, 0b0, 0b1111, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassMovRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b10, 0b1, 0b1111, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassMovRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b10, 0b1, 0b1111, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassMovRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b11, 0b0, 0b1111, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassMvnRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b11, 0b0, 0b1111, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassMvnRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b11, 0b1, 0b1111, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassMvnRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b11, 0b1, 0b1111, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassMvnRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b1000, 0b0, 0b1101, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassAddSpRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b1000, 0b0, 0b1101, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassAddSpRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b1101, 0b0, 0b1101, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassSubSpRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b1101, 0b0, 0b1101, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassSubSpRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b1000, 0b1, Rn, _, Rd, _, _) if Rn != 0b1101 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 && Rd != 0b1111 => {
                            IclassAddRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b1000, 0b1, Rn, _, Rd, _, _) if Rn != 0b1101 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 && Rd != 0b1111 => {
                            IclassAddRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b1101, 0b1, Rn, _, Rd, _, _) if Rn != 0b1101 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 && Rd != 0b1111 => {
                            IclassSubRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b1101, 0b1, Rn, _, Rd, _, _) if Rn != 0b1101 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 && Rd != 0b1111 => {
                            IclassSubRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b10, 0b0, Rn, _, _, _, _) if Rn != 0b1111 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassOrrRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b10, 0b0, Rn, _, _, _, _) if Rn != 0b1111 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassOrrRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b10, 0b1, Rn, _, _, _, _) if Rn != 0b1111 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassOrrRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b10, 0b1, Rn, _, _, _, _) if Rn != 0b1111 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassOrrRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b11, 0b0, Rn, _, _, _, _) if Rn != 0b1111 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassOrnRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b11, 0b0, Rn, _, _, _, _) if Rn != 0b1111 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassOrnRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b11, 0b1, Rn, _, _, _, _) if Rn != 0b1111 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassOrnRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b11, 0b1, Rn, _, _, _, _) if Rn != 0b1111 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassOrnRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b1000, 0b0, Rn, _, _, _, _) if Rn != 0b1101 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassAddRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b1000, 0b0, Rn, _, _, _, _) if Rn != 0b1101 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassAddRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b1101, 0b0, Rn, _, _, _, _) if Rn != 0b1101 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassSubRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b1101, 0b0, Rn, _, _, _, _) if Rn != 0b1101 && ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassSubRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b00, 0b1, _, _, 0b1111, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassTstRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b00, 0b1, _, _, 0b1111, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassTstRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b100, 0b1, _, _, 0b1111, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassTeqRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b100, 0b1, _, _, 0b1111, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassTeqRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b1000, 0b1, _, _, 0b1111, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassCmnRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b1000, 0b1, _, _, 0b1111, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassCmnRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b1101, 0b1, _, _, 0b1111, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassCmpRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b1101, 0b1, _, _, 0b1111, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassCmpRT3Rrx::decode(data as u32, decoder)
                        }
                        (0b00, 0b1, _, _, Rd, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 && Rd != 0b1111 => {
                            IclassAndRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b00, 0b1, _, _, Rd, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 && Rd != 0b1111 => {
                            IclassAndRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b100, 0b1, _, _, Rd, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 && Rd != 0b1111 => {
                            IclassEorRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b100, 0b1, _, _, Rd, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 && Rd != 0b1111 => {
                            IclassEorRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b00, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassAndRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b00, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassAndRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b01, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassBicRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b01, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassBicRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b01, 0b1, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassBicRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b01, 0b1, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassBicRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b100, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassEorRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b100, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassEorRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b110, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) & 0b1 == 0b1 => {
                            Err(DecoderError::Unknown)?
                        }
                        (0b110, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) & 0b11 == 0b00 => {
                            IclassPkhbtT1::decode(data as u32, decoder)
                        }
                        (0b110, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) & 0b11 == 0b10 => {
                            IclassPkhbtT1::decode(data as u32, decoder)
                        }
                        (0b110, 0b1, _, _, _, _, _) => {
                            Err(DecoderError::Unknown)?
                        }
                        (0b1010, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassAdcRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b1010, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassAdcRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b1010, 0b1, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassAdcRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b1010, 0b1, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassAdcRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b1011, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassSbcRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b1011, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassSbcRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b1011, 0b1, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassSbcRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b1011, 0b1, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassSbcRT2Rrx::decode(data as u32, decoder)
                        }
                        (0b1110, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassRsbRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b1110, 0b0, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassRsbRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b1110, 0b1, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) == 0b00011 => {
                            IclassRsbRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b1110, 0b1, _, _, _, _, _) if ((imm3 << 4) | (imm2 << 2) | (stype << 0)) != 0b11 => {
                            IclassRsbRT1Rrx::decode(data as u32, decoder)
                        }
                        (0b1001, _, _, _, _, _, _) => {
                            Err(DecoderError::Unknown)?
                        }
                        (0b1100, _, _, _, _, _, _) => {
                            Err(DecoderError::Unknown)?
                        }
                        (0b1111, _, _, _, _, _, _) => {
                            Err(DecoderError::Unknown)?
                        }
                        (op1, _, _, _, _, _, _) if op1 & 0b1101 == 0b0101 => {
                            Err(DecoderError::Unknown)?
                        }
                        _ => todo!(),
                    }}
                (op0, op1, 0b0) if op0 & 0b1101 == 0b1001 && op1 & 0b1 == 0b0 => {
                    let op0 = (data >> 24) & 1;
                    let op1 = (data >> 21) & 3;
                    match (op0, op1) {
                        (0b0, 0b10) => {
                            let i = (data >> 26) & 1;
                            let o1 = (data >> 23) & 1;
                            let imm4 = (data >> 16) & 15;
                            let imm3 = (data >> 12) & 7;
                            let Rd = (data >> 8) & 15;
                            let imm8 = (data >> 0) & 255;
                            match o1 {
                                0b0 => {
                                    IclassMovIT3::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassMovtT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b0, 0b11) => {
                            unreachable!("unallocated")}
                        (0b0, op1) if op1 & 0b10 == 0b00 => {
                            let i = (data >> 26) & 1;
                            let o1 = (data >> 23) & 1;
                            let o2 = (data >> 21) & 1;
                            let Rn = (data >> 16) & 15;
                            let imm3 = (data >> 12) & 7;
                            let Rd = (data >> 8) & 15;
                            let imm8 = (data >> 0) & 255;
                            match (o1, o2, Rn) {
                                (0b0, 0b0, 0b1101) => {
                                    IclassAddSpIT4::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, 0b1111) => {
                                    IclassAdrT3::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b1101) => {
                                    IclassSubSpIT3::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b1111) => {
                                    IclassAdrT2::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, Rn) if Rn & 0b1101 != 0b1101 => {
                                    IclassAddIT4::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, Rn) if Rn & 0b1101 != 0b1101 => {
                                    IclassSubIT4::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b1, _) => {
                            let op1 = (data >> 21) & 7;
                            let Rn = (data >> 16) & 15;
                            let imm3 = (data >> 12) & 7;
                            let Rd = (data >> 8) & 15;
                            let imm2 = (data >> 6) & 3;
                            let widthm1 = (data >> 0) & 31;
                            match (op1, Rn, imm3, imm2) {
                                (0b11, 0b1111, _, _) => {
                                    IclassBfcT1::decode(data as u32, decoder)
                                }
                                (0b11, Rn, _, _) if Rn != 0b1111 => {
                                    IclassBfiT1::decode(data as u32, decoder)
                                }
                                (0b0, _, _, _) => {
                                    IclassSsatT1Asr::decode(data as u32, decoder)
                                }
                                (0b1, _, _, _) if ((imm3 << 2) | (imm2 << 0)) == 0b000 => {
                                    IclassSsat16T1::decode(data as u32, decoder)
                                }
                                (0b1, _, _, _) if ((imm3 << 2) | (imm2 << 0)) != 0b0 => {
                                    IclassSsatT1Asr::decode(data as u32, decoder)
                                }
                                (0b10, _, _, _) => {
                                    IclassSbfxT1::decode(data as u32, decoder)
                                }
                                (0b100, _, _, _) => {
                                    IclassUsatT1Asr::decode(data as u32, decoder)
                                }
                                (0b101, _, _, _) if ((imm3 << 2) | (imm2 << 0)) == 0b000 => {
                                    IclassUsat16T1::decode(data as u32, decoder)
                                }
                                (0b101, _, _, _) if ((imm3 << 2) | (imm2 << 0)) != 0b0 => {
                                    IclassUsatT1Asr::decode(data as u32, decoder)
                                }
                                (0b110, _, _, _) => {
                                    IclassUbfxT1::decode(data as u32, decoder)
                                }
                                (0b111, _, _, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                (op0, op1, 0b0) if op0 & 0b1101 == 0b1001 && op1 & 0b1 == 0b1 => {
                    unreachable!("unallocated")}
                (op0, _, 0b0) if op0 & 0b1101 == 0b1000 => {
                    let i = (data >> 26) & 1;
                    let op1 = (data >> 21) & 15;
                    let S = (data >> 20) & 1;
                    let Rn = (data >> 16) & 15;
                    let imm3 = (data >> 12) & 7;
                    let Rd = (data >> 8) & 15;
                    let imm8 = (data >> 0) & 255;
                    match (op1, S, Rn, Rd) {
                        (0b1000, 0b1, 0b1101, Rd) if Rd != 0b1111 => {
                            IclassAddSpIT3::decode(data as u32, decoder)
                        }
                        (0b1101, 0b1, 0b1101, Rd) if Rd != 0b1111 => {
                            IclassSubSpIT2::decode(data as u32, decoder)
                        }
                        (0b10, 0b0, 0b1111, _) => {
                            IclassMovIT2::decode(data as u32, decoder)
                        }
                        (0b10, 0b1, 0b1111, _) => {
                            IclassMovIT2::decode(data as u32, decoder)
                        }
                        (0b11, 0b0, 0b1111, _) => {
                            IclassMvnIT1::decode(data as u32, decoder)
                        }
                        (0b11, 0b1, 0b1111, _) => {
                            IclassMvnIT1::decode(data as u32, decoder)
                        }
                        (0b1000, 0b0, 0b1101, _) => {
                            IclassAddSpIT3::decode(data as u32, decoder)
                        }
                        (0b1101, 0b0, 0b1101, _) => {
                            IclassSubSpIT2::decode(data as u32, decoder)
                        }
                        (0b1000, 0b1, Rn, Rd) if Rn != 0b1101 && Rd != 0b1111 => {
                            IclassAddIT3::decode(data as u32, decoder)
                        }
                        (0b1101, 0b1, Rn, Rd) if Rn != 0b1101 && Rd != 0b1111 => {
                            IclassSubIT3::decode(data as u32, decoder)
                        }
                        (0b10, 0b0, Rn, _) if Rn != 0b1111 => {
                            IclassOrrIT1::decode(data as u32, decoder)
                        }
                        (0b10, 0b1, Rn, _) if Rn != 0b1111 => {
                            IclassOrrIT1::decode(data as u32, decoder)
                        }
                        (0b11, 0b0, Rn, _) if Rn != 0b1111 => {
                            IclassOrnsIT1::decode(data as u32, decoder)
                        }
                        (0b11, 0b1, Rn, _) if Rn != 0b1111 => {
                            IclassOrnsIT1::decode(data as u32, decoder)
                        }
                        (0b1000, 0b0, Rn, _) if Rn != 0b1101 => {
                            IclassAddIT3::decode(data as u32, decoder)
                        }
                        (0b1101, 0b0, Rn, _) if Rn != 0b1101 => {
                            IclassSubIT3::decode(data as u32, decoder)
                        }
                        (0b00, 0b1, _, 0b1111) => {
                            IclassTstIT1::decode(data as u32, decoder)
                        }
                        (0b100, 0b1, _, 0b1111) => {
                            IclassTeqIT1::decode(data as u32, decoder)
                        }
                        (0b1000, 0b1, _, 0b1111) => {
                            IclassCmnIT1::decode(data as u32, decoder)
                        }
                        (0b1101, 0b1, _, 0b1111) => {
                            IclassCmpIT2::decode(data as u32, decoder)
                        }
                        (0b00, 0b1, _, Rd) if Rd != 0b1111 => {
                            IclassAndIT1::decode(data as u32, decoder)
                        }
                        (0b100, 0b1, _, Rd) if Rd != 0b1111 => {
                            IclassEorIT1::decode(data as u32, decoder)
                        }
                        (0b00, 0b0, _, _) => {
                            IclassAndIT1::decode(data as u32, decoder)
                        }
                        (0b01, 0b0, _, _) => {
                            IclassBicIT1::decode(data as u32, decoder)
                        }
                        (0b01, 0b1, _, _) => {
                            IclassBicIT1::decode(data as u32, decoder)
                        }
                        (0b100, 0b0, _, _) => {
                            IclassEorIT1::decode(data as u32, decoder)
                        }
                        (0b1010, 0b0, _, _) => {
                            IclassAdcIT1::decode(data as u32, decoder)
                        }
                        (0b1010, 0b1, _, _) => {
                            IclassAdcIT1::decode(data as u32, decoder)
                        }
                        (0b1011, 0b0, _, _) => {
                            IclassSbcIT1::decode(data as u32, decoder)
                        }
                        (0b1011, 0b1, _, _) => {
                            IclassSbcIT1::decode(data as u32, decoder)
                        }
                        (0b1110, 0b0, _, _) => {
                            IclassRsbIT2::decode(data as u32, decoder)
                        }
                        (0b1110, 0b1, _, _) => {
                            IclassRsbIT2::decode(data as u32, decoder)
                        }
                        (0b101, _, _, _) => {
                            Err(DecoderError::Unknown)?
                        }
                        (0b1001, _, _, _) => {
                            Err(DecoderError::Unknown)?
                        }
                        (0b1100, _, _, _) => {
                            Err(DecoderError::Unknown)?
                        }
                        (0b1111, _, _, _) => {
                            Err(DecoderError::Unknown)?
                        }
                        (op1, _, _, _) if op1 & 0b1110 == 0b0110 => {
                            Err(DecoderError::Unknown)?
                        }
                        _ => todo!(),
                    }}
                (op0, _, 0b1) if op0 & 0b1100 == 0b1000 => {
                    let op0 = (data >> 26) & 1;
                    let op1 = (data >> 22) & 15;
                    let op2 = (data >> 20) & 3;
                    let op3 = (data >> 12) & 7;
                    let op4 = (data >> 8) & 7;
                    let op5 = (data >> 5) & 1;
                    match (op0, op1, op2, op3, op4, op5) {
                        (0b1, 0b1110, 0b0, 0b0, _, _) => {
                            let imm4 = (data >> 16) & 15;
                            let imm10 = (data >> 2) & 1023;
                            let opt = (data >> 0) & 3;
                            match (imm4, imm10, opt) {
                                (0b1111, 0b00000000, 0b0) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1111, 0b00000000, 0b1) => {
                                    IclassDcps1T1::decode(data as u32, decoder)
                                }
                                (0b1111, 0b00000000, 0b10) => {
                                    IclassDcps2T1::decode(data as u32, decoder)
                                }
                                (0b1111, 0b00000000, 0b11) => {
                                    IclassDcps3T1::decode(data as u32, decoder)
                                }
                                (0b1111, imm10, _) if imm10 != 0b0 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (imm4, _, _) if imm4 != 0b1111 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b1, 0b1110, 0b0, 0b10, _, _) => {
                            unreachable!("unallocated")}
                        (0b0, 0b1110, 0b10, op3, 0b0, _) if op3 & 0b101 == 0b000 => {
                            let hint = (data >> 4) & 15;
                            let option = (data >> 0) & 15;
                            match (hint, option) {
                                (0b00, 0b00) => {
                                    IclassNopT2::decode(data as u32, decoder)
                                }
                                (0b00, 0b01) => {
                                    IclassYieldT2::decode(data as u32, decoder)
                                }
                                (0b00, 0b10) => {
                                    IclassWfeT2::decode(data as u32, decoder)
                                }
                                (0b00, 0b11) => {
                                    IclassWfiT2::decode(data as u32, decoder)
                                }
                                (0b00, 0b100) => {
                                    IclassSevT2::decode(data as u32, decoder)
                                }
                                (0b00, 0b101) => {
                                    IclassSevlT2::decode(data as u32, decoder)
                                }
                                (0b01, 0b00) => {
                                    IclassEsbT1::decode(data as u32, decoder)
                                }
                                (0b01, 0b10) => {
                                    IclassTsbT1::decode(data as u32, decoder)
                                }
                                (0b01, 0b100) => {
                                    IclassCsdbT1::decode(data as u32, decoder)
                                }
                                (0b01, 0b110) => {
                                    IclassClrbhbT1::decode(data as u32, decoder)
                                }
                                (0b00, option) if option & 0b1110 == 0b0110 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b01, option) if option & 0b1001 == 0b0001 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b100, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1111, _) => {
                                    IclassDbgT1::decode(data as u32, decoder)
                                }
                                (hint, option) if hint & 0b1110 == 0b0000 && option & 0b1000 == 0b1000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (hint, _) if hint & 0b1101 == 0b1100 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (hint, _) if hint & 0b1100 == 0b1000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (hint, _) if hint & 0b1010 == 0b0010 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (hint, _) if hint & 0b111 == 0b101 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b0, 0b1110, 0b10, op3, op4, _) if op3 & 0b101 == 0b000 && op4 != 0b0 => {
                            let imod = (data >> 9) & 3;
                            let M = (data >> 8) & 1;
                            let A = (data >> 7) & 1;
                            let I = (data >> 6) & 1;
                            let F = (data >> 5) & 1;
                            let mode = (data >> 0) & 31;
                            match (imod, M) {
                                (0b0, 0b1) => {
                                    IclassCpsT2As::decode(data as u32, decoder)
                                }
                                (0b10, 0b0) => {
                                    IclassCpsT2As::decode(data as u32, decoder)
                                }
                                (0b10, 0b1) => {
                                    IclassCpsT2As::decode(data as u32, decoder)
                                }
                                (0b11, 0b0) => {
                                    IclassCpsT2As::decode(data as u32, decoder)
                                }
                                (0b11, 0b1) => {
                                    IclassCpsT2As::decode(data as u32, decoder)
                                }
                                (0b1, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b0, 0b1110, 0b11, op3, _, _) if op3 & 0b101 == 0b000 => {
                            let opc = (data >> 4) & 15;
                            let option = (data >> 0) & 15;
                            match (opc, option) {
                                (0b100, 0b00) => {
                                    IclassSsbbT1::decode(data as u32, decoder)
                                }
                                (0b100, 0b100) => {
                                    IclassPssbbT1::decode(data as u32, decoder)
                                }
                                (0b100, option) if option & 0b1011 != 0b0000 => {
                                    IclassDsbT1::decode(data as u32, decoder)
                                }
                                (0b10, _) => {
                                    IclassClrexT1::decode(data as u32, decoder)
                                }
                                (0b11, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b101, _) => {
                                    IclassDmbT1::decode(data as u32, decoder)
                                }
                                (0b110, _) => {
                                    IclassIsbT1::decode(data as u32, decoder)
                                }
                                (0b111, _) => {
                                    IclassSbT1::decode(data as u32, decoder)
                                }
                                (opc, _) if opc & 0b1110 == 0b0000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (opc, _) if opc & 0b1000 == 0b1000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b0, 0b1111, 0b0, op3, _, _) if op3 & 0b101 == 0b000 => {
                            let Rm = (data >> 16) & 15;
                            IclassBxjT1::decode(data as u32, decoder)
                        }
                        (0b0, 0b1111, 0b1, op3, _, _) if op3 & 0b101 == 0b000 => {
                            let Rn = (data >> 16) & 15;
                            let imm8 = (data >> 0) & 255;
                            match (Rn, imm8) {
                                (_, _) if ((Rn << 8) | (imm8 << 0)) == 0b111000000000 => {
                                    IclassEretT1::decode(data as u32, decoder)
                                }
                                (_, _) if ((Rn << 8) | (imm8 << 0)) != 0b111000000000 => {
                                    IclassSubsPcT5As::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b1, 0b1110, op2, op3, _, _) if op2 != 0b0 && op3 & 0b101 == 0b000 => {
                            unreachable!("unallocated")}
                        (0b0, 0b1110, op2, op3, _, 0b0) if op2 & 0b10 == 0b00 && op3 & 0b101 == 0b000 => {
                            let R = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let mask = (data >> 8) & 15;
                            IclassMsrRT1As::decode(data as u32, decoder)
                        }
                        (0b0, 0b1110, op2, op3, _, 0b1) if op2 & 0b10 == 0b00 && op3 & 0b101 == 0b000 => {
                            let R = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let m1 = (data >> 8) & 15;
                            let m = (data >> 4) & 1;
                            IclassMsrBrT1As::decode(data as u32, decoder)
                        }
                        (0b0, 0b1111, op2, op3, _, 0b0) if op2 & 0b10 == 0b10 && op3 & 0b101 == 0b000 => {
                            let R = (data >> 20) & 1;
                            let Rd = (data >> 8) & 15;
                            IclassMrsT1As::decode(data as u32, decoder)
                        }
                        (0b0, 0b1111, op2, op3, _, 0b1) if op2 & 0b10 == 0b10 && op3 & 0b101 == 0b000 => {
                            let R = (data >> 20) & 1;
                            let m1 = (data >> 16) & 15;
                            let Rd = (data >> 8) & 15;
                            let m = (data >> 4) & 1;
                            IclassMrsBrT1As::decode(data as u32, decoder)
                        }
                        (0b1, 0b1111, op2, op3, _, _) if op2 & 0b10 == 0b00 && op3 & 0b101 == 0b000 => {
                            unreachable!("unallocated")}
                        (0b1, 0b1111, op2, op3, _, _) if op2 & 0b10 == 0b10 && op3 & 0b101 == 0b000 => {
                            let o1 = (data >> 20) & 1;
                            let imm4 = (data >> 16) & 15;
                            let o2 = (data >> 13) & 1;
                            let imm12 = (data >> 0) & 4095;
                            match (o1, o2) {
                                (0b0, 0b0) => {
                                    IclassHvcT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b1, 0b0) => {
                                    IclassSmcT1As::decode(data as u32, decoder)
                                }
                                (0b1, 0b1) => {
                                    IclassUdfT2::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (_, op1, _, op3, _, _) if op1 & 0b1110 != 0b1110 && op3 & 0b101 == 0b000 => {
                            let S = (data >> 26) & 1;
                            let cond = (data >> 22) & 15;
                            let imm6 = (data >> 16) & 63;
                            let J1 = (data >> 13) & 1;
                            let J2 = (data >> 11) & 1;
                            let imm11 = (data >> 0) & 2047;
                            IclassBT3::decode(data as u32, decoder)
                        }
                        (_, _, _, op3, _, _) if op3 & 0b101 == 0b001 => {
                            let S = (data >> 26) & 1;
                            let imm10 = (data >> 16) & 1023;
                            let J1 = (data >> 13) & 1;
                            let J2 = (data >> 11) & 1;
                            let imm11 = (data >> 0) & 2047;
                            IclassBT4::decode(data as u32, decoder)
                        }
                        (_, _, _, op3, _, _) if op3 & 0b101 == 0b100 => {
                            let S = (data >> 26) & 1;
                            let imm10 = (data >> 16) & 1023;
                            let J1 = (data >> 13) & 1;
                            let J2 = (data >> 11) & 1;
                            let imm11 = (data >> 0) & 2047;
                            IclassBlIT2::decode(data as u32, decoder)
                        }
                        (_, _, _, op3, _, _) if op3 & 0b101 == 0b101 => {
                            let S = (data >> 26) & 1;
                            let imm10 = (data >> 16) & 1023;
                            let J1 = (data >> 13) & 1;
                            let J2 = (data >> 11) & 1;
                            let imm11 = (data >> 0) & 2047;
                            IclassBlIT1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                (op0, _, _) if op0 & 0b110 == 0b110 => {
                    let op0 = (data >> 28) & 1;
                    let op1 = (data >> 24) & 3;
                    let op2 = (data >> 10) & 3;
                    let op3 = (data >> 4) & 1;
                    match (op0, op1, op2, op3) {
                        (0b0, 0b10, 0b10, 0b0) => {
                            let op0 = (data >> 20) & 15;
                            let op1 = (data >> 6) & 1;
                            match (op0, op1) {
                                (op0, 0b0) if op0 & 0b1011 == 0b1011 => {
                                    let D = (data >> 22) & 1;
                                    let imm4H = (data >> 16) & 15;
                                    let Vd = (data >> 12) & 15;
                                    let size = (data >> 8) & 3;
                                    let imm4L = (data >> 0) & 15;
                                    match size {
                                        0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        0b1 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        0b11 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (op0, 0b1) if op0 & 0b1011 == 0b1011 => {
                                    let D = (data >> 22) & 1;
                                    let o1 = (data >> 19) & 1;
                                    let opc2 = (data >> 16) & 7;
                                    let Vd = (data >> 12) & 15;
                                    let size = (data >> 8) & 3;
                                    let o3 = (data >> 7) & 1;
                                    let M = (data >> 5) & 1;
                                    let Vm = (data >> 0) & 15;
                                    match (o1, opc2, size, o3) {
                                        (0b0, 0b0, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b100, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b100, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b100, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b100, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b100, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b100, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b101, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b101, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b101, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b101, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b101, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b101, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b110, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b110, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b110, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b110, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b110, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b110, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b111, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b111, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b111, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b111, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b111, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b111, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b100, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b100, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b100, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b100, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b100, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b100, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b101, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b101, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b101, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b101, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b101, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b101, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b10, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b11, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b1, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b10, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, opc2, 0b1, _) if opc2 & 0b110 == 0b010 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, opc2, 0b10, _) if opc2 & 0b110 == 0b010 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, opc2, 0b11, _) if opc2 & 0b110 == 0b010 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, opc2, 0b1, _) if opc2 & 0b110 == 0b110 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, opc2, 0b10, _) if opc2 & 0b110 == 0b110 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, opc2, 0b11, _) if opc2 & 0b110 == 0b110 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b0, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (op0, _) if op0 & 0b1011 != 0b1011 => {
                                    let o0 = (data >> 23) & 1;
                                    let D = (data >> 22) & 1;
                                    let o1 = (data >> 20) & 3;
                                    let Vn = (data >> 16) & 15;
                                    let Vd = (data >> 12) & 15;
                                    let size = (data >> 8) & 3;
                                    let N = (data >> 7) & 1;
                                    let o2 = (data >> 6) & 1;
                                    let M = (data >> 5) & 1;
                                    let Vm = (data >> 0) & 15;
                                    match (o0, o1, size, o2) {
                                        (0b0, 0b0, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, size, 0b1) if size != 0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, o1, 0b0, _) if o1 != 0b11 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, 0b0, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                _ => todo!(),
                            }}
                        (0b0, 0b10, 0b11, 0b0) => {
                            unreachable!("unallocated")}
                        (0b0, 0b10, op2, 0b1) if op2 & 0b10 == 0b10 => {
                            let op0 = (data >> 21) & 7;
                            let op1 = (data >> 8) & 7;
                            match (op0, op1) {
                                (0b0, 0b0) => {
                                    unreachable!("unallocated")}
                                (0b0, 0b1) => {
                                    let op = (data >> 20) & 1;
                                    let Vn = (data >> 16) & 15;
                                    let Rt = (data >> 12) & 15;
                                    let N = (data >> 7) & 1;
                                    match op {
                                        0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        0b1 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (0b0, 0b10) => {
                                    let op = (data >> 20) & 1;
                                    let Vn = (data >> 16) & 15;
                                    let Rt = (data >> 12) & 15;
                                    let N = (data >> 7) & 1;
                                    match op {
                                        0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        0b1 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (0b111, 0b10) => {
                                    let L = (data >> 20) & 1;
                                    let reg = (data >> 16) & 15;
                                    let Rt = (data >> 12) & 15;
                                    match L {
                                        0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        0b1 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (0b0, op1) if op1 & 0b110 == 0b100 => {
                                    unreachable!("unallocated")}
                                (op0, op1) if op0 != 0b0 && op1 & 0b10 == 0b00 => {
                                    unreachable!("unallocated")}
                                (op0, 0b10) if op0 & 0b110 == 0b100 => {
                                    unreachable!("unallocated")}
                                (op0, 0b10) if op0 & 0b101 == 0b001 => {
                                    unreachable!("unallocated")}
                                (op0, 0b10) if op0 & 0b11 == 0b10 => {
                                    unreachable!("unallocated")}
                                (_, 0b11) => {
                                    let opc1 = (data >> 21) & 7;
                                    let L = (data >> 20) & 1;
                                    let Vn = (data >> 16) & 15;
                                    let Rt = (data >> 12) & 15;
                                    let N = (data >> 7) & 1;
                                    let opc2 = (data >> 5) & 3;
                                    match (opc1, L, opc2) {
                                        (opc1, 0b0, opc2) if opc1 & 0b101 == 0b100 && opc2 & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (opc1, 0b0, opc2) if opc1 & 0b101 == 0b101 && opc2 & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (opc1, 0b0, opc2) if opc1 & 0b100 == 0b100 && opc2 & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (opc1, 0b0, _) if opc1 & 0b100 == 0b000 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, 0b1, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (_, op1) if op1 & 0b110 == 0b110 => {
                                    let opc1 = (data >> 21) & 7;
                                    let L = (data >> 20) & 1;
                                    let CRn = (data >> 16) & 15;
                                    let Rt = (data >> 12) & 15;
                                    let cp15 = (data >> 8) & 1;
                                    let opc2 = (data >> 5) & 7;
                                    let CRm = (data >> 0) & 15;
                                    match L {
                                        0b0 => {
                                            IclassMcrT1::decode(data as u32, decoder)
                                        }
                                        0b1 => {
                                            IclassMrcT1::decode(data as u32, decoder)
                                        }
                                        _ => todo!(),
                                    }}
                                _ => todo!(),
                            }}
                        (0b1, op1, op2, _) if op1 != 0b11 && op2 & 0b10 == 0b10 => {
                            let op0 = (data >> 23) & 7;
                            let op1 = (data >> 16) & 63;
                            let op2 = (data >> 10) & 1;
                            let op3 = (data >> 8) & 3;
                            let op4 = (data >> 6) & 1;
                            let op5 = (data >> 4) & 1;
                            match (op0, op1, op2, op3, op4, op5) {
                                (0b101, 0b110000, 0b0, op3, 0b1, 0b0) if op3 != 0b0 => {
                                    let D = (data >> 22) & 1;
                                    let Vd = (data >> 12) & 15;
                                    let size = (data >> 8) & 3;
                                    let op = (data >> 7) & 1;
                                    let M = (data >> 5) & 1;
                                    let Vm = (data >> 0) & 15;
                                    match (size, op) {
                                        (0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (size, _) if size & 0b1 == 0b1 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (0b101, 0b110001, 0b0, op3, 0b1, 0b0) if op3 != 0b0 => {
                                    unreachable!("unallocated")}
                                (0b101, op1, 0b0, op3, 0b1, 0b0) if op1 & 0b111110 == 0b110010 && op3 != 0b0 => {
                                    unreachable!("unallocated")}
                                (0b101, op1, 0b0, op3, 0b1, 0b0) if op1 & 0b111100 == 0b110100 && op3 != 0b0 => {
                                    unreachable!("unallocated")}
                                (0b101, op1, 0b0, op3, 0b1, 0b0) if op1 & 0b111000 == 0b111000 && op3 != 0b0 => {
                                    let D = (data >> 22) & 1;
                                    let op1 = (data >> 18) & 1;
                                    let RM = (data >> 16) & 3;
                                    let Vd = (data >> 12) & 15;
                                    let size = (data >> 8) & 3;
                                    let op = (data >> 7) & 1;
                                    let M = (data >> 5) & 1;
                                    let Vm = (data >> 0) & 15;
                                    match (op1, RM, size, op) {
                                        (0b0, 0b0, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b10, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b11, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b1, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b10, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b11, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b1, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b10, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b11, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b11, 0b1, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b11, 0b10, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b11, 0b11, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, size, 0b1) if size != 0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (0b101, op1, 0b0, op3, 0b0, 0b0) if op1 & 0b110000 == 0b110000 && op3 != 0b0 => {
                                    unreachable!("unallocated")}
                                (0b101, op1, 0b0, op3, _, 0b0) if op1 & 0b110000 == 0b000000 && op3 != 0b0 => {
                                    let D = (data >> 22) & 1;
                                    let Vn = (data >> 16) & 15;
                                    let Vd = (data >> 12) & 15;
                                    let size = (data >> 8) & 3;
                                    let N = (data >> 7) & 1;
                                    let op = (data >> 6) & 1;
                                    let M = (data >> 5) & 1;
                                    let Vm = (data >> 0) & 15;
                                    match (size, op) {
                                        (0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b10, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b11, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (0b101, op1, 0b0, op3, _, 0b0) if op1 & 0b110000 == 0b010000 && op3 != 0b0 => {
                                    unreachable!("unallocated")}
                                (0b101, op1, 0b0, op3, _, 0b0) if op1 & 0b110000 == 0b100000 && op3 != 0b0 => {
                                    unreachable!("unallocated")}
                                (0b100, _, 0b0, op3, 0b0, 0b0) if op3 != 0b0 => {
                                    let D = (data >> 22) & 1;
                                    let cc = (data >> 20) & 3;
                                    let Vn = (data >> 16) & 15;
                                    let Vd = (data >> 12) & 15;
                                    let size = (data >> 8) & 3;
                                    let N = (data >> 7) & 1;
                                    let M = (data >> 5) & 1;
                                    let Vm = (data >> 0) & 15;
                                    match (cc, size) {
                                        (0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b11) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b10, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b10, 0b10) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b10, 0b11) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b11, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b11, 0b10) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b11, 0b11) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (0b100, _, 0b0, op3, 0b1, 0b0) if op3 != 0b0 => {
                                    unreachable!("unallocated")}
                                (op0, _, 0b0, 0b0, _, _) if op0 & 0b110 == 0b100 => {
                                    let op1 = (data >> 23) & 1;
                                    let D = (data >> 22) & 1;
                                    let op2 = (data >> 20) & 3;
                                    let Vn = (data >> 16) & 15;
                                    let Vd = (data >> 12) & 15;
                                    let N = (data >> 7) & 1;
                                    let Q = (data >> 6) & 1;
                                    let M = (data >> 5) & 1;
                                    let U = (data >> 4) & 1;
                                    let Vm = (data >> 0) & 15;
                                    match (op1, op2, Q, U) {
                                        (0b0, 0b0, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, _, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, _, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, _, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (op0, _, 0b0, op3, _, 0b1) if op0 & 0b110 == 0b100 && op3 != 0b0 => {
                                    unreachable!("unallocated")}
                                (op0, _, 0b1, op3, _, _) if op0 & 0b110 == 0b100 && op3 & 0b10 == 0b00 => {
                                    let op1 = (data >> 23) & 1;
                                    let D = (data >> 22) & 1;
                                    let op2 = (data >> 20) & 3;
                                    let Vn = (data >> 16) & 15;
                                    let Vd = (data >> 12) & 15;
                                    let op4 = (data >> 8) & 1;
                                    let N = (data >> 7) & 1;
                                    let Q = (data >> 6) & 1;
                                    let M = (data >> 5) & 1;
                                    let U = (data >> 4) & 1;
                                    let Vm = (data >> 0) & 15;
                                    match (op1, op2, op4, Q, U) {
                                        (0b0, 0b0, 0b1, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b1, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b1, _, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b1, _, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, op2, 0b0, _, _) if op2 & 0b1 == 0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, op2, _, _, _) if op2 & 0b1 == 0b1 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (op0, _, 0b1, op3, _, _) if op0 & 0b110 == 0b100 && op3 & 0b10 == 0b10 => {
                                    unreachable!("unallocated")}
                                (op0, _, _, op3, _, _) if op0 & 0b100 == 0b000 && op3 & 0b10 == 0b00 => {
                                    let op1 = (data >> 23) & 3;
                                    let D = (data >> 22) & 1;
                                    let op2 = (data >> 20) & 3;
                                    let Vn = (data >> 16) & 15;
                                    let Vd = (data >> 12) & 15;
                                    let op3 = (data >> 10) & 1;
                                    let op4 = (data >> 8) & 1;
                                    let N = (data >> 7) & 1;
                                    let Q = (data >> 6) & 1;
                                    let M = (data >> 5) & 1;
                                    let U = (data >> 4) & 1;
                                    let Vm = (data >> 0) & 15;
                                    match (op1, op2, op3, op4, Q, U) {
                                        (0b0, 0b0, 0b1, 0b0, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b1, 0b0, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b1, 0b1, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b1, 0b1, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b0, 0b0, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b0, 0b0, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b0, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b0, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b0, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b1, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b1, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b1, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1, 0b1, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b0, 0b0, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b0, 0b0, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b1, 0b0, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b1, 0b1, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b1, 0b1, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b0, 0b0, _, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b11, 0b0, 0b0, _, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1, _, _, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b1, _, _, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (op1, 0b10, 0b1, 0b0, 0b0, 0b0) if op1 & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (op1, 0b11, 0b1, _, _, 0b1) if op1 & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (op1, op2, 0b0, 0b1, _, 0b1) if op1 & 0b10 == 0b00 && op2 & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (op1, op2, _, _, _, 0b1) if op1 & 0b10 == 0b00 && op2 & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (op1, op2, 0b1, _, _, 0b0) if op1 & 0b10 == 0b00 && op2 & 0b1 == 0b1 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (op1, _, 0b0, _, _, 0b1) if op1 & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (op1, _, 0b1, _, _, _) if op1 & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (op1, op2, 0b0, 0b0, 0b0, 0b0) if op1 & 0b1 == 0b1 && op2 & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (op1, op2, 0b0, 0b0, 0b1, 0b0) if op1 & 0b1 == 0b1 && op2 & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (op1, op2, 0b0, 0b0, _, 0b0) if op1 & 0b1 == 0b0 && op2 & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, op2, 0b0, 0b0, 0b0, 0b0) if op2 & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, op2, 0b0, 0b0, 0b1, 0b0) if op2 & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b0, 0b1, _, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (op0, _, _, op3, _, _) if op0 & 0b100 == 0b000 && op3 & 0b10 == 0b10 => {
                                    unreachable!("unallocated")}
                                _ => todo!(),
                            }}
                        (0b0, op1, op2, _) if op1 & 0b10 == 0b00 && op2 & 0b10 == 0b10 => {
                            let op0 = (data >> 21) & 15;
                            let op1 = (data >> 9) & 3;
                            match (op0, op1) {
                                (op0, 0b11) if op0 & 0b1101 == 0b0000 => {
                                    let D = (data >> 22) & 1;
                                    let L = (data >> 20) & 1;
                                    let Rt2 = (data >> 16) & 15;
                                    let Rt = (data >> 12) & 15;
                                    let cp15 = (data >> 8) & 1;
                                    let opc1 = (data >> 4) & 15;
                                    let CRm = (data >> 0) & 15;
                                    match (D, L) {
                                        (0b1, 0b0) => {
                                            IclassMcrrT1::decode(data as u32, decoder)
                                        }
                                        (0b1, 0b1) => {
                                            IclassMrrcT1::decode(data as u32, decoder)
                                        }
                                        (0b0, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (op0, 0b11) if op0 & 0b1101 != 0b0000 => {
                                    let P = (data >> 24) & 1;
                                    let U = (data >> 23) & 1;
                                    let D = (data >> 22) & 1;
                                    let W = (data >> 21) & 1;
                                    let L = (data >> 20) & 1;
                                    let Rn = (data >> 16) & 15;
                                    let CRd = (data >> 12) & 15;
                                    let cp15 = (data >> 8) & 1;
                                    let imm8 = (data >> 0) & 255;
                                    match (P, U, D, W, L, Rn, CRd, cp15) {
                                        (_, _, 0b0, _, 0b1, 0b1111, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) != 0b0 => {
                                            IclassLdcLT1::decode(data as u32, decoder)
                                        }
                                        (_, _, 0b0, _, 0b1, Rn, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) & 0b101 == 0b001 && Rn != 0b1111 => {
                                            IclassLdcIT1Off::decode(data as u32, decoder)
                                        }
                                        (_, _, 0b0, _, 0b1, Rn, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) == 0b10 && Rn != 0b1111 => {
                                            IclassLdcIT1Off::decode(data as u32, decoder)
                                        }
                                        (_, _, 0b0, _, 0b1, Rn, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) & 0b101 == 0b100 && Rn != 0b1111 => {
                                            IclassLdcIT1Off::decode(data as u32, decoder)
                                        }
                                        (_, _, 0b0, _, 0b1, Rn, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) & 0b101 == 0b101 && Rn != 0b1111 => {
                                            IclassLdcIT1Off::decode(data as u32, decoder)
                                        }
                                        (_, _, 0b0, _, 0b0, _, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) & 0b101 == 0b001 => {
                                            IclassStcT1Off::decode(data as u32, decoder)
                                        }
                                        (_, _, 0b0, _, 0b0, _, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) == 0b10 => {
                                            IclassStcT1Off::decode(data as u32, decoder)
                                        }
                                        (_, _, 0b0, _, 0b0, _, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) & 0b101 == 0b100 => {
                                            IclassStcT1Off::decode(data as u32, decoder)
                                        }
                                        (_, _, 0b0, _, 0b0, _, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) & 0b101 == 0b101 => {
                                            IclassStcT1Off::decode(data as u32, decoder)
                                        }
                                        (_, _, 0b0, _, _, _, 0b101, 0b1) if ((P << 2) | (U << 1) | (W << 0)) != 0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b0, _, _, _, CRd, _) if ((P << 2) | (U << 1) | (W << 0)) != 0b0 && CRd != 0b101 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b1, _, _, _, _, _) if ((P << 2) | (U << 1) | (W << 0)) != 0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (op0, op1) if op0 & 0b1101 == 0b0000 && op1 & 0b10 == 0b00 => {
                                    let D = (data >> 22) & 1;
                                    let op = (data >> 20) & 1;
                                    let Rt2 = (data >> 16) & 15;
                                    let Rt = (data >> 12) & 15;
                                    let size = (data >> 8) & 3;
                                    let opc2 = (data >> 6) & 3;
                                    let M = (data >> 5) & 1;
                                    let o3 = (data >> 4) & 1;
                                    let Vm = (data >> 0) & 15;
                                    match (D, op, size, opc2, o3) {
                                        (0b1, 0b0, 0b10, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b11, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b10, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b11, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, size, 0b0, 0b0) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, size, opc2, _) if size & 0b10 == 0b10 && opc2 != 0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, size, _, _) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, _, _, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (op0, op1) if op0 & 0b1101 != 0b0000 && op1 & 0b10 == 0b00 => {
                                    let P = (data >> 24) & 1;
                                    let U = (data >> 23) & 1;
                                    let D = (data >> 22) & 1;
                                    let W = (data >> 21) & 1;
                                    let L = (data >> 20) & 1;
                                    let Rn = (data >> 16) & 15;
                                    let Vd = (data >> 12) & 15;
                                    let size = (data >> 8) & 3;
                                    let imm8 = (data >> 0) & 255;
                                    match (P, U, W, L, Rn, size, imm8) {
                                        (0b1, 0b0, 0b1, 0b0, _, 0b10, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1, 0b1, _, 0b10, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1, 0b0, _, 0b11, imm8) if imm8 & 0b1 == 0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1, 0b0, _, 0b11, imm8) if imm8 & 0b1 == 0b1 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1, 0b1, _, 0b11, imm8) if imm8 & 0b1 == 0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1, 0b1, _, 0b11, imm8) if imm8 & 0b1 == 0b1 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b1, _, _, size, _) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b0, _, _, size, _) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b1, _, _, size, _) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, _, 0b0, _, 0b10, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, _, 0b1, _, 0b10, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, _, 0b0, _, 0b11, imm8) if imm8 & 0b1 == 0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, _, 0b0, _, 0b11, imm8) if imm8 & 0b1 == 0b1 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, _, 0b1, _, 0b11, imm8) if imm8 & 0b1 == 0b0 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, _, 0b1, _, 0b11, imm8) if imm8 & 0b1 == 0b1 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b0, 0b1, 0b1111, 0b1, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b0, 0b1, 0b1111, 0b10, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b0, 0b1, 0b1111, 0b11, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b0, 0b1, Rn, 0b1, _) if Rn != 0b1111 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b0, 0b1, Rn, 0b10, _) if Rn != 0b1111 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b0, 0b1, Rn, 0b11, _) if Rn != 0b1111 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b0, 0b0, _, 0b1, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b0, 0b0, _, 0b10, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b0, 0b0, _, 0b11, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b0, _, _, 0b0, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b1, _, _, size, _) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                (_, 0b10) => {
                                    unreachable!("unallocated")}
                                _ => todo!(),
                            }}
                        (_, 0b11, _, _) => {
                            let op0 = (data >> 23) & 1;
                            let op1 = (data >> 4) & 1;
                            match (op0, op1) {
                                (0b1, 0b0) => {
                                    let op0 = (data >> 28) & 1;
                                    let op1 = (data >> 20) & 3;
                                    let op2 = (data >> 10) & 3;
                                    let op3 = (data >> 6) & 1;
                                    match (op0, op1, op2, op3) {
                                        (0b1, 0b11, 0b10, _) => {
                                            let D = (data >> 22) & 1;
                                            let Vn = (data >> 16) & 15;
                                            let Vd = (data >> 12) & 15;
                                            let len = (data >> 8) & 3;
                                            let N = (data >> 7) & 1;
                                            let op = (data >> 6) & 1;
                                            let M = (data >> 5) & 1;
                                            let Vm = (data >> 0) & 15;
                                            match op {
                                                0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                0b1 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                _ => todo!(),
                                            }}
                                        (0b1, 0b11, 0b11, _) => {
                                            let D = (data >> 22) & 1;
                                            let imm4 = (data >> 16) & 15;
                                            let Vd = (data >> 12) & 15;
                                            let opc = (data >> 7) & 7;
                                            let Q = (data >> 6) & 1;
                                            let M = (data >> 5) & 1;
                                            let Vm = (data >> 0) & 15;
                                            match (opc, Q) {
                                                (0b0, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (opc, _) if opc != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                _ => todo!(),
                                            }}
                                        (0b1, 0b11, op2, _) if op2 & 0b10 == 0b00 => {
                                            let D = (data >> 22) & 1;
                                            let size = (data >> 18) & 3;
                                            let opc1 = (data >> 16) & 3;
                                            let Vd = (data >> 12) & 15;
                                            let opc2 = (data >> 7) & 15;
                                            let Q = (data >> 6) & 1;
                                            let M = (data >> 5) & 1;
                                            let Vm = (data >> 0) & 15;
                                            match (size, opc1, opc2, Q) {
                                                (0b0, 0b10, 0b00, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, 0b10, 0b00, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, 0b10, 0b1100, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (size, 0b10, 0b1100, 0b1) if size != 0b1 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (size, 0b10, 0b00, _) if size != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b00, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b00, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b01, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b01, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b10, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b10, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b110, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b110, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b111, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b111, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b1000, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b1000, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b1001, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b1001, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b1010, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b1010, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b1011, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b1011, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b1110, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b1110, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b1111, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b1111, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, 0b101, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, 0b101, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b01, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b01, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b10, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b10, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b11, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b11, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b100, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b100, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b110, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b111, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b111, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1000, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1000, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1001, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1001, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1010, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1010, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1011, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1011, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1100, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1101, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1101, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1110, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1111, 0b0) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b1111, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, 0b11, _) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, 0b1101, _) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, 0b101, _) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, opc2, 0b0) if opc2 & 0b1110 == 0b0100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, opc2, 0b1) if opc2 & 0b1110 == 0b0100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, opc2, 0b0) if opc2 & 0b1110 == 0b1100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b0, opc2, 0b1) if opc2 & 0b1110 == 0b1100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b0) if opc2 & 0b1110 == 0b0000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b1) if opc2 & 0b1110 == 0b0000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b0) if opc2 & 0b1110 == 0b0010 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b1) if opc2 & 0b1110 == 0b0010 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b0) if opc2 & 0b1110 == 0b0100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b1) if opc2 & 0b1110 == 0b0100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b0) if opc2 & 0b1110 == 0b0110 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b1) if opc2 & 0b1110 == 0b0110 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b0) if opc2 & 0b1101 == 0b1000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b1) if opc2 & 0b1101 == 0b1000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b0) if opc2 & 0b1101 == 0b1001 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b1) if opc2 & 0b1101 == 0b1001 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b0) if opc2 & 0b1100 == 0b1100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11, opc2, 0b1) if opc2 & 0b1100 == 0b1100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b0) if opc2 & 0b111 == 0b000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b1) if opc2 & 0b111 == 0b000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b0) if opc2 & 0b111 == 0b001 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b1) if opc2 & 0b111 == 0b001 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b0) if opc2 & 0b111 == 0b010 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b1) if opc2 & 0b111 == 0b010 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b0) if opc2 & 0b111 == 0b011 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b1) if opc2 & 0b111 == 0b011 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b0) if opc2 & 0b111 == 0b100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b1) if opc2 & 0b111 == 0b100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b0) if opc2 & 0b111 == 0b110 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b1) if opc2 & 0b111 == 0b110 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b0) if opc2 & 0b111 == 0b111 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1, opc2, 0b1) if opc2 & 0b111 == 0b111 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10, opc2, 0b1) if opc2 & 0b111 == 0b110 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                _ => todo!(),
                                            }}
                                        (0b0, 0b11, _, _) => {
                                            let D = (data >> 22) & 1;
                                            let Vn = (data >> 16) & 15;
                                            let Vd = (data >> 12) & 15;
                                            let imm4 = (data >> 8) & 15;
                                            let N = (data >> 7) & 1;
                                            let Q = (data >> 6) & 1;
                                            let M = (data >> 5) & 1;
                                            let Vm = (data >> 0) & 15;
                                            match Q {
                                                0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                0b1 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                _ => todo!(),
                                            }}
                                        (_, op1, _, 0b0) if op1 != 0b11 => {
                                            let U = (data >> 28) & 1;
                                            let D = (data >> 22) & 1;
                                            let size = (data >> 20) & 3;
                                            let Vn = (data >> 16) & 15;
                                            let Vd = (data >> 12) & 15;
                                            let opc = (data >> 8) & 15;
                                            let N = (data >> 7) & 1;
                                            let M = (data >> 5) & 1;
                                            let Vm = (data >> 0) & 15;
                                            match (U, opc) {
                                                (0b0, 0b100) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, 0b110) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, 0b1001) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, 0b1011) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, 0b1101) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, 0b1111) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, 0b100) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, 0b110) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, opc) if opc & 0b1001 == 0b1001 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b00) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b01) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b11) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b101) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b111) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1000) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1010) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, opc) if opc & 0b1101 == 0b1100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                _ => todo!(),
                                            }}
                                        (_, op1, _, 0b1) if op1 != 0b11 => {
                                            let Q = (data >> 28) & 1;
                                            let D = (data >> 22) & 1;
                                            let size = (data >> 20) & 3;
                                            let Vn = (data >> 16) & 15;
                                            let Vd = (data >> 12) & 15;
                                            let opc = (data >> 8) & 15;
                                            let N = (data >> 7) & 1;
                                            let M = (data >> 5) & 1;
                                            let Vm = (data >> 0) & 15;
                                            match (Q, opc) {
                                                (0b0, 0b11) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, 0b111) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, 0b1011) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, 0b1100) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, 0b1101) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, 0b1110) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, 0b1111) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, 0b1011) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, 0b1100) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, 0b1101) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, 0b1110) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, 0b1111) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, opc) if opc & 0b1110 == 0b0000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, opc) if opc & 0b1110 == 0b0100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, opc) if opc & 0b1110 == 0b1000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, opc) if opc & 0b1110 == 0b0000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, opc) if opc & 0b1110 == 0b0100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, opc) if opc & 0b1110 == 0b1000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, opc) if opc & 0b1011 == 0b0011 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b10) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b110) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, 0b1010) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                _ => todo!(),
                                            }}
                                        _ => todo!(),
                                    }}
                                (0b1, 0b1) => {
                                    let op0 = (data >> 7) & 32767;
                                    match op0 {
                                        op0 if op0 & 0b111000000000001 == 0b000000000000000 => {
                                            let i = (data >> 28) & 1;
                                            let D = (data >> 22) & 1;
                                            let imm3 = (data >> 16) & 7;
                                            let Vd = (data >> 12) & 15;
                                            let cmode = (data >> 8) & 15;
                                            let Q = (data >> 6) & 1;
                                            let op = (data >> 5) & 1;
                                            let imm4 = (data >> 0) & 15;
                                            match (cmode, Q, op) {
                                                (0b1110, 0b0, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1110, 0b1, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1111, _, 0b1) => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b0, 0b1) if cmode & 0b1110 == 0b1100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b1, 0b1) if cmode & 0b1110 == 0b1100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b0, 0b0) if cmode & 0b1101 == 0b1000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b0, 0b1) if cmode & 0b1101 == 0b1000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b1, 0b0) if cmode & 0b1101 == 0b1000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b1, 0b1) if cmode & 0b1101 == 0b1000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b0, 0b0) if cmode & 0b1101 == 0b1001 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b0, 0b1) if cmode & 0b1101 == 0b1001 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b1, 0b0) if cmode & 0b1101 == 0b1001 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b1, 0b1) if cmode & 0b1101 == 0b1001 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b0, 0b0) if cmode & 0b1100 == 0b1100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b1, 0b0) if cmode & 0b1100 == 0b1100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b0, 0b0) if cmode & 0b1001 == 0b0000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b0, 0b1) if cmode & 0b1001 == 0b0000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b1, 0b0) if cmode & 0b1001 == 0b0000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b1, 0b1) if cmode & 0b1001 == 0b0000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b0, 0b0) if cmode & 0b1001 == 0b0001 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b0, 0b1) if cmode & 0b1001 == 0b0001 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b1, 0b0) if cmode & 0b1001 == 0b0001 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (cmode, 0b1, 0b1) if cmode & 0b1001 == 0b0001 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                _ => todo!(),
                                            }}
                                        op0 if op0 & 0b111000000000001 != 0b000000000000000 => {
                                            let U = (data >> 28) & 1;
                                            let D = (data >> 22) & 1;
                                            let imm3H = (data >> 19) & 7;
                                            let imm3L = (data >> 16) & 7;
                                            let Vd = (data >> 12) & 15;
                                            let opc = (data >> 8) & 15;
                                            let L = (data >> 7) & 1;
                                            let Q = (data >> 6) & 1;
                                            let M = (data >> 5) & 1;
                                            let Vm = (data >> 0) & 15;
                                            match (U, imm3H, imm3L, opc, L, Q) {
                                                (0b0, imm3H, _, 0b1000, 0b0, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, imm3H, _, 0b1000, 0b0, 0b1) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, imm3H, _, 0b1000, 0b0, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, imm3H, _, 0b1000, 0b0, 0b1) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, imm3H, _, 0b101, _, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, imm3H, _, 0b101, _, 0b1) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, imm3H, _, 0b100, _, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, imm3H, _, 0b100, _, 0b1) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, imm3H, _, 0b101, _, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, imm3H, _, 0b101, _, 0b1) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, imm3H, _, 0b110, _, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b1, imm3H, _, 0b110, _, 0b1) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, imm3H, _, opc, 0b0, _) if imm3H != 0b0 && opc & 0b1101 == 0b0100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (0b0, _, _, opc, 0b1, _) if opc & 0b1101 == 0b0100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, 0b0, 0b1010, 0b0, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b1001, 0b0, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b1001, 0b0, 0b1) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b1010, 0b0, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b1010, 0b0, 0b1) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b1011, 0b0, _) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b00, _, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b00, _, 0b1) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b01, _, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b01, _, 0b1) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b10, _, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b10, _, 0b1) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b11, _, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b11, _, 0b1) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b111, _, 0b0) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, 0b111, _, 0b1) if imm3H != 0b0 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, opc, 0b0, 0b0) if imm3H != 0b0 && opc & 0b1100 == 0b1100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, imm3H, _, opc, 0b0, 0b1) if imm3H != 0b0 && opc & 0b1100 == 0b1100 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                (_, _, _, opc, 0b1, _) if opc & 0b1000 == 0b1000 => {
                                                    Err(DecoderError::Unknown)?
                                                }
                                                _ => todo!(),
                                            }}
                                        _ => todo!(),
                                    }}
                                (0b0, _) => {
                                    let U = (data >> 28) & 1;
                                    let D = (data >> 22) & 1;
                                    let size = (data >> 20) & 3;
                                    let Vn = (data >> 16) & 15;
                                    let Vd = (data >> 12) & 15;
                                    let opc = (data >> 8) & 15;
                                    let N = (data >> 7) & 1;
                                    let Q = (data >> 6) & 1;
                                    let M = (data >> 5) & 1;
                                    let o1 = (data >> 4) & 1;
                                    let Vm = (data >> 0) & 15;
                                    match (U, size, opc, Q, o1) {
                                        (0b0, 0b0, 0b01, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b01, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b01, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b01, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b01, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b01, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b01, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b01, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b01, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b01, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b01, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b01, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b01, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b01, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b11, 0b01, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b11, 0b01, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b0, 0b1100, _, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b1, 0b1100, _, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b10, 0b1100, _, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, 0b11, 0b1100, _, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b0, 0b1100, _, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b1, 0b1100, _, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b10, 0b1100, _, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, 0b11, 0b1100, _, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1100, 0b0, 0b1) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1100, 0b1, 0b1) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1101, 0b0, 0b0) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1101, 0b0, 0b1) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1101, 0b1, 0b0) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1101, 0b1, 0b1) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1110, 0b0, 0b0) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1110, 0b1, 0b0) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1111, 0b0, 0b0) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1111, 0b0, 0b1) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1111, 0b1, 0b0) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1111, 0b1, 0b1) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1100, 0b0, 0b1) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1100, 0b1, 0b1) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1101, 0b0, 0b0) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1101, 0b0, 0b1) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1101, 0b1, 0b0) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1101, 0b1, 0b1) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1111, 0b0, 0b0) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1111, 0b0, 0b1) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1111, 0b1, 0b0) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1111, 0b1, 0b1) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1101, 0b0, 0b1) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1101, 0b1, 0b1) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1110, 0b0, 0b0) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1110, 0b0, 0b1) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1110, 0b1, 0b0) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1110, 0b1, 0b1) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1111, 0b0, 0b0) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1111, 0b0, 0b1) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1111, 0b1, 0b1) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1101, 0b0, 0b0) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1101, 0b1, 0b0) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1110, 0b0, 0b0) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1110, 0b0, 0b1) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1110, 0b1, 0b0) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1110, 0b1, 0b1) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1111, 0b0, 0b0) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1111, 0b0, 0b1) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1111, 0b1, 0b1) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1110, _, 0b1) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1101, _, 0b0) if size & 0b10 == 0b00 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, size, 0b1101, _, 0b1) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, size, 0b1110, _, _) if size & 0b10 == 0b10 => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, 0b1000, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, 0b1000, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, 0b1000, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, 0b1000, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, 0b1001, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, 0b1001, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, 0b1011, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, 0b1011, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1000, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1000, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1000, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1000, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1001, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1001, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1011, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1011, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1011, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1011, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1100, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1100, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b1, _, 0b1111, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (0b0, _, 0b1011, _, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b00, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b00, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b00, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b00, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b01, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b01, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b10, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b10, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b10, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b10, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b11, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b11, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b11, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b11, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b100, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b100, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b100, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b100, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b101, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b101, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b101, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b101, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b110, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b110, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b110, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b110, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b111, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b111, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b111, 0b1, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b111, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b1001, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b1001, 0b1, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b1010, 0b0, 0b0) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b1010, 0b0, 0b1) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        (_, _, 0b1010, 0b1, _) => {
                                            Err(DecoderError::Unknown)?
                                        }
                                        _ => todo!(),
                                    }}
                                _ => todo!(),
                            }}
                        (_, op1, op2, _) if op1 != 0b11 && op2 & 0b10 == 0b00 => {
                            unreachable!("unallocated")}
                        _ => todo!(),
                    }}
                _ => todo!(),
            }}
        (op0, _) if op0 != 0b111 => {
            let op0 = (data >> 10) & 63;
            match op0 {
                0b10000 => {
                    let op = (data >> 6) & 15;
                    let Rs = (data >> 3) & 7;
                    let Rd = (data >> 0) & 7;
                    match op {
                        0b00 => {
                            IclassAndRT1::decode(data as u32, decoder)
                        }
                        0b01 => {
                            IclassEorRT1::decode(data as u32, decoder)
                        }
                        0b10 => {
                            IclassMovRrT1Asr::decode(data as u32, decoder)
                        }
                        0b11 => {
                            IclassMovRrT1Asr::decode(data as u32, decoder)
                        }
                        0b100 => {
                            IclassMovRrT1Asr::decode(data as u32, decoder)
                        }
                        0b101 => {
                            IclassAdcRT1::decode(data as u32, decoder)
                        }
                        0b110 => {
                            IclassSbcRT1::decode(data as u32, decoder)
                        }
                        0b111 => {
                            IclassMovRrT1Asr::decode(data as u32, decoder)
                        }
                        0b1000 => {
                            IclassTstRT1::decode(data as u32, decoder)
                        }
                        0b1001 => {
                            IclassRsbIT1::decode(data as u32, decoder)
                        }
                        0b1010 => {
                            IclassCmpRT1::decode(data as u32, decoder)
                        }
                        0b1011 => {
                            IclassCmnRT1::decode(data as u32, decoder)
                        }
                        0b1100 => {
                            IclassOrrRT1::decode(data as u32, decoder)
                        }
                        0b1101 => {
                            IclassMulT1::decode(data as u32, decoder)
                        }
                        0b1110 => {
                            IclassBicRT1::decode(data as u32, decoder)
                        }
                        0b1111 => {
                            IclassMvnRT1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                0b10001 => {
                    let op0 = (data >> 8) & 3;
                    match op0 {
                        0b11 => {
                            let L = (data >> 7) & 1;
                            let Rm = (data >> 3) & 15;
                            match L {
                                0b0 => {
                                    IclassBxT1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassBlxRT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        op0 if op0 != 0b11 => {
                            let op = (data >> 8) & 3;
                            let D = (data >> 7) & 1;
                            let Rs = (data >> 3) & 15;
                            let Rd = (data >> 0) & 7;
                            match (op, D, Rs, Rd) {
                                (0b0, _, 0b1101, _) => {
                                    IclassAddSpRT1::decode(data as u32, decoder)
                                }
                                (0b0, _, Rs, _) if ((D << 3) | (Rd << 0)) == 0b1101 && Rs != 0b1101 => {
                                    IclassAddSpRT2::decode(data as u32, decoder)
                                }
                                (0b0, _, Rs, _) if ((D << 3) | (Rd << 0)) != 0b1101 && Rs != 0b1101 => {
                                    IclassAddRT2::decode(data as u32, decoder)
                                }
                                (0b1, _, _, _) => {
                                    IclassCmpRT2::decode(data as u32, decoder)
                                }
                                (0b10, _, _, _) => {
                                    IclassMovRT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                op0 if op0 & 0b111110 == 0b010010 => {
                    let Rt = (data >> 8) & 7;
                    let imm8 = (data >> 0) & 255;
                    IclassLdrLT1::decode(data as u32, decoder)
                }
                op0 if op0 & 0b111100 == 0b010100 => {
                    let L = (data >> 11) & 1;
                    let B = (data >> 10) & 1;
                    let H = (data >> 9) & 1;
                    let Rm = (data >> 6) & 7;
                    let Rn = (data >> 3) & 7;
                    let Rt = (data >> 0) & 7;
                    match (L, B, H) {
                        (0b0, 0b0, 0b0) => {
                            IclassStrRT1::decode(data as u32, decoder)
                        }
                        (0b0, 0b0, 0b1) => {
                            IclassStrhRT1::decode(data as u32, decoder)
                        }
                        (0b0, 0b1, 0b0) => {
                            IclassStrbRT1::decode(data as u32, decoder)
                        }
                        (0b0, 0b1, 0b1) => {
                            IclassLdrsbRT1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0, 0b0) => {
                            IclassLdrRT1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0, 0b1) => {
                            IclassLdrhRT1::decode(data as u32, decoder)
                        }
                        (0b1, 0b1, 0b0) => {
                            IclassLdrbRT1::decode(data as u32, decoder)
                        }
                        (0b1, 0b1, 0b1) => {
                            IclassLdrshRT1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                op0 if op0 & 0b111100 == 0b100000 => {
                    let L = (data >> 11) & 1;
                    let imm5 = (data >> 6) & 31;
                    let Rn = (data >> 3) & 7;
                    let Rt = (data >> 0) & 7;
                    match L {
                        0b0 => {
                            IclassStrhIT1::decode(data as u32, decoder)
                        }
                        0b1 => {
                            IclassLdrhIT1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                op0 if op0 & 0b111100 == 0b100100 => {
                    let L = (data >> 11) & 1;
                    let Rt = (data >> 8) & 7;
                    let imm8 = (data >> 0) & 255;
                    match L {
                        0b0 => {
                            IclassStrIT2::decode(data as u32, decoder)
                        }
                        0b1 => {
                            IclassLdrIT2::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                op0 if op0 & 0b111100 == 0b101000 => {
                    let SP = (data >> 11) & 1;
                    let Rd = (data >> 8) & 7;
                    let imm8 = (data >> 0) & 255;
                    match SP {
                        0b0 => {
                            IclassAdrT1::decode(data as u32, decoder)
                        }
                        0b1 => {
                            IclassAddSpIT1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                op0 if op0 & 0b111100 == 0b101100 => {
                    let op0 = (data >> 8) & 15;
                    let op1 = (data >> 6) & 3;
                    let op2 = (data >> 5) & 1;
                    let op3 = (data >> 0) & 15;
                    match (op0, op1, op2, op3) {
                        (0b110, 0b0, 0b0, _) => {
                            let imm1 = (data >> 3) & 1;
                            IclassSetpanT1::decode(data as u32, decoder)
                        }
                        (0b110, 0b0, 0b1, _) => {
                            unreachable!("unallocated")}
                        (0b110, 0b1, _, _) => {
                            let op = (data >> 5) & 1;
                            let flags = (data >> 0) & 31;
                            match (op, flags) {
                                (0b1, flags) if flags & 0b10000 == 0b00000 => {
                                    IclassCpsidT1As::decode(data as u32, decoder)
                                }
                                (0b1, flags) if flags & 0b10000 == 0b10000 => {
                                    IclassCpsidT1As::decode(data as u32, decoder)
                                }
                                (0b0, _) => {
                                    IclassSetendT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b1010, 0b10, _, _) => {
                            let imm6 = (data >> 0) & 63;
                            IclassHltT1::decode(data as u32, decoder)
                        }
                        (0b1010, op1, _, _) if op1 != 0b10 => {
                            let op = (data >> 6) & 3;
                            let Rm = (data >> 3) & 7;
                            let Rd = (data >> 0) & 7;
                            match op {
                                0b0 => {
                                    IclassRevT1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassRev16T1::decode(data as u32, decoder)
                                }
                                0b11 => {
                                    IclassRevshT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b110, op1, _, _) if op1 & 0b10 == 0b10 => {
                            unreachable!("unallocated")}
                        (0b1111, _, _, 0b00) => {
                            let hint = (data >> 4) & 15;
                            match hint {
                                0b00 => {
                                    IclassNopT1::decode(data as u32, decoder)
                                }
                                0b01 => {
                                    IclassYieldT1::decode(data as u32, decoder)
                                }
                                0b10 => {
                                    IclassWfeT1::decode(data as u32, decoder)
                                }
                                0b11 => {
                                    IclassWfiT1::decode(data as u32, decoder)
                                }
                                0b100 => {
                                    IclassSevT1::decode(data as u32, decoder)
                                }
                                0b101 => {
                                    IclassSevlT1::decode(data as u32, decoder)
                                }
                                hint if hint & 0b1110 == 0b0110 => {
                                    Err(DecoderError::Unknown)?
                                }
                                hint if hint & 0b1000 == 0b1000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b1111, _, _, op3) if op3 != 0b0 => {
                            let firstcond = (data >> 4) & 15;
                            let mask = (data >> 0) & 15;
                            IclassItT1::decode(data as u32, decoder)
                        }
                        (0b00, _, _, _) => {
                            let S = (data >> 7) & 1;
                            let imm7 = (data >> 0) & 127;
                            match S {
                                0b0 => {
                                    IclassAddSpIT2::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassSubSpIT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b10, _, _, _) => {
                            let U = (data >> 7) & 1;
                            let B = (data >> 6) & 1;
                            let Rm = (data >> 3) & 7;
                            let Rd = (data >> 0) & 7;
                            match (U, B) {
                                (0b0, 0b0) => {
                                    IclassSxthT1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1) => {
                                    IclassSxtbT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0) => {
                                    IclassUxthT1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1) => {
                                    IclassUxtbT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b111, _, _, _) => {
                            unreachable!("unallocated")}
                        (0b1000, _, _, _) => {
                            unreachable!("unallocated")}
                        (0b1110, _, _, _) => {
                            let imm8 = (data >> 0) & 255;
                            IclassBkptT1::decode(data as u32, decoder)
                        }
                        (op0, _, _, _) if op0 & 0b110 == 0b100 => {
                            let L = (data >> 11) & 1;
                            let P = (data >> 8) & 1;
                            let register_list = (data >> 0) & 255;
                            match L {
                                0b0 => {
                                    IclassPushT1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassPopT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (op0, _, _, _) if op0 & 0b101 == 0b001 => {
                            let op = (data >> 11) & 1;
                            let i = (data >> 9) & 1;
                            let imm5 = (data >> 3) & 31;
                            let Rn = (data >> 0) & 7;
                            match op {
                                0b0 => {
                                    IclassCbnzT1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassCbnzT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                op0 if op0 & 0b111100 == 0b110000 => {
                    let L = (data >> 11) & 1;
                    let Rn = (data >> 8) & 7;
                    let register_list = (data >> 0) & 255;
                    match L {
                        0b0 => {
                            IclassStmT1::decode(data as u32, decoder)
                        }
                        0b1 => {
                            IclassLdmT1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                op0 if op0 & 0b111100 == 0b110100 => {
                    let op0 = (data >> 8) & 15;
                    match op0 {
                        op0 if op0 & 0b1110 == 0b1110 => {
                            let S = (data >> 8) & 1;
                            let imm8 = (data >> 0) & 255;
                            match S {
                                0b0 => {
                                    IclassUdfT1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassSvcT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        op0 if op0 & 0b1110 != 0b1110 => {
                            let cond = (data >> 8) & 15;
                            let imm8 = (data >> 0) & 255;
                            IclassBT1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                op0 if op0 & 0b111000 == 0b011000 => {
                    let B = (data >> 12) & 1;
                    let L = (data >> 11) & 1;
                    let imm5 = (data >> 6) & 31;
                    let Rn = (data >> 3) & 7;
                    let Rt = (data >> 0) & 7;
                    match (B, L) {
                        (0b0, 0b0) => {
                            IclassStrIT1::decode(data as u32, decoder)
                        }
                        (0b0, 0b1) => {
                            IclassLdrIT1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0) => {
                            IclassStrbIT1::decode(data as u32, decoder)
                        }
                        (0b1, 0b1) => {
                            IclassLdrbIT1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                op0 if op0 & 0b110000 == 0b000000 => {
                    let op0 = (data >> 13) & 1;
                    let op1 = (data >> 11) & 3;
                    let op2 = (data >> 10) & 1;
                    match (op0, op1, op2) {
                        (0b0, 0b11, 0b0) => {
                            let S = (data >> 9) & 1;
                            let Rm = (data >> 6) & 7;
                            let Rn = (data >> 3) & 7;
                            let Rd = (data >> 0) & 7;
                            match S {
                                0b0 => {
                                    IclassAddRT1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassSubRT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b0, 0b11, 0b1) => {
                            let S = (data >> 9) & 1;
                            let imm3 = (data >> 6) & 7;
                            let Rn = (data >> 3) & 7;
                            let Rd = (data >> 0) & 7;
                            match S {
                                0b0 => {
                                    IclassAddIT1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassSubIT1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b0, op1, _) if op1 != 0b11 => {
                            let op = (data >> 11) & 3;
                            let imm5 = (data >> 6) & 31;
                            let Rm = (data >> 3) & 7;
                            let Rd = (data >> 0) & 7;
                            IclassMovRT2::decode(data as u32, decoder)
                        }
                        (0b1, _, _) => {
                            let op = (data >> 11) & 3;
                            let Rd = (data >> 8) & 7;
                            let imm8 = (data >> 0) & 255;
                            match op {
                                0b0 => {
                                    IclassMovIT1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassCmpIT1::decode(data as u32, decoder)
                                }
                                0b10 => {
                                    IclassAddIT2::decode(data as u32, decoder)
                                }
                                0b11 => {
                                    IclassSubIT2::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                _ => todo!(),
            }}
        _ => todo!(),
    }
}