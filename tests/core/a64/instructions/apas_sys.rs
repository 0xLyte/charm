#[cfg(test)]
mod tests {
    use crate::*;
    use charm::core::a64::config::*;
    use charm::core::a64::instruction::*;
    use charm::core::a64::decoder::*;
    use charm::core::a64::encoder::*;
    use charm::core::a64::formatter::*;
    #[test]
    fn test_apas_sys_cr_systeminstrs() {
        #[allow(non_snake_case)] 
        fn parameters_check(field_31: u32, field_28: u32, field_25: u32, L: u32, field_20: u32, op1: u32, CRn: u32, CRm: u32, op2: u32, Rt: u32) -> bool {
            if !(field_31 == 0b110) {
                return false;
            }
            if !(field_28 == 0b101) {
                return false;
            }
            if !(field_25 == 0b100) {
                return false;
            }
            if !(L == 0b0) {
                return false;
            }
            if !(field_20 == 0b1) {
                return false;
            }
            if !(op1 == 0b110) {
                return false;
            }
            if !(CRn == 0b111) {
                return false;
            }
            if !(CRm == 0b00) {
                return false;
            }
            if !(op2 == 0b0) {
                return false;
            }
            return true;
        }
        let mut i = 0;
        let d = llvm_create_disassembler("aarch64", "+v9.6a,+cssc,+mte,+cpa,+pauth,+pauth-lr,+gcs,+ls64,+rcpc3,+lse128,+d128,+the,+lsui").unwrap();
        let base = 0b11010101000011100111000000000000u32;
        let widths = [5];
        if widths.is_empty() {
            let mut insn_raw = base;
            let mut orig_insn = insn_raw.to_le_bytes();
            let llvm_insn = llvm_disassemble(d, &mut orig_insn, 0);
            if !llvm_insn.is_empty() {
                let config = ConfigLLVM::new();
                let mut decoder = Decoder::new(&orig_insn, config);
                let mut encoder = Encoder::new();
                let mut insn = decoder.decode().unwrap();
                encoder.encode(&insn).unwrap();

                let mut formatter = Fmt {};
                let mut output = String::new();
                formatter.format(&mut output, &config, &insn).unwrap();

                let encoded_insn = encoder.take();
                let llvm_insn = llvm_insn[0].clone();

                if output != llvm_insn {
                    println!("INSN: {:x?}", insn_raw);
                    println!("CHARM: {:x?} -> {}", insn_raw, output);
                    println!("LLVM: {:x?} - {}", insn_raw, llvm_insn);
                    assert_eq!(output, llvm_insn);
                }
                assert_eq!(orig_insn.to_vec(), encoded_insn);
            }
        } else {
            let iter = TestIterator::new(&widths);
            for values in iter {
                if !parameters_check(
                    6,
                    5,
                    4,
                    0,
                    1,
                    6,
                    7,
                    0,
                    0,
                    (values[0] & 31),
                ) {
                    continue;
                }
                let mut insn_raw = base;
                insn_raw |= (values[0] & 31) << 0;
                let mut orig_insn = insn_raw.to_le_bytes();
                let llvm_insn = llvm_disassemble(d, &mut orig_insn, 0xdead0000);
                if llvm_insn.is_empty() {
                    continue;
                }
                let config = ConfigLLVM::new();
                let mut decoder = Decoder::new(&orig_insn, config);
                let mut encoder = Encoder::new();
                let mut insn = decoder.decode().unwrap();
                encoder.encode(&insn).unwrap();

                let mut formatter = Fmt {};
                let mut output = String::new();
                formatter.format(&mut output, &config, &insn).unwrap();

                let encoded_insn = encoder.take();
                let llvm_insn = llvm_insn[0].clone();
                let llvm_insn = if let Some(insn) = llvm_insn.split_once("/") {
                    insn.0.trim().to_owned()
                } else {
                    llvm_insn
                };

                let (charm_mnem, charm_ops) = output.split_once(" ").unwrap();
                let (llvm_mnem, llvm_ops) = if let Some(elems) = llvm_insn.split_once(" ") {
                    (elems.0, elems.1)
                } else {
                    (llvm_insn.as_str(), "")
                };

                let charm_mnem = if let Some(mnem) = charm_mnem.split_once(".") {
                    mnem.0
                } else {
                    charm_mnem
                };

                let llvm_mnem = if let Some(mnem) = llvm_mnem.split_once(".") {
                    mnem.0
                } else {
                    llvm_mnem
                };

                if llvm_mnem != charm_mnem {
                    continue;
                }

                if charm_mnem != llvm_mnem || charm_ops != llvm_ops {
                    println!("INSN: {:x?}", insn_raw);
                    println!("CHARM: {:x?} -> {}", insn_raw, output);
                    println!("LLVM: {:x?} - {}", insn_raw, llvm_insn);
                    assert_eq!(output, llvm_insn);
                }
                assert_eq!(orig_insn.to_vec(), encoded_insn);
                i += 1;
            }
            println!("count: apas_sys_cr_systeminstrs --> {i}");
            assert_ne!(i, 0);
        }
        llvm_dispose_disassembler(d);
    }
}