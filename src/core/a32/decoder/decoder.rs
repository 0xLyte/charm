#![allow(non_snake_case)]
#![allow(unused)]
use crate::error::*;
use super::super::instructions::*;
use super::super::instruction::Instruction;
use super::super::decoder::Decoder;


pub fn decode(decoder: &mut Decoder) -> Result<Instruction> {
    let (bytes, decoder_data) = decoder.data.split_at(4);
    decoder.data = decoder_data;
    let data = u32::from_le_bytes(bytes.try_into().unwrap());
    

    let cond = (data >> 28) & 15;
    let op0 = (data >> 25) & 7;
    let op1 = (data >> 4) & 1;
    match (cond, op0, op1) {
        (0b1111, op0, _) if op0 & 0b100 == 0b000 => {
            let op0 = (data >> 24) & 7;
            let op1 = (data >> 20) & 1;
            match (op0, op1) {
                (0b100, 0b0) => {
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
                (0b101, 0b0) => {
                    unreachable!("unallocated")}
                (op0, 0b0) if op0 & 0b110 == 0b110 => {
                    unreachable!("unallocated")}
                (op0, _) if op0 & 0b110 == 0b000 => {
                    let op0 = (data >> 20) & 31;
                    let op1 = (data >> 4) & 15;
                    match (op0, op1) {
                        (0b10001, 0b00) => {
                            let imm1 = (data >> 9) & 1;
                            IclassSetpanA1::decode(data as u32, decoder)
                        }
                        (0b10001, 0b01) => {
                            unreachable!("unallocated")}
                        (0b10010, 0b11) => {
                            unreachable!("unallocated")}
                        (0b10010, 0b110) => {
                            unreachable!("unallocated")}
                        (0b10010, 0b111) => {
                            unreachable!("unpredictable")}
                        (0b10011, 0b11) => {
                            unreachable!("unallocated")}
                        (0b10001, op1) if op1 & 0b1110 == 0b0100 => {
                            unreachable!("unallocated")}
                        (0b10011, op1) if op1 & 0b1110 == 0b0110 => {
                            unreachable!("unallocated")}
                        (0b10001, op1) if op1 & 0b1010 == 0b1000 => {
                            unreachable!("unallocated")}
                        (0b10010, op1) if op1 & 0b1010 == 0b1010 => {
                            unreachable!("unallocated")}
                        (0b10011, op1) if op1 & 0b1010 == 0b1010 => {
                            unreachable!("unallocated")}
                        (0b10000, op1) if op1 & 0b10 == 0b00 => {
                            let imod = (data >> 18) & 3;
                            let M = (data >> 17) & 1;
                            let op = (data >> 16) & 1;
                            let E = (data >> 9) & 1;
                            let A = (data >> 8) & 1;
                            let I = (data >> 7) & 1;
                            let F = (data >> 6) & 1;
                            let mode = (data >> 0) & 31;
                            match (imod, M, op, I, F, mode) {
                                (0b0, 0b0, 0b0, _, _, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, 0b0, _, _, _) => {
                                    IclassCpsA1As::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, 0b0, _, _, _) => {
                                    IclassCpsA1As::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, 0b0, _, _, _) => {
                                    IclassCpsA1As::decode(data as u32, decoder)
                                }
                                (0b11, 0b0, 0b0, _, _, _) => {
                                    IclassCpsA1As::decode(data as u32, decoder)
                                }
                                (0b11, 0b1, 0b0, _, _, _) => {
                                    IclassCpsA1As::decode(data as u32, decoder)
                                }
                                (0b1, _, 0b0, _, _, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, _, 0b1, 0b0, 0b0, mode) if mode & 0b10000 == 0b00000 => {
                                    IclassSetendA1::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, 0b0, 0b0, mode) if mode & 0b10000 == 0b10000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, _, 0b1, 0b0, 0b1, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, _, 0b1, 0b1, _, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (op0, 0b10) if op0 & 0b11110 == 0b10010 => {
                            unreachable!("unallocated")}
                        (op0, op1) if op0 & 0b11110 == 0b10000 && op1 & 0b10 == 0b10 => {
                            unreachable!("unallocated")}
                        (op0, op1) if op0 & 0b11110 == 0b10010 && op1 & 0b10 == 0b00 => {
                            unreachable!("unallocated")}
                        (op0, _) if op0 & 0b11100 != 0b10000 => {
                            unreachable!("unallocated")}
                        _ => todo!(),
                    }}
                (op0, _) if op0 & 0b110 == 0b010 => {
                    let op0 = (data >> 23) & 1;
                    let op1 = (data >> 4) & 1;
                    match (op0, op1) {
                        (0b1, 0b0) => {
                            let op0 = (data >> 24) & 1;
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
                                    let U = (data >> 24) & 1;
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
                                    let Q = (data >> 24) & 1;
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
                                    let i = (data >> 24) & 1;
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
                                    let U = (data >> 24) & 1;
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
                            let U = (data >> 24) & 1;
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
                (op0, 0b1) if op0 & 0b100 == 0b100 => {
                    let op0 = (data >> 21) & 31;
                    let op1 = (data >> 4) & 1;
                    match (op0, op1) {
                        (0b1001, _) => {
                            unreachable!("unpredictable")}
                        (0b1011, _) => {
                            let opcode = (data >> 4) & 15;
                            let option = (data >> 0) & 15;
                            match (opcode, option) {
                                (0b100, 0b00) => {
                                    IclassSsbbA1::decode(data as u32, decoder)
                                }
                                (0b100, 0b100) => {
                                    IclassPssbbA1::decode(data as u32, decoder)
                                }
                                (0b100, option) if option & 0b1011 != 0b0000 => {
                                    IclassDsbA1::decode(data as u32, decoder)
                                }
                                (0b00, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b01, _) => {
                                    IclassClrexA1::decode(data as u32, decoder)
                                }
                                (0b101, _) => {
                                    IclassDmbA1::decode(data as u32, decoder)
                                }
                                (0b110, _) => {
                                    IclassIsbA1::decode(data as u32, decoder)
                                }
                                (0b111, _) => {
                                    IclassSbA1::decode(data as u32, decoder)
                                }
                                (opcode, _) if opcode & 0b1110 == 0b0010 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (opcode, _) if opcode & 0b1000 == 0b1000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (op0, _) if op0 & 0b11101 == 0b01101 => {
                            unreachable!("unpredictable")}
                        (op0, _) if op0 & 0b11001 == 0b00001 => {
                            unreachable!("unpredictable")}
                        (op0, 0b0) if op0 & 0b10001 == 0b10000 => {
                            let D = (data >> 24) & 1;
                            let U = (data >> 23) & 1;
                            let o2 = (data >> 22) & 1;
                            let Rn = (data >> 16) & 15;
                            let imm5 = (data >> 7) & 31;
                            let stype = (data >> 5) & 3;
                            let Rm = (data >> 0) & 15;
                            match (D, o2, imm5, stype) {
                                (0b0, 0b0, _, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassPliRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassPliRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassPldRA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassPldRA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassPldRA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassPldRA1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (op0, 0b0) if op0 & 0b10001 == 0b10001 => {
                            unreachable!("unpredictable")}
                        (op0, _) if op0 & 0b10001 == 0b00000 => {
                            let D = (data >> 24) & 1;
                            let U = (data >> 23) & 1;
                            let R = (data >> 22) & 1;
                            let Rn = (data >> 16) & 15;
                            let imm12 = (data >> 0) & 4095;
                            match (D, R, Rn) {
                                (0b1, 0b0, Rn) if Rn != 0b1111 => {
                                    IclassPldIA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, Rn) if Rn != 0b1111 => {
                                    IclassPldIA1::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (0b0, 0b1, _) => {
                                    IclassPliIA1::decode(data as u32, decoder)
                                }
                                (0b1, _, 0b1111) => {
                                    IclassPldLA1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (op0, 0b1) if op0 & 0b10000 == 0b10000 => {
                            unreachable!("unallocated")}
                        _ => todo!(),
                    }}
                _ => todo!(),
            }}
        (cond, 0b11, 0b0) if cond != 0b1111 => {
            let cond = (data >> 28) & 15;
            let P = (data >> 24) & 1;
            let U = (data >> 23) & 1;
            let op2 = (data >> 22) & 1;
            let W = (data >> 21) & 1;
            let op1 = (data >> 20) & 1;
            let Rn = (data >> 16) & 15;
            let Rt = (data >> 12) & 15;
            let imm5 = (data >> 7) & 31;
            let stype = (data >> 5) & 3;
            let Rm = (data >> 0) & 15;
            match (P, op2, W, op1) {
                (0b0, 0b0, 0b0, 0b0) => {
                    IclassStrRA1Off::decode(data as u32, decoder)
                }
                (0b0, 0b0, 0b0, 0b1) => {
                    IclassLdrRA1Off::decode(data as u32, decoder)
                }
                (0b0, 0b0, 0b1, 0b0) => {
                    IclassStrtA2::decode(data as u32, decoder)
                }
                (0b0, 0b0, 0b1, 0b1) => {
                    IclassLdrtA2::decode(data as u32, decoder)
                }
                (0b0, 0b1, 0b0, 0b0) => {
                    IclassStrbRA1Off::decode(data as u32, decoder)
                }
                (0b0, 0b1, 0b0, 0b1) => {
                    IclassLdrbRA1Off::decode(data as u32, decoder)
                }
                (0b0, 0b1, 0b1, 0b0) => {
                    IclassStrbtA2::decode(data as u32, decoder)
                }
                (0b0, 0b1, 0b1, 0b1) => {
                    IclassLdrbtA2::decode(data as u32, decoder)
                }
                (0b1, 0b0, 0b0, 0b0) => {
                    IclassStrRA1Off::decode(data as u32, decoder)
                }
                (0b1, 0b0, 0b0, 0b1) => {
                    IclassLdrRA1Off::decode(data as u32, decoder)
                }
                (0b1, 0b0, 0b1, 0b0) => {
                    IclassStrRA1Off::decode(data as u32, decoder)
                }
                (0b1, 0b0, 0b1, 0b1) => {
                    IclassLdrRA1Off::decode(data as u32, decoder)
                }
                (0b1, 0b1, 0b0, 0b0) => {
                    IclassStrbRA1Off::decode(data as u32, decoder)
                }
                (0b1, 0b1, 0b0, 0b1) => {
                    IclassLdrbRA1Off::decode(data as u32, decoder)
                }
                (0b1, 0b1, 0b1, 0b0) => {
                    IclassStrbRA1Off::decode(data as u32, decoder)
                }
                (0b1, 0b1, 0b1, 0b1) => {
                    IclassLdrbRA1Off::decode(data as u32, decoder)
                }
                _ => todo!(),
            }}
        (cond, 0b11, 0b1) if cond != 0b1111 => {
            let op0 = (data >> 20) & 31;
            let op1 = (data >> 5) & 7;
            match (op0, op1) {
                (0b1000, 0b1) => {
                    unreachable!("unallocated")}
                (0b1000, 0b101) => {
                    let cond = (data >> 28) & 15;
                    let Rn = (data >> 16) & 15;
                    let Rd = (data >> 12) & 15;
                    let Rm = (data >> 0) & 15;
                    IclassSelA1::decode(data as u32, decoder)
                }
                (0b11000, 0b0) => {
                    let cond = (data >> 28) & 15;
                    let Rd = (data >> 16) & 15;
                    let Ra = (data >> 12) & 15;
                    let Rm = (data >> 8) & 15;
                    let Rn = (data >> 0) & 15;
                    match Ra {
                        0b1111 => {
                            IclassUsad8A1::decode(data as u32, decoder)
                        }
                        Ra if Ra != 0b1111 => {
                            IclassUsada8A1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                (0b11001, 0b0) => {
                    unreachable!("unallocated")}
                (0b11110, 0b111) => {
                    unreachable!("unallocated")}
                (0b11111, 0b111) => {
                    let cond = (data >> 28) & 15;
                    let imm12 = (data >> 8) & 4095;
                    let imm4 = (data >> 0) & 15;
                    match cond {
                        0b1110 => {
                            IclassUdfA1::decode(data as u32, decoder)
                        }
                        cond if cond & 0b1110 != 0b1110 => {
                            Err(DecoderError::Unknown)?
                        }
                        _ => todo!(),
                    }}
                (0b1001, op1) if op1 & 0b11 != 0b11 => {
                    unreachable!("unallocated")}
                (0b1000, op1) if op1 & 0b1 == 0b0 => {
                    let cond = (data >> 28) & 15;
                    let Rn = (data >> 16) & 15;
                    let Rd = (data >> 12) & 15;
                    let imm5 = (data >> 7) & 31;
                    let tb = (data >> 6) & 1;
                    let Rm = (data >> 0) & 15;
                    match tb {
                        0b0 => {
                            IclassPkhbtA1::decode(data as u32, decoder)
                        }
                        0b1 => {
                            IclassPkhbtA1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                (op0, 0b1) if op0 & 0b11110 == 0b01100 => {
                    unreachable!("unallocated")}
                (op0, 0b111) if op0 & 0b11110 == 0b11010 => {
                    unreachable!("unallocated")}
                (op0, op1) if op0 & 0b11110 == 0b11000 && op1 & 0b110 == 0b100 => {
                    unreachable!("unallocated")}
                (op0, op1) if op0 & 0b11110 == 0b11100 && op1 & 0b11 == 0b00 => {
                    let cond = (data >> 28) & 15;
                    let msb = (data >> 16) & 31;
                    let Rd = (data >> 12) & 15;
                    let lsb = (data >> 7) & 31;
                    let Rn = (data >> 0) & 15;
                    match Rn {
                        0b1111 => {
                            IclassBfcA1::decode(data as u32, decoder)
                        }
                        Rn if Rn != 0b1111 => {
                            IclassBfiA1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                (op0, op1) if op0 & 0b11110 == 0b01100 && op1 & 0b1 == 0b0 => {
                    unreachable!("unallocated")}
                (op0, 0b1) if op0 & 0b11011 == 0b01010 => {
                    let cond = (data >> 28) & 15;
                    let U = (data >> 22) & 1;
                    let sat_imm = (data >> 16) & 15;
                    let Rd = (data >> 12) & 15;
                    let Rn = (data >> 0) & 15;
                    match U {
                        0b0 => {
                            IclassSsat16A1::decode(data as u32, decoder)
                        }
                        0b1 => {
                            IclassUsat16A1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                (op0, 0b101) if op0 & 0b11011 == 0b01010 => {
                    unreachable!("unallocated")}
                (op0, op1) if op0 & 0b11011 == 0b01011 && op1 & 0b11 == 0b01 => {
                    let cond = (data >> 28) & 15;
                    let o1 = (data >> 22) & 1;
                    let Rd = (data >> 12) & 15;
                    let o2 = (data >> 7) & 1;
                    let Rm = (data >> 0) & 15;
                    match (o1, o2) {
                        (0b0, 0b0) => {
                            IclassRevA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b1) => {
                            IclassRev16A1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0) => {
                            IclassRbitA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b1) => {
                            IclassRevshA1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                (op0, 0b1) if op0 & 0b11010 == 0b11000 => {
                    unreachable!("unallocated")}
                (op0, 0b11) if op0 & 0b11010 == 0b11010 => {
                    unreachable!("unallocated")}
                (op0, op1) if op0 & 0b11010 == 0b11010 && op1 & 0b11 == 0b10 => {
                    let cond = (data >> 28) & 15;
                    let U = (data >> 22) & 1;
                    let widthm1 = (data >> 16) & 31;
                    let Rd = (data >> 12) & 15;
                    let lsb = (data >> 7) & 31;
                    let Rn = (data >> 0) & 15;
                    match U {
                        0b0 => {
                            IclassSbfxA1::decode(data as u32, decoder)
                        }
                        0b1 => {
                            IclassUbfxA1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                (op0, op1) if op0 & 0b11010 == 0b11000 && op1 & 0b10 == 0b10 => {
                    unreachable!("unallocated")}
                (op0, op1) if op0 & 0b11010 == 0b11010 && op1 & 0b10 == 0b00 => {
                    unreachable!("unallocated")}
                (op0, op1) if op0 & 0b11010 == 0b01010 && op1 & 0b1 == 0b0 => {
                    let cond = (data >> 28) & 15;
                    let U = (data >> 22) & 1;
                    let sat_imm = (data >> 16) & 31;
                    let Rd = (data >> 12) & 15;
                    let imm5 = (data >> 7) & 31;
                    let sh = (data >> 6) & 1;
                    let Rn = (data >> 0) & 15;
                    match (U, sh) {
                        (0b0, 0b0) => {
                            IclassSsatA1Asr::decode(data as u32, decoder)
                        }
                        (0b0, 0b1) => {
                            IclassSsatA1Asr::decode(data as u32, decoder)
                        }
                        (0b1, 0b0) => {
                            IclassUsatA1Asr::decode(data as u32, decoder)
                        }
                        (0b1, 0b1) => {
                            IclassUsatA1Asr::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                (op0, 0b11) if op0 & 0b11000 == 0b01000 => {
                    let cond = (data >> 28) & 15;
                    let U = (data >> 22) & 1;
                    let op = (data >> 20) & 3;
                    let Rn = (data >> 16) & 15;
                    let Rd = (data >> 12) & 15;
                    let rotate = (data >> 10) & 3;
                    let Rm = (data >> 0) & 15;
                    match (U, op, Rn) {
                        (0b0, 0b0, 0b1111) => {
                            IclassSxtb16A1::decode(data as u32, decoder)
                        }
                        (0b0, 0b10, 0b1111) => {
                            IclassSxtbA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b11, 0b1111) => {
                            IclassSxthA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0, 0b1111) => {
                            IclassUxtb16A1::decode(data as u32, decoder)
                        }
                        (0b1, 0b10, 0b1111) => {
                            IclassUxtbA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b11, 0b1111) => {
                            IclassUxthA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b0, Rn) if Rn != 0b1111 => {
                            IclassSxtab16A1::decode(data as u32, decoder)
                        }
                        (0b0, 0b10, Rn) if Rn != 0b1111 => {
                            IclassSxtabA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b11, Rn) if Rn != 0b1111 => {
                            IclassSxtahA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0, Rn) if Rn != 0b1111 => {
                            IclassUxtab16A1::decode(data as u32, decoder)
                        }
                        (0b1, 0b10, Rn) if Rn != 0b1111 => {
                            IclassUxtabA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b11, Rn) if Rn != 0b1111 => {
                            IclassUxtahA1::decode(data as u32, decoder)
                        }
                        (_, 0b1, _) => {
                            Err(DecoderError::Unknown)?
                        }
                        _ => todo!(),
                    }}
                (op0, 0b111) if op0 & 0b11000 == 0b01000 => {
                    unreachable!("unallocated")}
                (op0, _) if op0 & 0b11000 == 0b00000 => {
                    let cond = (data >> 28) & 15;
                    let op1 = (data >> 20) & 7;
                    let Rn = (data >> 16) & 15;
                    let Rd = (data >> 12) & 15;
                    let B = (data >> 7) & 1;
                    let op2 = (data >> 5) & 3;
                    let Rm = (data >> 0) & 15;
                    match (op1, B, op2) {
                        (0b1, 0b0, 0b0) => {
                            IclassSadd16A1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0, 0b1) => {
                            IclassSasxA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0, 0b10) => {
                            IclassSsaxA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0, 0b11) => {
                            IclassSsub16A1::decode(data as u32, decoder)
                        }
                        (0b1, 0b1, 0b0) => {
                            IclassSadd8A1::decode(data as u32, decoder)
                        }
                        (0b1, 0b1, 0b11) => {
                            IclassSsub8A1::decode(data as u32, decoder)
                        }
                        (0b10, 0b0, 0b0) => {
                            IclassQadd16A1::decode(data as u32, decoder)
                        }
                        (0b10, 0b0, 0b1) => {
                            IclassQasxA1::decode(data as u32, decoder)
                        }
                        (0b10, 0b0, 0b10) => {
                            IclassQsaxA1::decode(data as u32, decoder)
                        }
                        (0b10, 0b0, 0b11) => {
                            IclassQsub16A1::decode(data as u32, decoder)
                        }
                        (0b10, 0b1, 0b0) => {
                            IclassQadd8A1::decode(data as u32, decoder)
                        }
                        (0b10, 0b1, 0b11) => {
                            IclassQsub8A1::decode(data as u32, decoder)
                        }
                        (0b11, 0b0, 0b0) => {
                            IclassShadd16A1::decode(data as u32, decoder)
                        }
                        (0b11, 0b0, 0b1) => {
                            IclassShasxA1::decode(data as u32, decoder)
                        }
                        (0b11, 0b0, 0b10) => {
                            IclassShsaxA1::decode(data as u32, decoder)
                        }
                        (0b11, 0b0, 0b11) => {
                            IclassShsub16A1::decode(data as u32, decoder)
                        }
                        (0b11, 0b1, 0b0) => {
                            IclassShadd8A1::decode(data as u32, decoder)
                        }
                        (0b11, 0b1, 0b11) => {
                            IclassShsub8A1::decode(data as u32, decoder)
                        }
                        (0b101, 0b0, 0b0) => {
                            IclassUadd16A1::decode(data as u32, decoder)
                        }
                        (0b101, 0b0, 0b1) => {
                            IclassUasxA1::decode(data as u32, decoder)
                        }
                        (0b101, 0b0, 0b10) => {
                            IclassUsaxA1::decode(data as u32, decoder)
                        }
                        (0b101, 0b0, 0b11) => {
                            IclassUsub16A1::decode(data as u32, decoder)
                        }
                        (0b101, 0b1, 0b0) => {
                            IclassUadd8A1::decode(data as u32, decoder)
                        }
                        (0b101, 0b1, 0b11) => {
                            IclassUsub8A1::decode(data as u32, decoder)
                        }
                        (0b110, 0b0, 0b0) => {
                            IclassUqadd16A1::decode(data as u32, decoder)
                        }
                        (0b110, 0b0, 0b1) => {
                            IclassUqasxA1::decode(data as u32, decoder)
                        }
                        (0b110, 0b0, 0b10) => {
                            IclassUqsaxA1::decode(data as u32, decoder)
                        }
                        (0b110, 0b0, 0b11) => {
                            IclassUqsub16A1::decode(data as u32, decoder)
                        }
                        (0b110, 0b1, 0b0) => {
                            IclassUqadd8A1::decode(data as u32, decoder)
                        }
                        (0b110, 0b1, 0b11) => {
                            IclassUqsub8A1::decode(data as u32, decoder)
                        }
                        (0b111, 0b0, 0b0) => {
                            IclassUhadd16A1::decode(data as u32, decoder)
                        }
                        (0b111, 0b0, 0b1) => {
                            IclassUhasxA1::decode(data as u32, decoder)
                        }
                        (0b111, 0b0, 0b10) => {
                            IclassUhsaxA1::decode(data as u32, decoder)
                        }
                        (0b111, 0b0, 0b11) => {
                            IclassUhsub16A1::decode(data as u32, decoder)
                        }
                        (0b111, 0b1, 0b0) => {
                            IclassUhadd8A1::decode(data as u32, decoder)
                        }
                        (0b111, 0b1, 0b11) => {
                            IclassUhsub8A1::decode(data as u32, decoder)
                        }
                        (op1, 0b1, 0b1) if op1 & 0b11 != 0b00 => {
                            Err(DecoderError::Unknown)?
                        }
                        (op1, 0b1, 0b10) if op1 & 0b11 != 0b00 => {
                            Err(DecoderError::Unknown)?
                        }
                        (op1, _, _) if op1 & 0b11 == 0b00 => {
                            Err(DecoderError::Unknown)?
                        }
                        _ => todo!(),
                    }}
                (op0, _) if op0 & 0b11000 == 0b10000 => {
                    let cond = (data >> 28) & 15;
                    let op1 = (data >> 20) & 7;
                    let Rd = (data >> 16) & 15;
                    let Ra = (data >> 12) & 15;
                    let Rm = (data >> 8) & 15;
                    let op2 = (data >> 5) & 7;
                    let Rn = (data >> 0) & 15;
                    match (op1, Ra, op2) {
                        (0b0, 0b1111, 0b0) => {
                            IclassSmuadA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b1111, 0b1) => {
                            IclassSmuadA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b1111, 0b10) => {
                            IclassSmusdA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b1111, 0b11) => {
                            IclassSmusdA1::decode(data as u32, decoder)
                        }
                        (0b101, 0b1111, 0b0) => {
                            IclassSmmulA1::decode(data as u32, decoder)
                        }
                        (0b101, 0b1111, 0b1) => {
                            IclassSmmulA1::decode(data as u32, decoder)
                        }
                        (0b0, Ra, 0b0) if Ra != 0b1111 => {
                            IclassSmladA1::decode(data as u32, decoder)
                        }
                        (0b0, Ra, 0b1) if Ra != 0b1111 => {
                            IclassSmladA1::decode(data as u32, decoder)
                        }
                        (0b0, Ra, 0b10) if Ra != 0b1111 => {
                            IclassSmlsdA1::decode(data as u32, decoder)
                        }
                        (0b0, Ra, 0b11) if Ra != 0b1111 => {
                            IclassSmlsdA1::decode(data as u32, decoder)
                        }
                        (0b101, Ra, 0b0) if Ra != 0b1111 => {
                            IclassSmmlaA1::decode(data as u32, decoder)
                        }
                        (0b101, Ra, 0b1) if Ra != 0b1111 => {
                            IclassSmmlaA1::decode(data as u32, decoder)
                        }
                        (0b1, _, 0b0) => {
                            IclassSdivA1::decode(data as u32, decoder)
                        }
                        (0b11, _, 0b0) => {
                            IclassUdivA1::decode(data as u32, decoder)
                        }
                        (0b100, _, 0b0) => {
                            IclassSmlaldA1::decode(data as u32, decoder)
                        }
                        (0b100, _, 0b1) => {
                            IclassSmlaldA1::decode(data as u32, decoder)
                        }
                        (0b100, _, 0b10) => {
                            IclassSmlsldA1::decode(data as u32, decoder)
                        }
                        (0b100, _, 0b11) => {
                            IclassSmlsldA1::decode(data as u32, decoder)
                        }
                        (0b101, _, 0b110) => {
                            IclassSmmlsA1::decode(data as u32, decoder)
                        }
                        (0b101, _, 0b111) => {
                            IclassSmmlsA1::decode(data as u32, decoder)
                        }
                        (0b101, _, op2) if op2 & 0b110 == 0b010 => {
                            Err(DecoderError::Unknown)?
                        }
                        (0b101, _, op2) if op2 & 0b110 == 0b100 => {
                            Err(DecoderError::Unknown)?
                        }
                        (0b10, _, op2) if op2 & 0b100 == 0b000 => {
                            Err(DecoderError::Unknown)?
                        }
                        (0b100, _, op2) if op2 & 0b100 == 0b100 => {
                            Err(DecoderError::Unknown)?
                        }
                        (op1, _, _) if op1 & 0b110 == 0b110 => {
                            Err(DecoderError::Unknown)?
                        }
                        (op1, _, 0b10) if op1 & 0b101 == 0b001 => {
                            Err(DecoderError::Unknown)?
                        }
                        (op1, _, op2) if op1 & 0b101 == 0b001 && op2 & 0b101 == 0b001 => {
                            Err(DecoderError::Unknown)?
                        }
                        (op1, _, op2) if op1 & 0b100 == 0b000 && op2 & 0b100 == 0b100 => {
                            Err(DecoderError::Unknown)?
                        }
                        _ => todo!(),
                    }}
                (op0, 0b101) if op0 & 0b1110 == 0b1100 => {
                    unreachable!("unallocated")}
                _ => todo!(),
            }}
        (cond, 0b10, _) if cond != 0b1111 => {
            let cond = (data >> 28) & 15;
            let P = (data >> 24) & 1;
            let U = (data >> 23) & 1;
            let op2 = (data >> 22) & 1;
            let W = (data >> 21) & 1;
            let op1 = (data >> 20) & 1;
            let Rn = (data >> 16) & 15;
            let Rt = (data >> 12) & 15;
            let imm12 = (data >> 0) & 4095;
            match (P, op2, W, op1, Rn) {
                (_, 0b0, _, 0b1, 0b1111) if ((P << 1) | (W << 0)) != 0b1 => {
                    IclassLdrLA1::decode(data as u32, decoder)
                }
                (_, 0b1, _, 0b1, 0b1111) if ((P << 1) | (W << 0)) != 0b1 => {
                    IclassLdrbLA1::decode(data as u32, decoder)
                }
                (_, 0b0, _, 0b1, Rn) if ((P << 1) | (W << 0)) == 0b0 && Rn != 0b1111 => {
                    IclassLdrIA1Off::decode(data as u32, decoder)
                }
                (_, 0b1, _, 0b1, Rn) if ((P << 1) | (W << 0)) == 0b0 && Rn != 0b1111 => {
                    IclassLdrbIA1Off::decode(data as u32, decoder)
                }
                (_, 0b0, _, 0b1, Rn) if ((P << 1) | (W << 0)) == 0b10 && Rn != 0b1111 => {
                    IclassLdrIA1Off::decode(data as u32, decoder)
                }
                (_, 0b1, _, 0b1, Rn) if ((P << 1) | (W << 0)) == 0b10 && Rn != 0b1111 => {
                    IclassLdrbIA1Off::decode(data as u32, decoder)
                }
                (_, 0b0, _, 0b1, Rn) if ((P << 1) | (W << 0)) == 0b11 && Rn != 0b1111 => {
                    IclassLdrIA1Off::decode(data as u32, decoder)
                }
                (_, 0b1, _, 0b1, Rn) if ((P << 1) | (W << 0)) == 0b11 && Rn != 0b1111 => {
                    IclassLdrbIA1Off::decode(data as u32, decoder)
                }
                (_, 0b0, _, 0b0, _) if ((P << 1) | (W << 0)) == 0b0 => {
                    IclassStrIA1Off::decode(data as u32, decoder)
                }
                (_, 0b1, _, 0b0, _) if ((P << 1) | (W << 0)) == 0b0 => {
                    IclassStrbIA1Off::decode(data as u32, decoder)
                }
                (_, 0b0, _, 0b0, _) if ((P << 1) | (W << 0)) == 0b1 => {
                    IclassStrtA1::decode(data as u32, decoder)
                }
                (_, 0b0, _, 0b1, _) if ((P << 1) | (W << 0)) == 0b1 => {
                    IclassLdrtA1::decode(data as u32, decoder)
                }
                (_, 0b1, _, 0b0, _) if ((P << 1) | (W << 0)) == 0b1 => {
                    IclassStrbtA1::decode(data as u32, decoder)
                }
                (_, 0b1, _, 0b1, _) if ((P << 1) | (W << 0)) == 0b1 => {
                    IclassLdrbtA1::decode(data as u32, decoder)
                }
                (_, 0b0, _, 0b0, _) if ((P << 1) | (W << 0)) == 0b10 => {
                    IclassStrIA1Off::decode(data as u32, decoder)
                }
                (_, 0b1, _, 0b0, _) if ((P << 1) | (W << 0)) == 0b10 => {
                    IclassStrbIA1Off::decode(data as u32, decoder)
                }
                (_, 0b0, _, 0b0, _) if ((P << 1) | (W << 0)) == 0b11 => {
                    IclassStrIA1Off::decode(data as u32, decoder)
                }
                (_, 0b1, _, 0b0, _) if ((P << 1) | (W << 0)) == 0b11 => {
                    IclassStrbIA1Off::decode(data as u32, decoder)
                }
                _ => todo!(),
            }}
        (cond, op0, _) if cond != 0b1111 && op0 & 0b110 == 0b000 => {
            let op0 = (data >> 25) & 1;
            let op1 = (data >> 20) & 31;
            let op2 = (data >> 7) & 1;
            let op3 = (data >> 5) & 3;
            let op4 = (data >> 4) & 1;
            match (op0, op1, op2, op3, op4) {
                (0b0, op1, 0b1, _, 0b0) if op1 & 0b11001 == 0b10000 => {
                    let cond = (data >> 28) & 15;
                    let opc = (data >> 21) & 3;
                    let Rd = (data >> 16) & 15;
                    let Ra = (data >> 12) & 15;
                    let Rm = (data >> 8) & 15;
                    let M = (data >> 6) & 1;
                    let N = (data >> 5) & 1;
                    let Rn = (data >> 0) & 15;
                    match (opc, M, N) {
                        (0b0, 0b0, 0b0) => {
                            IclassSmlabbA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b0, 0b1) => {
                            IclassSmlabbA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b1, 0b0) => {
                            IclassSmlabbA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b1, 0b1) => {
                            IclassSmlabbA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0, 0b0) => {
                            IclassSmlawbA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0, 0b1) => {
                            IclassSmulwbA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b1, 0b0) => {
                            IclassSmlawbA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b1, 0b1) => {
                            IclassSmulwbA1::decode(data as u32, decoder)
                        }
                        (0b10, 0b0, 0b0) => {
                            IclassSmlalbbA1::decode(data as u32, decoder)
                        }
                        (0b10, 0b0, 0b1) => {
                            IclassSmlalbbA1::decode(data as u32, decoder)
                        }
                        (0b10, 0b1, 0b0) => {
                            IclassSmlalbbA1::decode(data as u32, decoder)
                        }
                        (0b10, 0b1, 0b1) => {
                            IclassSmlalbbA1::decode(data as u32, decoder)
                        }
                        (0b11, 0b0, 0b0) => {
                            IclassSmulbbA1::decode(data as u32, decoder)
                        }
                        (0b11, 0b0, 0b1) => {
                            IclassSmulbbA1::decode(data as u32, decoder)
                        }
                        (0b11, 0b1, 0b0) => {
                            IclassSmulbbA1::decode(data as u32, decoder)
                        }
                        (0b11, 0b1, 0b1) => {
                            IclassSmulbbA1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                (0b0, op1, 0b0, _, 0b1) if op1 & 0b11001 != 0b10000 => {
                    let op0 = (data >> 23) & 3;
                    let op1 = (data >> 20) & 1;
                    match (op0, op1) {
                        (0b10, 0b1) => {
                            let cond = (data >> 28) & 15;
                            let opc = (data >> 21) & 3;
                            let Rn = (data >> 16) & 15;
                            let Rs = (data >> 8) & 15;
                            let stype = (data >> 5) & 3;
                            let Rm = (data >> 0) & 15;
                            match opc {
                                0b0 => {
                                    IclassTstRrA1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassTeqRrA1::decode(data as u32, decoder)
                                }
                                0b10 => {
                                    IclassCmpRrA1::decode(data as u32, decoder)
                                }
                                0b11 => {
                                    IclassCmnRrA1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b11, _) => {
                            let cond = (data >> 28) & 15;
                            let opc = (data >> 21) & 3;
                            let S = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rd = (data >> 12) & 15;
                            let Rs = (data >> 8) & 15;
                            let stype = (data >> 5) & 3;
                            let Rm = (data >> 0) & 15;
                            match (opc, S) {
                                (0b0, 0b0) => {
                                    IclassOrrsRrA1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1) => {
                                    IclassOrrsRrA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0) => {
                                    IclassMovsRrA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1) => {
                                    IclassMovsRrA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0) => {
                                    IclassBicsRrA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1) => {
                                    IclassBicsRrA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b0) => {
                                    IclassMvnsRrA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b1) => {
                                    IclassMvnsRrA1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (op0, _) if op0 & 0b10 == 0b00 => {
                            let cond = (data >> 28) & 15;
                            let opc = (data >> 21) & 7;
                            let S = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rd = (data >> 12) & 15;
                            let Rs = (data >> 8) & 15;
                            let stype = (data >> 5) & 3;
                            let Rm = (data >> 0) & 15;
                            match (opc, S) {
                                (0b0, 0b0) => {
                                    IclassAndsRrA1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1) => {
                                    IclassAndsRrA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0) => {
                                    IclassEorsRrA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1) => {
                                    IclassEorsRrA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0) => {
                                    IclassSubsRrA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1) => {
                                    IclassSubsRrA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b0) => {
                                    IclassRsbsRrA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b1) => {
                                    IclassRsbsRrA1::decode(data as u32, decoder)
                                }
                                (0b100, 0b0) => {
                                    IclassAddsRrA1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1) => {
                                    IclassAddsRrA1::decode(data as u32, decoder)
                                }
                                (0b101, 0b0) => {
                                    IclassAdcsRrA1::decode(data as u32, decoder)
                                }
                                (0b101, 0b1) => {
                                    IclassAdcsRrA1::decode(data as u32, decoder)
                                }
                                (0b110, 0b0) => {
                                    IclassSbcsRrA1::decode(data as u32, decoder)
                                }
                                (0b110, 0b1) => {
                                    IclassSbcsRrA1::decode(data as u32, decoder)
                                }
                                (0b111, 0b0) => {
                                    IclassRscsRrA1::decode(data as u32, decoder)
                                }
                                (0b111, 0b1) => {
                                    IclassRscsRrA1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                (0b0, op1, 0b0, _, _) if op1 & 0b11001 == 0b10000 => {
                    let op0 = (data >> 21) & 3;
                    let op1 = (data >> 4) & 7;
                    match (op0, op1) {
                        (0b0, 0b10) => {
                            unreachable!("unallocated")}
                        (0b0, 0b11) => {
                            unreachable!("unallocated")}
                        (0b1, 0b1) => {
                            let cond = (data >> 28) & 15;
                            let Rm = (data >> 0) & 15;
                            IclassBxA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b10) => {
                            let cond = (data >> 28) & 15;
                            let Rm = (data >> 0) & 15;
                            IclassBxjA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b11) => {
                            let cond = (data >> 28) & 15;
                            let Rm = (data >> 0) & 15;
                            IclassBlxRA1::decode(data as u32, decoder)
                        }
                        (0b11, 0b1) => {
                            let cond = (data >> 28) & 15;
                            let Rd = (data >> 12) & 15;
                            let Rm = (data >> 0) & 15;
                            IclassClzA1::decode(data as u32, decoder)
                        }
                        (0b11, 0b110) => {
                            let cond = (data >> 28) & 15;
                            IclassEretA1::decode(data as u32, decoder)
                        }
                        (op0, 0b110) if op0 != 0b11 => {
                            unreachable!("unallocated")}
                        (op0, op1) if op0 & 0b10 == 0b10 && op1 & 0b110 == 0b010 => {
                            unreachable!("unallocated")}
                        (op0, 0b1) if op0 & 0b1 == 0b0 => {
                            unreachable!("unallocated")}
                        (_, 0b0) => {
                            let cond = (data >> 28) & 15;
                            let opc = (data >> 21) & 3;
                            let mask = (data >> 16) & 15;
                            let Rd = (data >> 12) & 15;
                            let B = (data >> 9) & 1;
                            let m = (data >> 8) & 1;
                            let Rn = (data >> 0) & 15;
                            match (opc, B) {
                                (opc, 0b0) if opc & 0b1 == 0b0 => {
                                    IclassMrsA1As::decode(data as u32, decoder)
                                }
                                (opc, 0b1) if opc & 0b1 == 0b0 => {
                                    IclassMrsBrA1As::decode(data as u32, decoder)
                                }
                                (opc, 0b0) if opc & 0b1 == 0b1 => {
                                    IclassMsrRA1As::decode(data as u32, decoder)
                                }
                                (opc, 0b1) if opc & 0b1 == 0b1 => {
                                    IclassMsrBrA1As::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (_, 0b100) => {
                            let cond = (data >> 28) & 15;
                            let sz = (data >> 21) & 3;
                            let Rn = (data >> 16) & 15;
                            let Rd = (data >> 12) & 15;
                            let C = (data >> 9) & 1;
                            let Rm = (data >> 0) & 15;
                            match (sz, C) {
                                (0b0, 0b0) => {
                                    IclassCrc32bA1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1) => {
                                    IclassCrc32cbA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0) => {
                                    IclassCrc32bA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1) => {
                                    IclassCrc32cbA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0) => {
                                    IclassCrc32bA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1) => {
                                    IclassCrc32cbA1::decode(data as u32, decoder)
                                }
                                (0b11, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (_, 0b101) => {
                            let cond = (data >> 28) & 15;
                            let opc = (data >> 21) & 3;
                            let Rn = (data >> 16) & 15;
                            let Rd = (data >> 12) & 15;
                            let Rm = (data >> 0) & 15;
                            match opc {
                                0b0 => {
                                    IclassQaddA1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassQsubA1::decode(data as u32, decoder)
                                }
                                0b10 => {
                                    IclassQdaddA1::decode(data as u32, decoder)
                                }
                                0b11 => {
                                    IclassQdsubA1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (_, 0b111) => {
                            let cond = (data >> 28) & 15;
                            let opc = (data >> 21) & 3;
                            let imm12 = (data >> 8) & 4095;
                            let imm4 = (data >> 0) & 15;
                            match opc {
                                0b0 => {
                                    IclassHltA1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassBkptA1::decode(data as u32, decoder)
                                }
                                0b10 => {
                                    IclassHvcA1::decode(data as u32, decoder)
                                }
                                0b11 => {
                                    IclassSmcA1As::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                (0b0, op1, _, _, 0b0) if op1 & 0b11001 != 0b10000 => {
                    let op0 = (data >> 23) & 3;
                    let op1 = (data >> 20) & 1;
                    match (op0, op1) {
                        (0b10, 0b1) => {
                            let cond = (data >> 28) & 15;
                            let opc = (data >> 21) & 3;
                            let Rn = (data >> 16) & 15;
                            let imm5 = (data >> 7) & 31;
                            let stype = (data >> 5) & 3;
                            let Rm = (data >> 0) & 15;
                            match (opc, imm5, stype) {
                                (0b0, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassTstRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b0, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassTstRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b1, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassTeqRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b1, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassTeqRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b10, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassCmpRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b10, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassCmpRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b11, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassCmnRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b11, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassCmnRA1Rrx::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b11, _) => {
                            let cond = (data >> 28) & 15;
                            let opc = (data >> 21) & 3;
                            let S = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rd = (data >> 12) & 15;
                            let imm5 = (data >> 7) & 31;
                            let stype = (data >> 5) & 3;
                            let Rm = (data >> 0) & 15;
                            match (opc, S, imm5, stype) {
                                (0b0, 0b0, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassOrrRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassOrrRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassOrrRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassOrrRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassMovRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassMovRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassMovRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassMovRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassBicRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassBicRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassBicRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassBicRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b11, 0b0, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassMvnRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b11, 0b0, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassMvnRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b11, 0b1, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassMvnRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b11, 0b1, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassMvnRA1Rrx::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (op0, _) if op0 & 0b10 == 0b00 => {
                            let cond = (data >> 28) & 15;
                            let opc = (data >> 21) & 7;
                            let S = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rd = (data >> 12) & 15;
                            let imm5 = (data >> 7) & 31;
                            let stype = (data >> 5) & 3;
                            let Rm = (data >> 0) & 15;
                            match (opc, S, Rn, imm5, stype) {
                                (0b10, 0b0, 0b1101, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassSubSpRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, 0b1101, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassSubSpRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, 0b1101, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassSubSpRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, 0b1101, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassSubSpRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b100, 0b0, 0b1101, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassAddSpRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b100, 0b0, 0b1101, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassAddSpRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b100, 0b1, 0b1101, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassAddSpRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b100, 0b1, 0b1101, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassAddSpRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, Rn, _, _) if Rn != 0b1101 && ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassSubRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, Rn, _, _) if Rn != 0b1101 && ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassSubRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, Rn, _, _) if Rn != 0b1101 && ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassSubRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, Rn, _, _) if Rn != 0b1101 && ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassSubRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b100, 0b0, Rn, _, _) if Rn != 0b1101 && ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassAddRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b100, 0b0, Rn, _, _) if Rn != 0b1101 && ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassAddRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b100, 0b1, Rn, _, _) if Rn != 0b1101 && ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassAddRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b100, 0b1, Rn, _, _) if Rn != 0b1101 && ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassAddRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, _, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassAndRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, _, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassAndRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, _, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassAndRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, _, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassAndRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, _, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassEorRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, _, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassEorRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, _, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassEorRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, _, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassEorRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b11, 0b0, _, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassRsbRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b11, 0b0, _, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassRsbRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b11, 0b1, _, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassRsbRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b11, 0b1, _, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassRsbRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b101, 0b0, _, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassAdcRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b101, 0b0, _, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassAdcRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b101, 0b1, _, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassAdcRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b101, 0b1, _, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassAdcRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b110, 0b0, _, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassSbcRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b110, 0b0, _, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassSbcRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b110, 0b1, _, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassSbcRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b110, 0b1, _, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassSbcRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b111, 0b0, _, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassRscRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b111, 0b0, _, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassRscRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b111, 0b1, _, _, _) if ((imm5 << 2) | (stype << 0)) == 0b00011 => {
                                    IclassRscRA1Rrx::decode(data as u32, decoder)
                                }
                                (0b111, 0b1, _, _, _) if ((imm5 << 2) | (stype << 0)) != 0b11 => {
                                    IclassRscRA1Rrx::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                (0b0, op1, 0b1, 0b0, 0b1) if op1 & 0b10000 == 0b00000 => {
                    let cond = (data >> 28) & 15;
                    let opc = (data >> 21) & 7;
                    let S = (data >> 20) & 1;
                    let RdHi = (data >> 16) & 15;
                    let RdLo = (data >> 12) & 15;
                    let Rm = (data >> 8) & 15;
                    let Rn = (data >> 0) & 15;
                    match (opc, S) {
                        (0b0, 0b0) => {
                            IclassMulsA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b1) => {
                            IclassMulsA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0) => {
                            IclassMlasA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b1) => {
                            IclassMlasA1::decode(data as u32, decoder)
                        }
                        (0b10, 0b0) => {
                            IclassUmaalA1::decode(data as u32, decoder)
                        }
                        (0b11, 0b0) => {
                            IclassMlsA1::decode(data as u32, decoder)
                        }
                        (0b100, 0b0) => {
                            IclassUmullsA1::decode(data as u32, decoder)
                        }
                        (0b100, 0b1) => {
                            IclassUmullsA1::decode(data as u32, decoder)
                        }
                        (0b101, 0b0) => {
                            IclassUmlalsA1::decode(data as u32, decoder)
                        }
                        (0b101, 0b1) => {
                            IclassUmlalsA1::decode(data as u32, decoder)
                        }
                        (0b110, 0b0) => {
                            IclassSmullsA1::decode(data as u32, decoder)
                        }
                        (0b110, 0b1) => {
                            IclassSmullsA1::decode(data as u32, decoder)
                        }
                        (0b111, 0b0) => {
                            IclassSmlalsA1::decode(data as u32, decoder)
                        }
                        (0b111, 0b1) => {
                            IclassSmlalsA1::decode(data as u32, decoder)
                        }
                        (opc, 0b1) if opc & 0b110 == 0b010 => {
                            Err(DecoderError::Unknown)?
                        }
                        _ => todo!(),
                    }}
                (0b0, op1, 0b1, 0b0, 0b1) if op1 & 0b10000 == 0b10000 => {
                    let op0 = (data >> 23) & 1;
                    match op0 {
                        0b0 => {
                            unreachable!("unallocated")}
                        0b1 => {
                            let cond = (data >> 28) & 15;
                            let size = (data >> 21) & 3;
                            let L = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let xRd = (data >> 12) & 15;
                            let ex = (data >> 9) & 1;
                            let ord = (data >> 8) & 1;
                            let xRt = (data >> 0) & 15;
                            match (size, L, ex, ord) {
                                (0b0, 0b0, 0b0, 0b0) => {
                                    IclassStlA1::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, 0b1, 0b0) => {
                                    IclassStlexA1::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, 0b1, 0b1) => {
                                    IclassStrexA1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b0, 0b0) => {
                                    IclassLdaA1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b1, 0b0) => {
                                    IclassLdaexA1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b1, 0b1) => {
                                    IclassLdrexA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b1, 0b0) => {
                                    IclassStlexdA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b1, 0b1) => {
                                    IclassStrexdA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b1, 0b0) => {
                                    IclassLdaexdA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b1, 0b1) => {
                                    IclassLdrexdA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, 0b0, 0b0) => {
                                    IclassStlbA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, 0b1, 0b0) => {
                                    IclassStlexbA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, 0b1, 0b1) => {
                                    IclassStrexbA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, 0b0, 0b0) => {
                                    IclassLdabA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, 0b1, 0b0) => {
                                    IclassLdaexbA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, 0b1, 0b1) => {
                                    IclassLdrexbA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b0, 0b0, 0b0) => {
                                    IclassStlhA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b0, 0b1, 0b0) => {
                                    IclassStlexhA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b0, 0b1, 0b1) => {
                                    IclassStrexhA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b1, 0b0, 0b0) => {
                                    IclassLdahA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b1, 0b1, 0b0) => {
                                    IclassLdaexhA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b1, 0b1, 0b1) => {
                                    IclassLdrexhA1::decode(data as u32, decoder)
                                }
                                (0b1, _, 0b0, 0b0) => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, _, 0b0, 0b1) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                (0b0, _, 0b1, op3, 0b1) if op3 != 0b0 => {
                    let op0 = (data >> 22) & 1;
                    match op0 {
                        0b0 => {
                            let cond = (data >> 28) & 15;
                            let P = (data >> 24) & 1;
                            let U = (data >> 23) & 1;
                            let W = (data >> 21) & 1;
                            let o1 = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let op2 = (data >> 5) & 3;
                            let Rm = (data >> 0) & 15;
                            match (P, W, o1, op2) {
                                (0b0, 0b0, 0b0, 0b1) => {
                                    IclassStrhRA1Off::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, 0b0, 0b10) => {
                                    IclassLdrdRA1Off::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, 0b0, 0b11) => {
                                    IclassStrdRA1Off::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, 0b1, 0b1) => {
                                    IclassLdrhRA1Off::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, 0b1, 0b10) => {
                                    IclassLdrsbRA1Off::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, 0b1, 0b11) => {
                                    IclassLdrshRA1Off::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b0, 0b1) => {
                                    IclassStrhtA2::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b1, 0b1) => {
                                    IclassLdrhtA2::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b1, 0b10) => {
                                    IclassLdrsbtA2::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b1, 0b11) => {
                                    IclassLdrshtA2::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b0, 0b1) => {
                                    IclassStrhRA1Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b0, 0b10) => {
                                    IclassLdrdRA1Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b0, 0b11) => {
                                    IclassStrdRA1Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b1, 0b1) => {
                                    IclassLdrhRA1Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b1, 0b10) => {
                                    IclassLdrsbRA1Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, 0b1, 0b11) => {
                                    IclassLdrshRA1Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b0, 0b1) => {
                                    IclassStrhRA1Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b0, 0b10) => {
                                    IclassLdrdRA1Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b0, 0b11) => {
                                    IclassStrdRA1Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b1, 0b1) => {
                                    IclassLdrhRA1Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b1, 0b10) => {
                                    IclassLdrsbRA1Off::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, 0b1, 0b11) => {
                                    IclassLdrshRA1Off::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, 0b0, op2) if op2 & 0b10 == 0b10 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        0b1 => {
                            let cond = (data >> 28) & 15;
                            let P = (data >> 24) & 1;
                            let U = (data >> 23) & 1;
                            let W = (data >> 21) & 1;
                            let o1 = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let imm4H = (data >> 8) & 15;
                            let op2 = (data >> 5) & 3;
                            let imm4L = (data >> 0) & 15;
                            match (P, W, o1, Rn, op2) {
                                (_, _, 0b0, 0b1111, 0b10) => {
                                    IclassLdrdLA1::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, 0b1111, 0b11) if ((P << 1) | (W << 0)) == 0b1 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, _, 0b1, 0b1111, 0b1) if ((P << 1) | (W << 0)) != 0b1 => {
                                    IclassLdrhLA1::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, 0b1111, 0b10) if ((P << 1) | (W << 0)) != 0b1 => {
                                    IclassLdrsbLA1::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, 0b1111, 0b11) if ((P << 1) | (W << 0)) != 0b1 => {
                                    IclassLdrshLA1::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, Rn, 0b10) if ((P << 1) | (W << 0)) == 0b0 && Rn != 0b1111 => {
                                    IclassLdrdIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, Rn, 0b1) if ((P << 1) | (W << 0)) == 0b0 && Rn != 0b1111 => {
                                    IclassLdrhIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, Rn, 0b10) if ((P << 1) | (W << 0)) == 0b0 && Rn != 0b1111 => {
                                    IclassLdrsbIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, Rn, 0b11) if ((P << 1) | (W << 0)) == 0b0 && Rn != 0b1111 => {
                                    IclassLdrshIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, Rn, 0b10) if ((P << 1) | (W << 0)) == 0b10 && Rn != 0b1111 => {
                                    IclassLdrdIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, Rn, 0b1) if ((P << 1) | (W << 0)) == 0b10 && Rn != 0b1111 => {
                                    IclassLdrhIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, Rn, 0b10) if ((P << 1) | (W << 0)) == 0b10 && Rn != 0b1111 => {
                                    IclassLdrsbIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, Rn, 0b11) if ((P << 1) | (W << 0)) == 0b10 && Rn != 0b1111 => {
                                    IclassLdrshIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, Rn, 0b10) if ((P << 1) | (W << 0)) == 0b11 && Rn != 0b1111 => {
                                    IclassLdrdIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, Rn, 0b1) if ((P << 1) | (W << 0)) == 0b11 && Rn != 0b1111 => {
                                    IclassLdrhIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, Rn, 0b10) if ((P << 1) | (W << 0)) == 0b11 && Rn != 0b1111 => {
                                    IclassLdrsbIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, Rn, 0b11) if ((P << 1) | (W << 0)) == 0b11 && Rn != 0b1111 => {
                                    IclassLdrshIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, Rn, op2) if ((P << 1) | (W << 0)) == 0b1 && Rn != 0b1111 && op2 & 0b10 == 0b10 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, _, 0b0, _, 0b1) if ((P << 1) | (W << 0)) == 0b0 => {
                                    IclassStrhIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b11) if ((P << 1) | (W << 0)) == 0b0 => {
                                    IclassStrdIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b1) if ((P << 1) | (W << 0)) == 0b1 => {
                                    IclassStrhtA1::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, _, 0b1) if ((P << 1) | (W << 0)) == 0b1 => {
                                    IclassLdrhtA1::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, _, 0b10) if ((P << 1) | (W << 0)) == 0b1 => {
                                    IclassLdrsbtA1::decode(data as u32, decoder)
                                }
                                (_, _, 0b1, _, 0b11) if ((P << 1) | (W << 0)) == 0b1 => {
                                    IclassLdrshtA1::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b1) if ((P << 1) | (W << 0)) == 0b10 => {
                                    IclassStrhIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b11) if ((P << 1) | (W << 0)) == 0b10 => {
                                    IclassStrdIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b1) if ((P << 1) | (W << 0)) == 0b11 => {
                                    IclassStrhIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b11) if ((P << 1) | (W << 0)) == 0b11 => {
                                    IclassStrdIA1Off::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                (0b1, _, _, _, _) => {
                    let op0 = (data >> 23) & 3;
                    let op1 = (data >> 20) & 3;
                    match (op0, op1) {
                        (0b10, 0b0) => {
                            let cond = (data >> 28) & 15;
                            let H = (data >> 22) & 1;
                            let imm4 = (data >> 16) & 15;
                            let Rd = (data >> 12) & 15;
                            let imm12 = (data >> 0) & 4095;
                            match H {
                                0b0 => {
                                    IclassMovIA2::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassMovtA1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b10, 0b10) => {
                            let cond = (data >> 28) & 15;
                            let R = (data >> 22) & 1;
                            let imm4 = (data >> 16) & 15;
                            let imm12 = (data >> 0) & 4095;
                            match (R, imm4, imm12) {
                                (_, _, _) if ((R << 4) | (imm4 << 0)) != 0b0 => {
                                    IclassMsrIA1As::decode(data as u32, decoder)
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11111111 == 0b00000000 => {
                                    IclassNopA1::decode(data as u32, decoder)
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11111111 == 0b00000001 => {
                                    IclassYieldA1::decode(data as u32, decoder)
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11111111 == 0b00000010 => {
                                    IclassWfeA1::decode(data as u32, decoder)
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11111111 == 0b00000011 => {
                                    IclassWfiA1::decode(data as u32, decoder)
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11111111 == 0b00000100 => {
                                    IclassSevA1::decode(data as u32, decoder)
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11111111 == 0b00000101 => {
                                    IclassSevlA1::decode(data as u32, decoder)
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11111111 == 0b00010000 => {
                                    IclassEsbA1::decode(data as u32, decoder)
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11111111 == 0b00010010 => {
                                    IclassTsbA1::decode(data as u32, decoder)
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11111111 == 0b00010100 => {
                                    IclassCsdbA1::decode(data as u32, decoder)
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11111111 == 0b00010110 => {
                                    IclassClrbhbA1::decode(data as u32, decoder)
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11111110 == 0b00000110 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11111001 == 0b00010001 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11110000 == 0b01000000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11110000 == 0b11110000 => {
                                    IclassDbgA1::decode(data as u32, decoder)
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11101000 == 0b00001000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11010000 == 0b11000000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b11000000 == 0b10000000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b10100000 == 0b00100000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                (_, _, imm12) if ((R << 4) | (imm4 << 0)) == 0b000 && imm12 & 0b1110000 == 0b1010000 => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (0b10, op1) if op1 & 0b1 == 0b1 => {
                            let cond = (data >> 28) & 15;
                            let opc = (data >> 21) & 3;
                            let Rn = (data >> 16) & 15;
                            let imm12 = (data >> 0) & 4095;
                            match opc {
                                0b0 => {
                                    IclassTstIA1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassTeqIA1::decode(data as u32, decoder)
                                }
                                0b10 => {
                                    IclassCmpIA1::decode(data as u32, decoder)
                                }
                                0b11 => {
                                    IclassCmnIA1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (0b11, _) => {
                            let cond = (data >> 28) & 15;
                            let opc = (data >> 21) & 3;
                            let S = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rd = (data >> 12) & 15;
                            let imm12 = (data >> 0) & 4095;
                            match (opc, S) {
                                (0b0, 0b0) => {
                                    IclassOrrIA1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1) => {
                                    IclassOrrIA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0) => {
                                    IclassMovIA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1) => {
                                    IclassMovIA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0) => {
                                    IclassBicIA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1) => {
                                    IclassBicIA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b0) => {
                                    IclassMvnIA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b1) => {
                                    IclassMvnIA1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        (op0, _) if op0 & 0b10 == 0b00 => {
                            let cond = (data >> 28) & 15;
                            let opc = (data >> 21) & 7;
                            let S = (data >> 20) & 1;
                            let Rn = (data >> 16) & 15;
                            let Rd = (data >> 12) & 15;
                            let imm12 = (data >> 0) & 4095;
                            match (opc, S, Rn) {
                                (0b10, 0b0, 0b1101) => {
                                    IclassSubSpIA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, 0b1111) => {
                                    IclassAdrA2::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, 0b1101) => {
                                    IclassSubSpIA1::decode(data as u32, decoder)
                                }
                                (0b100, 0b0, 0b1101) => {
                                    IclassAddSpIA1::decode(data as u32, decoder)
                                }
                                (0b100, 0b0, 0b1111) => {
                                    IclassAdrA1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1, 0b1101) => {
                                    IclassAddSpIA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b1, Rn) if Rn != 0b1101 => {
                                    IclassSubIA1::decode(data as u32, decoder)
                                }
                                (0b100, 0b1, Rn) if Rn != 0b1101 => {
                                    IclassAddIA1::decode(data as u32, decoder)
                                }
                                (0b10, 0b0, Rn) if Rn & 0b1101 != 0b1101 => {
                                    IclassSubIA1::decode(data as u32, decoder)
                                }
                                (0b100, 0b0, Rn) if Rn & 0b1101 != 0b1101 => {
                                    IclassAddIA1::decode(data as u32, decoder)
                                }
                                (0b0, 0b0, _) => {
                                    IclassAndIA1::decode(data as u32, decoder)
                                }
                                (0b0, 0b1, _) => {
                                    IclassAndIA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b0, _) => {
                                    IclassEorIA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1, _) => {
                                    IclassEorIA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b0, _) => {
                                    IclassRsbIA1::decode(data as u32, decoder)
                                }
                                (0b11, 0b1, _) => {
                                    IclassRsbIA1::decode(data as u32, decoder)
                                }
                                (0b101, 0b0, _) => {
                                    IclassAdcIA1::decode(data as u32, decoder)
                                }
                                (0b101, 0b1, _) => {
                                    IclassAdcIA1::decode(data as u32, decoder)
                                }
                                (0b110, 0b0, _) => {
                                    IclassSbcIA1::decode(data as u32, decoder)
                                }
                                (0b110, 0b1, _) => {
                                    IclassSbcIA1::decode(data as u32, decoder)
                                }
                                (0b111, 0b0, _) => {
                                    IclassRscIA1::decode(data as u32, decoder)
                                }
                                (0b111, 0b1, _) => {
                                    IclassRscIA1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                _ => todo!(),
            }}
        (_, op0, _) if op0 & 0b110 == 0b100 => {
            let cond = (data >> 28) & 15;
            let op0 = (data >> 25) & 1;
            match (cond, op0) {
                (0b1111, 0b0) => {
                    let P = (data >> 24) & 1;
                    let U = (data >> 23) & 1;
                    let S = (data >> 22) & 1;
                    let W = (data >> 21) & 1;
                    let L = (data >> 20) & 1;
                    let Rn = (data >> 16) & 15;
                    let op = (data >> 5) & 2047;
                    let mode = (data >> 0) & 31;
                    match (P, U, S, L) {
                        (0b0, 0b0, 0b0, 0b1) => {
                            IclassRfedaA1As::decode(data as u32, decoder)
                        }
                        (0b0, 0b0, 0b1, 0b0) => {
                            IclassSrsdaA1As::decode(data as u32, decoder)
                        }
                        (0b0, 0b1, 0b0, 0b1) => {
                            IclassRfedaA1As::decode(data as u32, decoder)
                        }
                        (0b0, 0b1, 0b1, 0b0) => {
                            IclassSrsdaA1As::decode(data as u32, decoder)
                        }
                        (0b1, 0b0, 0b0, 0b1) => {
                            IclassRfedaA1As::decode(data as u32, decoder)
                        }
                        (0b1, 0b0, 0b1, 0b0) => {
                            IclassSrsdaA1As::decode(data as u32, decoder)
                        }
                        (0b1, 0b1, 0b0, 0b1) => {
                            IclassRfedaA1As::decode(data as u32, decoder)
                        }
                        (0b1, 0b1, 0b1, 0b0) => {
                            IclassSrsdaA1As::decode(data as u32, decoder)
                        }
                        (_, _, 0b0, 0b0) => {
                            Err(DecoderError::Unknown)?
                        }
                        (_, _, 0b1, 0b1) => {
                            Err(DecoderError::Unknown)?
                        }
                        _ => todo!(),
                    }}
                (cond, 0b0) if cond != 0b1111 => {
                    let cond = (data >> 28) & 15;
                    let P = (data >> 24) & 1;
                    let U = (data >> 23) & 1;
                    let op = (data >> 22) & 1;
                    let W = (data >> 21) & 1;
                    let L = (data >> 20) & 1;
                    let Rn = (data >> 16) & 15;
                    let register_list = (data >> 0) & 65535;
                    match (P, U, op, L, register_list) {
                        (0b0, 0b0, 0b0, 0b0, _) => {
                            IclassStmdaA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b0, 0b0, 0b1, _) => {
                            IclassLdmdaA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b1, 0b0, 0b0, _) => {
                            IclassStmA1::decode(data as u32, decoder)
                        }
                        (0b0, 0b1, 0b0, 0b1, _) => {
                            IclassLdmA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0, 0b0, 0b0, _) => {
                            IclassStmdbA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b0, 0b0, 0b1, _) => {
                            IclassLdmdbA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b1, 0b0, 0b0, _) => {
                            IclassStmibA1::decode(data as u32, decoder)
                        }
                        (0b1, 0b1, 0b0, 0b1, _) => {
                            IclassLdmibA1::decode(data as u32, decoder)
                        }
                        (_, _, 0b1, 0b0, _) => {
                            IclassStmUA1As::decode(data as u32, decoder)
                        }
                        (_, _, 0b1, 0b1, register_list) if register_list & 0b1000000000000000 == 0b0000000000000000 => {
                            IclassLdmUA1As::decode(data as u32, decoder)
                        }
                        (_, _, 0b1, 0b1, register_list) if register_list & 0b1000000000000000 == 0b1000000000000000 => {
                            IclassLdmEA1As::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                (_, 0b1) => {
                    let cond = (data >> 28) & 15;
                    let H = (data >> 24) & 1;
                    let imm24 = (data >> 0) & 16777215;
                    match (cond, H) {
                        (0b1111, _) => {
                            IclassBlIA2::decode(data as u32, decoder)
                        }
                        (cond, 0b0) if cond != 0b1111 => {
                            IclassBA1::decode(data as u32, decoder)
                        }
                        (cond, 0b1) if cond != 0b1111 => {
                            IclassBlIA1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                _ => todo!(),
            }}
        (_, op0, _) if op0 & 0b110 == 0b110 => {
            let cond = (data >> 28) & 15;
            let op0 = (data >> 24) & 3;
            let op1 = (data >> 10) & 3;
            let op2 = (data >> 4) & 1;
            match (cond, op0, op1, op2) {
                (0b1111, op0, op1, _) if op0 != 0b11 && op1 & 0b10 == 0b10 => {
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
                (cond, 0b10, 0b10, 0b0) if cond != 0b1111 => {
                    let op0 = (data >> 20) & 15;
                    let op1 = (data >> 6) & 1;
                    match (op0, op1) {
                        (op0, 0b0) if op0 & 0b1011 == 0b1011 => {
                            let cond = (data >> 28) & 15;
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
                            let cond = (data >> 28) & 15;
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
                            let cond = (data >> 28) & 15;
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
                (cond, 0b10, 0b11, 0b0) if cond != 0b1111 => {
                    unreachable!("unallocated")}
                (cond, 0b10, op1, 0b1) if cond != 0b1111 && op1 & 0b10 == 0b10 => {
                    let op0 = (data >> 21) & 7;
                    let op1 = (data >> 8) & 7;
                    match (op0, op1) {
                        (0b0, 0b0) => {
                            unreachable!("unallocated")}
                        (0b0, 0b1) => {
                            let cond = (data >> 28) & 15;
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
                            let cond = (data >> 28) & 15;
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
                            let cond = (data >> 28) & 15;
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
                            let cond = (data >> 28) & 15;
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
                            let cond = (data >> 28) & 15;
                            let opc1 = (data >> 21) & 7;
                            let L = (data >> 20) & 1;
                            let CRn = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let cp15 = (data >> 8) & 1;
                            let opc2 = (data >> 5) & 7;
                            let CRm = (data >> 0) & 15;
                            match L {
                                0b0 => {
                                    IclassMcrA1::decode(data as u32, decoder)
                                }
                                0b1 => {
                                    IclassMrcA1::decode(data as u32, decoder)
                                }
                                _ => todo!(),
                            }}
                        _ => todo!(),
                    }}
                (cond, op0, op1, _) if cond != 0b1111 && op0 & 0b10 == 0b00 && op1 & 0b10 == 0b10 => {
                    let op0 = (data >> 21) & 15;
                    let op1 = (data >> 9) & 3;
                    match (op0, op1) {
                        (op0, 0b11) if op0 & 0b1101 == 0b0000 => {
                            let cond = (data >> 28) & 15;
                            let D = (data >> 22) & 1;
                            let L = (data >> 20) & 1;
                            let Rt2 = (data >> 16) & 15;
                            let Rt = (data >> 12) & 15;
                            let cp15 = (data >> 8) & 1;
                            let opc1 = (data >> 4) & 15;
                            let CRm = (data >> 0) & 15;
                            match (D, L) {
                                (0b1, 0b0) => {
                                    IclassMcrrA1::decode(data as u32, decoder)
                                }
                                (0b1, 0b1) => {
                                    IclassMrrcA1::decode(data as u32, decoder)
                                }
                                (0b0, _) => {
                                    Err(DecoderError::Unknown)?
                                }
                                _ => todo!(),
                            }}
                        (op0, 0b11) if op0 & 0b1101 != 0b0000 => {
                            let cond = (data >> 28) & 15;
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
                                    IclassLdcLA1::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b1, Rn, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) & 0b101 == 0b001 && Rn != 0b1111 => {
                                    IclassLdcIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b1, Rn, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) == 0b10 && Rn != 0b1111 => {
                                    IclassLdcIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b1, Rn, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) & 0b101 == 0b100 && Rn != 0b1111 => {
                                    IclassLdcIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b1, Rn, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) & 0b101 == 0b101 && Rn != 0b1111 => {
                                    IclassLdcIA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b0, _, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) & 0b101 == 0b001 => {
                                    IclassStcA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b0, _, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) == 0b10 => {
                                    IclassStcA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b0, _, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) & 0b101 == 0b100 => {
                                    IclassStcA1Off::decode(data as u32, decoder)
                                }
                                (_, _, 0b0, _, 0b0, _, 0b101, 0b0) if ((P << 2) | (U << 1) | (W << 0)) & 0b101 == 0b101 => {
                                    IclassStcA1Off::decode(data as u32, decoder)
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
                            let cond = (data >> 28) & 15;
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
                            let cond = (data >> 28) & 15;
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
                    let cond = (data >> 28) & 15;
                    match cond {
                        0b1111 => {
                            unreachable!("unallocated")}
                        cond if cond != 0b1111 => {
                            let cond = (data >> 28) & 15;
                            let imm24 = (data >> 0) & 16777215;
                            IclassSvcA1::decode(data as u32, decoder)
                        }
                        _ => todo!(),
                    }}
                (_, op0, op1, _) if op0 != 0b11 && op1 & 0b10 == 0b00 => {
                    unreachable!("unallocated")}
                _ => todo!(),
            }}
        _ => todo!(),
    }
}