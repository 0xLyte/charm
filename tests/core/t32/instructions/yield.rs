#[cfg(test)]
mod tests {
    use crate::*;
    use charm::core::t32::config::*;
    use charm::core::t32::decoder::*;
    use charm::core::t32::encoder::*;
    use charm::core::t32::formatter::*;

    #[test]
    fn test_yield_t1() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_15: u32, field_11: u32, hint: u32, field_3: u32) -> bool {
            if !(field_15 == 0b1011) {
                return false;
            }
            if !(field_11 == 0b1111) {
                return false;
            }
            if !(hint == 0b01) {
                return false;
            }
            if !(field_3 == 0b00) {
                return false;
            }
            return true;
        }

        let llvm_disassembler = llvm_create_disassembler(
            "thumbv7-none-eabi",
            "cortex-a17",
            "+v9.6a,+clrbhb,+ras,+sb",
        ).unwrap();

        // The instruction encoding with only fixed values.
        let insn_base = 0b00000000000000001011111100010000u32;

        // The instruction has no operand, we decode it using the base encoding only.
        
        let initial_insn = insn_base as u16;
        let mut initial_insn_bytes = initial_insn.to_le_bytes();
        

        // The instruction is first decoded using LLVM.
        let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut initial_insn_bytes, 0);

        // If LLVM returns an error, we assume the instruction is invalid and
        // simply return.
        if llvm_insn_array.is_empty() {
            // TODO: add a check to ensure Charm also fails to decode this
            // instruction once the ARM pseudocode interpreter has been implemented.
            return;
        }

        // LLVM returns an array of string, since we disassembled one instruction
        // we only need the first one.
        let llvm_insn_formatted = llvm_insn_array[0].clone();

        // We instanciate a Charm encoder/decoder/formatter with an LLVM config to
        // make the output match LLVM's.
        let config = ConfigLLVM::new();
        let mut decoder = Decoder::new(&initial_insn_bytes, config);
        let mut encoder = Encoder::new();
        let mut formatter = Fmt {};
        let mut charm_insn_formatted = String::new();

        // The instruction is decoded and then re-encoded, before being formatted
        // into a string.
        let charm_insn = decoder.decode().unwrap();
        let charm_insn_size = encoder.encode(&charm_insn).unwrap();
        
        assert_eq!(charm_insn_size, 2);
        
        let charm_insn_bytes = encoder.take();
        formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

        // We make sure both the encoded and formatted instruction correspond to
        // LLVM's output.
        assert_eq!(charm_insn_bytes, initial_insn_bytes);
        assert_eq!(charm_insn_formatted, llvm_insn_formatted);
        }

    #[test]
    fn test_it_yield_t1() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_15: u32, field_11: u32, hint: u32, field_3: u32) -> bool {
            if !(field_15 == 0b1011) {
                return false;
            }
            if !(field_11 == 0b1111) {
                return false;
            }
            if !(hint == 0b01) {
                return false;
            }
            if !(field_3 == 0b00) {
                return false;
            }
            return true;
        }

        let llvm_disassembler = llvm_create_disassembler(
            "thumbv7-none-eabi",
            "cortex-a17",
            "+v9.6a,+clrbhb,+ras,+sb",
        ).unwrap();

        // The instruction encoding with only fixed values.
        let insn_base = 0b00000000000000001011111100010000u32;

        for cond in 0..15 {
            // TODO:
            if cond == 14 {
                continue;
            }

            // The instruction has no operand, we decode it using the base encoding only.
            
            let initial_insn = insn_base as u16;
            let initial_insn_bytes = initial_insn.to_le_bytes();
            
            let mut initial_insn_bytes = [
                &[0x4 | (cond << 4), 0xbf],
                &initial_insn_bytes[..], 
                &[0x40, 0x80]
            ].concat();

            // The instruction is first decoded using LLVM.
            let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut initial_insn_bytes, 0);

            // If LLVM returns an error, we assume the instruction is invalid and
            // simply return.
            if llvm_insn_array.len() != 3 {
                // TODO: add a check to ensure Charm also fails to decode this
                // instruction once the ARM pseudocode interpreter has been implemented.
                return;
            }

            // LLVM returns an array of string. The first string is the IT instruction,
            // followed by the instruction we encoded.
            let llvm_it_formatted = llvm_insn_array[0].clone();
            let llvm_insn_formatted = llvm_insn_array[1].clone();

            // We instanciate a Charm encoder/decoder/formatter with an LLVM config to
            // make the output match LLVM's.
            let config = ConfigLLVM::new();
            let mut decoder = Decoder::new(&initial_insn_bytes, config);
            let mut encoder = Encoder::new();
            let mut formatter = Fmt {};
            let mut charm_it_formatted = String::new();
            let mut charm_insn_formatted = String::new();

            // The instruction is decoded and then re-encoded, before being formatted
            // into a string.
            let charm_it = decoder.decode().unwrap();
            let charm_insn = decoder.decode().unwrap();
            let charm_last_insn = decoder.decode().unwrap();

            let charm_it_size = encoder.encode(&charm_it).unwrap();
            assert_eq!(charm_it_size, 2);
            let charm_insn_size = encoder.encode(&charm_insn).unwrap();
            
            assert_eq!(charm_insn_size, 2);
            
            let _ = encoder.encode(&charm_last_insn).unwrap();

            let charm_insn_bytes = encoder.take();
            formatter.format(&mut charm_it_formatted, &config, &charm_it).unwrap();
            formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

            // We make sure both the encoded and formatted instruction correspond to
            // LLVM's output.
            assert_eq!(charm_insn_bytes, initial_insn_bytes);
            assert_eq!(charm_it_formatted, llvm_it_formatted);
            assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            }
    }

    #[test]
    fn test_yield_t2() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, field_28: u32, field_26: u32, field_25: u32, field_21: u32, field_19: u32, field_15: u32, field_14: u32, field_11: u32, field_10: u32, hint: u32, option: u32) -> bool {
            if !(field_31 == 0b111) {
                return false;
            }
            if !(field_28 == 0b10) {
                return false;
            }
            if !(field_26 == 0b0) {
                return false;
            }
            if !(field_25 == 0b1110) {
                return false;
            }
            if !(field_21 == 0b10) {
                return false;
            }
            if !(field_19 == 0b1111) {
                return false;
            }
            if !(field_15 == 0b1) {
                return false;
            }
            if !(field_14 == 0b0) {
                return false;
            }
            if !(field_11 == 0b0) {
                return false;
            }
            if !(field_10 == 0b0) {
                return false;
            }
            if !(hint == 0b00) {
                return false;
            }
            if !(option == 0b01) {
                return false;
            }
            return true;
        }

        let llvm_disassembler = llvm_create_disassembler(
            "thumbv7-none-eabi",
            "cortex-a17",
            "+v9.6a,+clrbhb,+ras,+sb",
        ).unwrap();

        // The instruction encoding with only fixed values.
        let insn_base = 0b11110011101011111000000000000001u32;

        // The instruction has no operand, we decode it using the base encoding only.
        
        let initial_insn = insn_base;
        let mut initial_insn_bytes = [
            ((initial_insn >> 16) as u16).to_le_bytes(),
            (initial_insn as u16).to_le_bytes()
        ].concat();
        

        // The instruction is first decoded using LLVM.
        let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut initial_insn_bytes, 0);

        // If LLVM returns an error, we assume the instruction is invalid and
        // simply return.
        if llvm_insn_array.is_empty() {
            // TODO: add a check to ensure Charm also fails to decode this
            // instruction once the ARM pseudocode interpreter has been implemented.
            return;
        }

        // LLVM returns an array of string, since we disassembled one instruction
        // we only need the first one.
        let llvm_insn_formatted = llvm_insn_array[0].clone();

        // We instanciate a Charm encoder/decoder/formatter with an LLVM config to
        // make the output match LLVM's.
        let config = ConfigLLVM::new();
        let mut decoder = Decoder::new(&initial_insn_bytes, config);
        let mut encoder = Encoder::new();
        let mut formatter = Fmt {};
        let mut charm_insn_formatted = String::new();

        // The instruction is decoded and then re-encoded, before being formatted
        // into a string.
        let charm_insn = decoder.decode().unwrap();
        let charm_insn_size = encoder.encode(&charm_insn).unwrap();
        
        assert_eq!(charm_insn_size, 4);
        
        let charm_insn_bytes = encoder.take();
        formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

        // We make sure both the encoded and formatted instruction correspond to
        // LLVM's output.
        assert_eq!(charm_insn_bytes, initial_insn_bytes);
        assert_eq!(charm_insn_formatted, llvm_insn_formatted);
        }

    #[test]
    fn test_it_yield_t2() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, field_28: u32, field_26: u32, field_25: u32, field_21: u32, field_19: u32, field_15: u32, field_14: u32, field_11: u32, field_10: u32, hint: u32, option: u32) -> bool {
            if !(field_31 == 0b111) {
                return false;
            }
            if !(field_28 == 0b10) {
                return false;
            }
            if !(field_26 == 0b0) {
                return false;
            }
            if !(field_25 == 0b1110) {
                return false;
            }
            if !(field_21 == 0b10) {
                return false;
            }
            if !(field_19 == 0b1111) {
                return false;
            }
            if !(field_15 == 0b1) {
                return false;
            }
            if !(field_14 == 0b0) {
                return false;
            }
            if !(field_11 == 0b0) {
                return false;
            }
            if !(field_10 == 0b0) {
                return false;
            }
            if !(hint == 0b00) {
                return false;
            }
            if !(option == 0b01) {
                return false;
            }
            return true;
        }

        let llvm_disassembler = llvm_create_disassembler(
            "thumbv7-none-eabi",
            "cortex-a17",
            "+v9.6a,+clrbhb,+ras,+sb",
        ).unwrap();

        // The instruction encoding with only fixed values.
        let insn_base = 0b11110011101011111000000000000001u32;

        for cond in 0..15 {
            // TODO:
            if cond == 14 {
                continue;
            }

            // The instruction has no operand, we decode it using the base encoding only.
            
            let initial_insn = insn_base;
            let initial_insn_bytes = [
                ((initial_insn >> 16) as u16).to_le_bytes(),
                (initial_insn as u16).to_le_bytes()
            ].concat();
            
            let mut initial_insn_bytes = [
                &[0x4 | (cond << 4), 0xbf],
                &initial_insn_bytes[..], 
                &[0x40, 0x80]
            ].concat();

            // The instruction is first decoded using LLVM.
            let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut initial_insn_bytes, 0);

            // If LLVM returns an error, we assume the instruction is invalid and
            // simply return.
            if llvm_insn_array.len() != 3 {
                // TODO: add a check to ensure Charm also fails to decode this
                // instruction once the ARM pseudocode interpreter has been implemented.
                return;
            }

            // LLVM returns an array of string. The first string is the IT instruction,
            // followed by the instruction we encoded.
            let llvm_it_formatted = llvm_insn_array[0].clone();
            let llvm_insn_formatted = llvm_insn_array[1].clone();

            // We instanciate a Charm encoder/decoder/formatter with an LLVM config to
            // make the output match LLVM's.
            let config = ConfigLLVM::new();
            let mut decoder = Decoder::new(&initial_insn_bytes, config);
            let mut encoder = Encoder::new();
            let mut formatter = Fmt {};
            let mut charm_it_formatted = String::new();
            let mut charm_insn_formatted = String::new();

            // The instruction is decoded and then re-encoded, before being formatted
            // into a string.
            let charm_it = decoder.decode().unwrap();
            let charm_insn = decoder.decode().unwrap();
            let charm_last_insn = decoder.decode().unwrap();

            let charm_it_size = encoder.encode(&charm_it).unwrap();
            assert_eq!(charm_it_size, 2);
            let charm_insn_size = encoder.encode(&charm_insn).unwrap();
            
            assert_eq!(charm_insn_size, 4);
            
            let _ = encoder.encode(&charm_last_insn).unwrap();

            let charm_insn_bytes = encoder.take();
            formatter.format(&mut charm_it_formatted, &config, &charm_it).unwrap();
            formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

            // We make sure both the encoded and formatted instruction correspond to
            // LLVM's output.
            assert_eq!(charm_insn_bytes, initial_insn_bytes);
            assert_eq!(charm_it_formatted, llvm_it_formatted);
            assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            }
    }
}