#[cfg(test)]
mod tests {
    use crate::*;
    use charm::core::t32::config::*;
    use charm::core::t32::decoder::*;
    use charm::core::t32::encoder::*;
    use charm::core::t32::formatter::*;

    #[test]
    fn test_add_r_t1_alt_1() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_15: u32, field_13: u32, field_12: u32, field_10: u32, S: u32, Rm: u32, Rn: u32, Rd: u32) -> bool {
            if !(field_15 == 0b0) {
                return false;
            }
            if !(field_13 == 0b0) {
                return false;
            }
            if !(field_12 == 0b11) {
                return false;
            }
            if !(field_10 == 0b0) {
                return false;
            }
            if !(S == 0b0) {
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
        let insn_base = 0b00000000000000000001100000000000u32;

        // Bitwidths of variable fields used in the encoding.
        let operand_values_bitwidths = [3, 3, 3];

        // The iterator that will generate values for each variable fields.
        let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

        // The number of instructions Charm was able to decode.
        let mut charm_decoded_insn_count = 0;
        // The number of instructions LLVM was able to decode.
        let mut llvm_decoded_insn_count = 0;

        for operand_values in operand_values_iter {
            // Make sure the generated values correspond to the current instruction.
            if !insn_fields_check(
                0,
                0,
                3,
                0,
                0,
                operand_values[0] & 7,
                operand_values[1] & 7,
                operand_values[2] & 7,
            ) {
                continue;
            }

            // We use the test values to create the instruction encoding.
            let mut initial_insn = insn_base;
            initial_insn |= (operand_values[0] & 7) << 6;
            initial_insn |= (operand_values[1] & 7) << 3;
            initial_insn |= (operand_values[2] & 7) << 0;
            
            let initial_insn = initial_insn as u16;
            let mut initial_insn_bytes = initial_insn.to_le_bytes();
            

            // The instruction is first decoded using LLVM.
            let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut initial_insn_bytes, 0);

            // If LLVM returns an error, we assume the instruction is invalid and
            // simply return.
            if llvm_insn_array.is_empty() {
                // TODO: add a check to ensure Charm also fails to decode this
                // instruction once the ARM pseudocode interpreter has been implemented.
                continue;
            }
            llvm_decoded_insn_count += 1;

            // LLVM returns an array of string, since we disassembled one instruction
            // we only need the first one.
            let llvm_insn_formatted = llvm_insn_array[0].clone();
            let llvm_insn_formatted = llvm_insn_formatted
                .split_once(" /")
                .unwrap_or((llvm_insn_formatted.as_str(), ""))
                .0.to_owned();

            // TODO: We skip hints for now.
            if llvm_insn_formatted.starts_with("hint") {
                continue;
            }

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
            
            let mut charm_insn_bytes = encoder.take();
            formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

            charm_decoded_insn_count += 1;

            // We make sure both the encoded and formatted instruction correspond to
            // LLVM's output.
            assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            
            // Instructions are sometimes decoded from incorrect encodings, thus
            // the re-encoded (and now correct) version won't match the original one.
            // To address this, we take Charm's output and disassemble it using
            // LLVM. We then compare the formatted instruction to the one returned
            // by Charm and make sure they correspond.
            if charm_insn_bytes != initial_insn_bytes {
                let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                let llvm_insn_formatted = llvm_insn_array[0].clone();
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            }
        }

        // Make sure that at least one instrution was decoded, and that LLVM and
        // Charm decoded the same amount of instructions.
        assert!(
            llvm_decoded_insn_count != 0 
            || charm_decoded_insn_count == llvm_decoded_insn_count
        );
        }

    #[test]
    fn test_it_add_r_t1_alt_1() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_15: u32, field_13: u32, field_12: u32, field_10: u32, S: u32, Rm: u32, Rn: u32, Rd: u32) -> bool {
            if !(field_15 == 0b0) {
                return false;
            }
            if !(field_13 == 0b0) {
                return false;
            }
            if !(field_12 == 0b11) {
                return false;
            }
            if !(field_10 == 0b0) {
                return false;
            }
            if !(S == 0b0) {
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
        let insn_base = 0b00000000000000000001100000000000u32;

        for cond in 0..15 {
            // TODO:
            if cond == 14 {
                continue;
            }

            // Bitwidths of variable fields used in the encoding.
            let operand_values_bitwidths = [3, 3, 3];

            // The iterator that will generate values for each variable fields.
            let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

            // The number of instructions Charm was able to decode.
            let mut charm_decoded_insn_count = 0;
            // The number of instructions LLVM was able to decode.
            let mut llvm_decoded_insn_count = 0;

            for operand_values in operand_values_iter {
                // Make sure the generated values correspond to the current instruction.
                if !insn_fields_check(
                    0,
                    0,
                    3,
                    0,
                    0,
                    operand_values[0] & 7,
                    operand_values[1] & 7,
                    operand_values[2] & 7,
                ) {
                    continue;
                }

                // We use the test values to create the instruction encoding.
                let mut initial_insn = insn_base;
                initial_insn |= (operand_values[0] & 7) << 6;
                initial_insn |= (operand_values[1] & 7) << 3;
                initial_insn |= (operand_values[2] & 7) << 0;
                
                let initial_insn = initial_insn as u16;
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
                    continue;
                }

                llvm_decoded_insn_count += 1;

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

                let mut charm_insn_bytes = encoder.take();
                formatter.format(&mut charm_it_formatted, &config, &charm_it).unwrap();
                formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

                charm_decoded_insn_count += 1;

                // We make sure both the encoded and formatted instruction correspond to
                // LLVM's output.
                assert_eq!(charm_it_formatted, llvm_it_formatted);
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);

                // Instructions are sometimes decoded from incorrect encodings, thus
                // the re-encoded (and now correct) version won't match the original one.
                // To address this, we take Charm's output and disassemble it using
                // LLVM. We then compare the formatted instruction to the one returned
                // by Charm and make sure they correspond.
                if charm_insn_bytes != initial_insn_bytes {
                    let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                    let llvm_insn_formatted = llvm_insn_array[1].clone();
                    assert_eq!(charm_insn_formatted, llvm_insn_formatted);
                }
            }

            // Make sure that at least one instrution was decoded, and that LLVM and
            // Charm decoded the same amount of instructions.
            assert!(
                llvm_decoded_insn_count != 0 
                || charm_decoded_insn_count == llvm_decoded_insn_count
            );
            }
    }

    #[test]
    fn test_add_r_t1_alt_2() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_15: u32, field_13: u32, field_12: u32, field_10: u32, S: u32, Rm: u32, Rn: u32, Rd: u32) -> bool {
            if !(field_15 == 0b0) {
                return false;
            }
            if !(field_13 == 0b0) {
                return false;
            }
            if !(field_12 == 0b11) {
                return false;
            }
            if !(field_10 == 0b0) {
                return false;
            }
            if !(S == 0b0) {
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
        let insn_base = 0b00000000000000000001100000000000u32;

        // Bitwidths of variable fields used in the encoding.
        let operand_values_bitwidths = [3, 3, 3];

        // The iterator that will generate values for each variable fields.
        let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

        // The number of instructions Charm was able to decode.
        let mut charm_decoded_insn_count = 0;
        // The number of instructions LLVM was able to decode.
        let mut llvm_decoded_insn_count = 0;

        for operand_values in operand_values_iter {
            // Make sure the generated values correspond to the current instruction.
            if !insn_fields_check(
                0,
                0,
                3,
                0,
                0,
                operand_values[0] & 7,
                operand_values[1] & 7,
                operand_values[2] & 7,
            ) {
                continue;
            }

            // We use the test values to create the instruction encoding.
            let mut initial_insn = insn_base;
            initial_insn |= (operand_values[0] & 7) << 6;
            initial_insn |= (operand_values[1] & 7) << 3;
            initial_insn |= (operand_values[2] & 7) << 0;
            
            let initial_insn = initial_insn as u16;
            let mut initial_insn_bytes = initial_insn.to_le_bytes();
            

            // The instruction is first decoded using LLVM.
            let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut initial_insn_bytes, 0);

            // If LLVM returns an error, we assume the instruction is invalid and
            // simply return.
            if llvm_insn_array.is_empty() {
                // TODO: add a check to ensure Charm also fails to decode this
                // instruction once the ARM pseudocode interpreter has been implemented.
                continue;
            }
            llvm_decoded_insn_count += 1;

            // LLVM returns an array of string, since we disassembled one instruction
            // we only need the first one.
            let llvm_insn_formatted = llvm_insn_array[0].clone();
            let llvm_insn_formatted = llvm_insn_formatted
                .split_once(" /")
                .unwrap_or((llvm_insn_formatted.as_str(), ""))
                .0.to_owned();

            // TODO: We skip hints for now.
            if llvm_insn_formatted.starts_with("hint") {
                continue;
            }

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
            
            let mut charm_insn_bytes = encoder.take();
            formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

            charm_decoded_insn_count += 1;

            // We make sure both the encoded and formatted instruction correspond to
            // LLVM's output.
            assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            
            // Instructions are sometimes decoded from incorrect encodings, thus
            // the re-encoded (and now correct) version won't match the original one.
            // To address this, we take Charm's output and disassemble it using
            // LLVM. We then compare the formatted instruction to the one returned
            // by Charm and make sure they correspond.
            if charm_insn_bytes != initial_insn_bytes {
                let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                let llvm_insn_formatted = llvm_insn_array[0].clone();
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            }
        }

        // Make sure that at least one instrution was decoded, and that LLVM and
        // Charm decoded the same amount of instructions.
        assert!(
            llvm_decoded_insn_count != 0 
            || charm_decoded_insn_count == llvm_decoded_insn_count
        );
        }

    #[test]
    fn test_it_add_r_t1_alt_2() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_15: u32, field_13: u32, field_12: u32, field_10: u32, S: u32, Rm: u32, Rn: u32, Rd: u32) -> bool {
            if !(field_15 == 0b0) {
                return false;
            }
            if !(field_13 == 0b0) {
                return false;
            }
            if !(field_12 == 0b11) {
                return false;
            }
            if !(field_10 == 0b0) {
                return false;
            }
            if !(S == 0b0) {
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
        let insn_base = 0b00000000000000000001100000000000u32;

        for cond in 0..15 {
            // TODO:
            if cond == 14 {
                continue;
            }

            // Bitwidths of variable fields used in the encoding.
            let operand_values_bitwidths = [3, 3, 3];

            // The iterator that will generate values for each variable fields.
            let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

            // The number of instructions Charm was able to decode.
            let mut charm_decoded_insn_count = 0;
            // The number of instructions LLVM was able to decode.
            let mut llvm_decoded_insn_count = 0;

            for operand_values in operand_values_iter {
                // Make sure the generated values correspond to the current instruction.
                if !insn_fields_check(
                    0,
                    0,
                    3,
                    0,
                    0,
                    operand_values[0] & 7,
                    operand_values[1] & 7,
                    operand_values[2] & 7,
                ) {
                    continue;
                }

                // We use the test values to create the instruction encoding.
                let mut initial_insn = insn_base;
                initial_insn |= (operand_values[0] & 7) << 6;
                initial_insn |= (operand_values[1] & 7) << 3;
                initial_insn |= (operand_values[2] & 7) << 0;
                
                let initial_insn = initial_insn as u16;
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
                    continue;
                }

                llvm_decoded_insn_count += 1;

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

                let mut charm_insn_bytes = encoder.take();
                formatter.format(&mut charm_it_formatted, &config, &charm_it).unwrap();
                formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

                charm_decoded_insn_count += 1;

                // We make sure both the encoded and formatted instruction correspond to
                // LLVM's output.
                assert_eq!(charm_it_formatted, llvm_it_formatted);
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);

                // Instructions are sometimes decoded from incorrect encodings, thus
                // the re-encoded (and now correct) version won't match the original one.
                // To address this, we take Charm's output and disassemble it using
                // LLVM. We then compare the formatted instruction to the one returned
                // by Charm and make sure they correspond.
                if charm_insn_bytes != initial_insn_bytes {
                    let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                    let llvm_insn_formatted = llvm_insn_array[1].clone();
                    assert_eq!(charm_insn_formatted, llvm_insn_formatted);
                }
            }

            // Make sure that at least one instrution was decoded, and that LLVM and
            // Charm decoded the same amount of instructions.
            assert!(
                llvm_decoded_insn_count != 0 
                || charm_decoded_insn_count == llvm_decoded_insn_count
            );
            }
    }

    #[test]
    fn test_add_r_t2_alt_1() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_15: u32, op: u32, DN: u32, Rm: u32, Rdn: u32) -> bool {
            if !(field_15 == 0b10001) {
                return false;
            }
            if !(op == 0b0) {
                return false;
            }
            if !(Rm != 0b1101) {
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
        let insn_base = 0b00000000000000000100010000000000u32;

        // Bitwidths of variable fields used in the encoding.
        let operand_values_bitwidths = [1, 4, 3];

        // The iterator that will generate values for each variable fields.
        let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

        // The number of instructions Charm was able to decode.
        let mut charm_decoded_insn_count = 0;
        // The number of instructions LLVM was able to decode.
        let mut llvm_decoded_insn_count = 0;

        for operand_values in operand_values_iter {
            // Make sure the generated values correspond to the current instruction.
            if !insn_fields_check(
                17,
                0,
                operand_values[0] & 1,
                operand_values[1] & 15,
                operand_values[2] & 7,
            ) {
                continue;
            }

            // We use the test values to create the instruction encoding.
            let mut initial_insn = insn_base;
            initial_insn |= (operand_values[0] & 1) << 7;
            initial_insn |= (operand_values[1] & 15) << 3;
            initial_insn |= (operand_values[2] & 7) << 0;
            
            let initial_insn = initial_insn as u16;
            let mut initial_insn_bytes = initial_insn.to_le_bytes();
            

            // The instruction is first decoded using LLVM.
            let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut initial_insn_bytes, 0);

            // If LLVM returns an error, we assume the instruction is invalid and
            // simply return.
            if llvm_insn_array.is_empty() {
                // TODO: add a check to ensure Charm also fails to decode this
                // instruction once the ARM pseudocode interpreter has been implemented.
                continue;
            }
            llvm_decoded_insn_count += 1;

            // LLVM returns an array of string, since we disassembled one instruction
            // we only need the first one.
            let llvm_insn_formatted = llvm_insn_array[0].clone();
            let llvm_insn_formatted = llvm_insn_formatted
                .split_once(" /")
                .unwrap_or((llvm_insn_formatted.as_str(), ""))
                .0.to_owned();

            // TODO: We skip hints for now.
            if llvm_insn_formatted.starts_with("hint") {
                continue;
            }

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
            
            let mut charm_insn_bytes = encoder.take();
            formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

            charm_decoded_insn_count += 1;

            // We make sure both the encoded and formatted instruction correspond to
            // LLVM's output.
            assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            
            // Instructions are sometimes decoded from incorrect encodings, thus
            // the re-encoded (and now correct) version won't match the original one.
            // To address this, we take Charm's output and disassemble it using
            // LLVM. We then compare the formatted instruction to the one returned
            // by Charm and make sure they correspond.
            if charm_insn_bytes != initial_insn_bytes {
                let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                let llvm_insn_formatted = llvm_insn_array[0].clone();
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            }
        }

        // Make sure that at least one instrution was decoded, and that LLVM and
        // Charm decoded the same amount of instructions.
        assert!(
            llvm_decoded_insn_count != 0 
            || charm_decoded_insn_count == llvm_decoded_insn_count
        );
        }

    #[test]
    fn test_it_add_r_t2_alt_1() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_15: u32, op: u32, DN: u32, Rm: u32, Rdn: u32) -> bool {
            if !(field_15 == 0b10001) {
                return false;
            }
            if !(op == 0b0) {
                return false;
            }
            if !(Rm != 0b1101) {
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
        let insn_base = 0b00000000000000000100010000000000u32;

        for cond in 0..15 {
            // TODO:
            if cond == 14 {
                continue;
            }

            // Bitwidths of variable fields used in the encoding.
            let operand_values_bitwidths = [1, 4, 3];

            // The iterator that will generate values for each variable fields.
            let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

            // The number of instructions Charm was able to decode.
            let mut charm_decoded_insn_count = 0;
            // The number of instructions LLVM was able to decode.
            let mut llvm_decoded_insn_count = 0;

            for operand_values in operand_values_iter {
                // Make sure the generated values correspond to the current instruction.
                if !insn_fields_check(
                    17,
                    0,
                    operand_values[0] & 1,
                    operand_values[1] & 15,
                    operand_values[2] & 7,
                ) {
                    continue;
                }

                // We use the test values to create the instruction encoding.
                let mut initial_insn = insn_base;
                initial_insn |= (operand_values[0] & 1) << 7;
                initial_insn |= (operand_values[1] & 15) << 3;
                initial_insn |= (operand_values[2] & 7) << 0;
                
                let initial_insn = initial_insn as u16;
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
                    continue;
                }

                llvm_decoded_insn_count += 1;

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

                let mut charm_insn_bytes = encoder.take();
                formatter.format(&mut charm_it_formatted, &config, &charm_it).unwrap();
                formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

                charm_decoded_insn_count += 1;

                // We make sure both the encoded and formatted instruction correspond to
                // LLVM's output.
                assert_eq!(charm_it_formatted, llvm_it_formatted);
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);

                // Instructions are sometimes decoded from incorrect encodings, thus
                // the re-encoded (and now correct) version won't match the original one.
                // To address this, we take Charm's output and disassemble it using
                // LLVM. We then compare the formatted instruction to the one returned
                // by Charm and make sure they correspond.
                if charm_insn_bytes != initial_insn_bytes {
                    let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                    let llvm_insn_formatted = llvm_insn_array[1].clone();
                    assert_eq!(charm_insn_formatted, llvm_insn_formatted);
                }
            }

            // Make sure that at least one instrution was decoded, and that LLVM and
            // Charm decoded the same amount of instructions.
            assert!(
                llvm_decoded_insn_count != 0 
                || charm_decoded_insn_count == llvm_decoded_insn_count
            );
            }
    }

    #[test]
    fn test_add_r_t2_alt_2() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_15: u32, op: u32, DN: u32, Rm: u32, Rdn: u32) -> bool {
            if !(field_15 == 0b10001) {
                return false;
            }
            if !(op == 0b0) {
                return false;
            }
            if !(Rm != 0b1101) {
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
        let insn_base = 0b00000000000000000100010000000000u32;

        // Bitwidths of variable fields used in the encoding.
        let operand_values_bitwidths = [1, 4, 3];

        // The iterator that will generate values for each variable fields.
        let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

        // The number of instructions Charm was able to decode.
        let mut charm_decoded_insn_count = 0;
        // The number of instructions LLVM was able to decode.
        let mut llvm_decoded_insn_count = 0;

        for operand_values in operand_values_iter {
            // Make sure the generated values correspond to the current instruction.
            if !insn_fields_check(
                17,
                0,
                operand_values[0] & 1,
                operand_values[1] & 15,
                operand_values[2] & 7,
            ) {
                continue;
            }

            // We use the test values to create the instruction encoding.
            let mut initial_insn = insn_base;
            initial_insn |= (operand_values[0] & 1) << 7;
            initial_insn |= (operand_values[1] & 15) << 3;
            initial_insn |= (operand_values[2] & 7) << 0;
            
            let initial_insn = initial_insn as u16;
            let mut initial_insn_bytes = initial_insn.to_le_bytes();
            

            // The instruction is first decoded using LLVM.
            let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut initial_insn_bytes, 0);

            // If LLVM returns an error, we assume the instruction is invalid and
            // simply return.
            if llvm_insn_array.is_empty() {
                // TODO: add a check to ensure Charm also fails to decode this
                // instruction once the ARM pseudocode interpreter has been implemented.
                continue;
            }
            llvm_decoded_insn_count += 1;

            // LLVM returns an array of string, since we disassembled one instruction
            // we only need the first one.
            let llvm_insn_formatted = llvm_insn_array[0].clone();
            let llvm_insn_formatted = llvm_insn_formatted
                .split_once(" /")
                .unwrap_or((llvm_insn_formatted.as_str(), ""))
                .0.to_owned();

            // TODO: We skip hints for now.
            if llvm_insn_formatted.starts_with("hint") {
                continue;
            }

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
            
            let mut charm_insn_bytes = encoder.take();
            formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

            charm_decoded_insn_count += 1;

            // We make sure both the encoded and formatted instruction correspond to
            // LLVM's output.
            assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            
            // Instructions are sometimes decoded from incorrect encodings, thus
            // the re-encoded (and now correct) version won't match the original one.
            // To address this, we take Charm's output and disassemble it using
            // LLVM. We then compare the formatted instruction to the one returned
            // by Charm and make sure they correspond.
            if charm_insn_bytes != initial_insn_bytes {
                let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                let llvm_insn_formatted = llvm_insn_array[0].clone();
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            }
        }

        // Make sure that at least one instrution was decoded, and that LLVM and
        // Charm decoded the same amount of instructions.
        assert!(
            llvm_decoded_insn_count != 0 
            || charm_decoded_insn_count == llvm_decoded_insn_count
        );
        }

    #[test]
    fn test_it_add_r_t2_alt_2() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_15: u32, op: u32, DN: u32, Rm: u32, Rdn: u32) -> bool {
            if !(field_15 == 0b10001) {
                return false;
            }
            if !(op == 0b0) {
                return false;
            }
            if !(Rm != 0b1101) {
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
        let insn_base = 0b00000000000000000100010000000000u32;

        for cond in 0..15 {
            // TODO:
            if cond == 14 {
                continue;
            }

            // Bitwidths of variable fields used in the encoding.
            let operand_values_bitwidths = [1, 4, 3];

            // The iterator that will generate values for each variable fields.
            let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

            // The number of instructions Charm was able to decode.
            let mut charm_decoded_insn_count = 0;
            // The number of instructions LLVM was able to decode.
            let mut llvm_decoded_insn_count = 0;

            for operand_values in operand_values_iter {
                // Make sure the generated values correspond to the current instruction.
                if !insn_fields_check(
                    17,
                    0,
                    operand_values[0] & 1,
                    operand_values[1] & 15,
                    operand_values[2] & 7,
                ) {
                    continue;
                }

                // We use the test values to create the instruction encoding.
                let mut initial_insn = insn_base;
                initial_insn |= (operand_values[0] & 1) << 7;
                initial_insn |= (operand_values[1] & 15) << 3;
                initial_insn |= (operand_values[2] & 7) << 0;
                
                let initial_insn = initial_insn as u16;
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
                    continue;
                }

                llvm_decoded_insn_count += 1;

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

                let mut charm_insn_bytes = encoder.take();
                formatter.format(&mut charm_it_formatted, &config, &charm_it).unwrap();
                formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

                charm_decoded_insn_count += 1;

                // We make sure both the encoded and formatted instruction correspond to
                // LLVM's output.
                assert_eq!(charm_it_formatted, llvm_it_formatted);
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);

                // Instructions are sometimes decoded from incorrect encodings, thus
                // the re-encoded (and now correct) version won't match the original one.
                // To address this, we take Charm's output and disassemble it using
                // LLVM. We then compare the formatted instruction to the one returned
                // by Charm and make sure they correspond.
                if charm_insn_bytes != initial_insn_bytes {
                    let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                    let llvm_insn_formatted = llvm_insn_array[1].clone();
                    assert_eq!(charm_insn_formatted, llvm_insn_formatted);
                }
            }

            // Make sure that at least one instrution was decoded, and that LLVM and
            // Charm decoded the same amount of instructions.
            assert!(
                llvm_decoded_insn_count != 0 
                || charm_decoded_insn_count == llvm_decoded_insn_count
            );
            }
    }

    #[test]
    fn test_add_r_t3_rrx() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, imm3: u32, imm2: u32, stype: u32, Rn: u32, Rd: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b0) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
                return false;
            }
            if !(imm3 == 0b0) {
                return false;
            }
            if !(imm2 == 0b0) {
                return false;
            }
            if !(stype == 0b11) {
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
        let insn_base = 0b11101011000000000000000000110000u32;

        // Bitwidths of variable fields used in the encoding.
        let operand_values_bitwidths = [4, 4, 4];

        // The iterator that will generate values for each variable fields.
        let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

        // The number of instructions Charm was able to decode.
        let mut charm_decoded_insn_count = 0;
        // The number of instructions LLVM was able to decode.
        let mut llvm_decoded_insn_count = 0;

        for operand_values in operand_values_iter {
            // Make sure the generated values correspond to the current instruction.
            if !insn_fields_check(
                117,
                8,
                0,
                0,
                0,
                0,
                3,
                operand_values[0] & 15,
                operand_values[1] & 15,
                operand_values[2] & 15,
            ) {
                continue;
            }

            // We use the test values to create the instruction encoding.
            let mut initial_insn = insn_base;
            initial_insn |= (operand_values[0] & 15) << 16;
            initial_insn |= (operand_values[1] & 15) << 8;
            initial_insn |= (operand_values[2] & 15) << 0;
            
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
                continue;
            }
            llvm_decoded_insn_count += 1;

            // LLVM returns an array of string, since we disassembled one instruction
            // we only need the first one.
            let llvm_insn_formatted = llvm_insn_array[0].clone();
            let llvm_insn_formatted = llvm_insn_formatted
                .split_once(" /")
                .unwrap_or((llvm_insn_formatted.as_str(), ""))
                .0.to_owned();

            // TODO: We skip hints for now.
            if llvm_insn_formatted.starts_with("hint") {
                continue;
            }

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
            
            let mut charm_insn_bytes = encoder.take();
            formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

            charm_decoded_insn_count += 1;

            // We make sure both the encoded and formatted instruction correspond to
            // LLVM's output.
            assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            
            // Instructions are sometimes decoded from incorrect encodings, thus
            // the re-encoded (and now correct) version won't match the original one.
            // To address this, we take Charm's output and disassemble it using
            // LLVM. We then compare the formatted instruction to the one returned
            // by Charm and make sure they correspond.
            if charm_insn_bytes != initial_insn_bytes {
                let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                let llvm_insn_formatted = llvm_insn_array[0].clone();
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            }
        }

        // Make sure that at least one instrution was decoded, and that LLVM and
        // Charm decoded the same amount of instructions.
        assert!(
            llvm_decoded_insn_count != 0 
            || charm_decoded_insn_count == llvm_decoded_insn_count
        );
        }

    #[test]
    fn test_it_add_r_t3_rrx() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, imm3: u32, imm2: u32, stype: u32, Rn: u32, Rd: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b0) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
                return false;
            }
            if !(imm3 == 0b0) {
                return false;
            }
            if !(imm2 == 0b0) {
                return false;
            }
            if !(stype == 0b11) {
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
        let insn_base = 0b11101011000000000000000000110000u32;

        for cond in 0..15 {
            // TODO:
            if cond == 14 {
                continue;
            }

            // Bitwidths of variable fields used in the encoding.
            let operand_values_bitwidths = [4, 4, 4];

            // The iterator that will generate values for each variable fields.
            let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

            // The number of instructions Charm was able to decode.
            let mut charm_decoded_insn_count = 0;
            // The number of instructions LLVM was able to decode.
            let mut llvm_decoded_insn_count = 0;

            for operand_values in operand_values_iter {
                // Make sure the generated values correspond to the current instruction.
                if !insn_fields_check(
                    117,
                    8,
                    0,
                    0,
                    0,
                    0,
                    3,
                    operand_values[0] & 15,
                    operand_values[1] & 15,
                    operand_values[2] & 15,
                ) {
                    continue;
                }

                // We use the test values to create the instruction encoding.
                let mut initial_insn = insn_base;
                initial_insn |= (operand_values[0] & 15) << 16;
                initial_insn |= (operand_values[1] & 15) << 8;
                initial_insn |= (operand_values[2] & 15) << 0;
                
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
                    continue;
                }

                llvm_decoded_insn_count += 1;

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

                let mut charm_insn_bytes = encoder.take();
                formatter.format(&mut charm_it_formatted, &config, &charm_it).unwrap();
                formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

                charm_decoded_insn_count += 1;

                // We make sure both the encoded and formatted instruction correspond to
                // LLVM's output.
                assert_eq!(charm_it_formatted, llvm_it_formatted);
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);

                // Instructions are sometimes decoded from incorrect encodings, thus
                // the re-encoded (and now correct) version won't match the original one.
                // To address this, we take Charm's output and disassemble it using
                // LLVM. We then compare the formatted instruction to the one returned
                // by Charm and make sure they correspond.
                if charm_insn_bytes != initial_insn_bytes {
                    let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                    let llvm_insn_formatted = llvm_insn_array[1].clone();
                    assert_eq!(charm_insn_formatted, llvm_insn_formatted);
                }
            }

            // Make sure that at least one instrution was decoded, and that LLVM and
            // Charm decoded the same amount of instructions.
            assert!(
                llvm_decoded_insn_count != 0 
                || charm_decoded_insn_count == llvm_decoded_insn_count
            );
            }
    }

    #[test]
    fn test_add_r_t3_alt_1() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, Rn: u32, imm3: u32, Rd: u32, imm2: u32, stype: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b0) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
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
        let insn_base = 0b11101011000000000000000000000000u32;

        // Bitwidths of variable fields used in the encoding.
        let operand_values_bitwidths = [4, 3, 4, 2, 2, 4];

        // The iterator that will generate values for each variable fields.
        let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

        // The number of instructions Charm was able to decode.
        let mut charm_decoded_insn_count = 0;
        // The number of instructions LLVM was able to decode.
        let mut llvm_decoded_insn_count = 0;

        for operand_values in operand_values_iter {
            // Make sure the generated values correspond to the current instruction.
            if !insn_fields_check(
                117,
                8,
                0,
                0,
                operand_values[0] & 15,
                operand_values[1] & 7,
                operand_values[2] & 15,
                operand_values[3] & 3,
                operand_values[4] & 3,
                operand_values[5] & 15,
            ) {
                continue;
            }

            // We use the test values to create the instruction encoding.
            let mut initial_insn = insn_base;
            initial_insn |= (operand_values[0] & 15) << 16;
            initial_insn |= (operand_values[1] & 7) << 12;
            initial_insn |= (operand_values[2] & 15) << 8;
            initial_insn |= (operand_values[3] & 3) << 6;
            initial_insn |= (operand_values[4] & 3) << 4;
            initial_insn |= (operand_values[5] & 15) << 0;
            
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
                continue;
            }
            llvm_decoded_insn_count += 1;

            // LLVM returns an array of string, since we disassembled one instruction
            // we only need the first one.
            let llvm_insn_formatted = llvm_insn_array[0].clone();
            let llvm_insn_formatted = llvm_insn_formatted
                .split_once(" /")
                .unwrap_or((llvm_insn_formatted.as_str(), ""))
                .0.to_owned();

            // TODO: We skip hints for now.
            if llvm_insn_formatted.starts_with("hint") {
                continue;
            }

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
            
            let mut charm_insn_bytes = encoder.take();
            formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

            charm_decoded_insn_count += 1;

            // We make sure both the encoded and formatted instruction correspond to
            // LLVM's output.
            assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            
            // Instructions are sometimes decoded from incorrect encodings, thus
            // the re-encoded (and now correct) version won't match the original one.
            // To address this, we take Charm's output and disassemble it using
            // LLVM. We then compare the formatted instruction to the one returned
            // by Charm and make sure they correspond.
            if charm_insn_bytes != initial_insn_bytes {
                let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                let llvm_insn_formatted = llvm_insn_array[0].clone();
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            }
        }

        // Make sure that at least one instrution was decoded, and that LLVM and
        // Charm decoded the same amount of instructions.
        assert!(
            llvm_decoded_insn_count != 0 
            || charm_decoded_insn_count == llvm_decoded_insn_count
        );
        }

    #[test]
    fn test_it_add_r_t3_alt_1() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, Rn: u32, imm3: u32, Rd: u32, imm2: u32, stype: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b0) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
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
        let insn_base = 0b11101011000000000000000000000000u32;

        for cond in 0..15 {
            // TODO:
            if cond == 14 {
                continue;
            }

            // Bitwidths of variable fields used in the encoding.
            let operand_values_bitwidths = [4, 3, 4, 2, 2, 4];

            // The iterator that will generate values for each variable fields.
            let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

            // The number of instructions Charm was able to decode.
            let mut charm_decoded_insn_count = 0;
            // The number of instructions LLVM was able to decode.
            let mut llvm_decoded_insn_count = 0;

            for operand_values in operand_values_iter {
                // Make sure the generated values correspond to the current instruction.
                if !insn_fields_check(
                    117,
                    8,
                    0,
                    0,
                    operand_values[0] & 15,
                    operand_values[1] & 7,
                    operand_values[2] & 15,
                    operand_values[3] & 3,
                    operand_values[4] & 3,
                    operand_values[5] & 15,
                ) {
                    continue;
                }

                // We use the test values to create the instruction encoding.
                let mut initial_insn = insn_base;
                initial_insn |= (operand_values[0] & 15) << 16;
                initial_insn |= (operand_values[1] & 7) << 12;
                initial_insn |= (operand_values[2] & 15) << 8;
                initial_insn |= (operand_values[3] & 3) << 6;
                initial_insn |= (operand_values[4] & 3) << 4;
                initial_insn |= (operand_values[5] & 15) << 0;
                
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
                    continue;
                }

                llvm_decoded_insn_count += 1;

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

                let mut charm_insn_bytes = encoder.take();
                formatter.format(&mut charm_it_formatted, &config, &charm_it).unwrap();
                formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

                charm_decoded_insn_count += 1;

                // We make sure both the encoded and formatted instruction correspond to
                // LLVM's output.
                assert_eq!(charm_it_formatted, llvm_it_formatted);
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);

                // Instructions are sometimes decoded from incorrect encodings, thus
                // the re-encoded (and now correct) version won't match the original one.
                // To address this, we take Charm's output and disassemble it using
                // LLVM. We then compare the formatted instruction to the one returned
                // by Charm and make sure they correspond.
                if charm_insn_bytes != initial_insn_bytes {
                    let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                    let llvm_insn_formatted = llvm_insn_array[1].clone();
                    assert_eq!(charm_insn_formatted, llvm_insn_formatted);
                }
            }

            // Make sure that at least one instrution was decoded, and that LLVM and
            // Charm decoded the same amount of instructions.
            assert!(
                llvm_decoded_insn_count != 0 
                || charm_decoded_insn_count == llvm_decoded_insn_count
            );
            }
    }

    #[test]
    fn test_add_r_t3_alt_2() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, Rn: u32, imm3: u32, Rd: u32, imm2: u32, stype: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b0) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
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
        let insn_base = 0b11101011000000000000000000000000u32;

        // Bitwidths of variable fields used in the encoding.
        let operand_values_bitwidths = [4, 3, 4, 2, 2, 4];

        // The iterator that will generate values for each variable fields.
        let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

        // The number of instructions Charm was able to decode.
        let mut charm_decoded_insn_count = 0;
        // The number of instructions LLVM was able to decode.
        let mut llvm_decoded_insn_count = 0;

        for operand_values in operand_values_iter {
            // Make sure the generated values correspond to the current instruction.
            if !insn_fields_check(
                117,
                8,
                0,
                0,
                operand_values[0] & 15,
                operand_values[1] & 7,
                operand_values[2] & 15,
                operand_values[3] & 3,
                operand_values[4] & 3,
                operand_values[5] & 15,
            ) {
                continue;
            }

            // We use the test values to create the instruction encoding.
            let mut initial_insn = insn_base;
            initial_insn |= (operand_values[0] & 15) << 16;
            initial_insn |= (operand_values[1] & 7) << 12;
            initial_insn |= (operand_values[2] & 15) << 8;
            initial_insn |= (operand_values[3] & 3) << 6;
            initial_insn |= (operand_values[4] & 3) << 4;
            initial_insn |= (operand_values[5] & 15) << 0;
            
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
                continue;
            }
            llvm_decoded_insn_count += 1;

            // LLVM returns an array of string, since we disassembled one instruction
            // we only need the first one.
            let llvm_insn_formatted = llvm_insn_array[0].clone();
            let llvm_insn_formatted = llvm_insn_formatted
                .split_once(" /")
                .unwrap_or((llvm_insn_formatted.as_str(), ""))
                .0.to_owned();

            // TODO: We skip hints for now.
            if llvm_insn_formatted.starts_with("hint") {
                continue;
            }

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
            
            let mut charm_insn_bytes = encoder.take();
            formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

            charm_decoded_insn_count += 1;

            // We make sure both the encoded and formatted instruction correspond to
            // LLVM's output.
            assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            
            // Instructions are sometimes decoded from incorrect encodings, thus
            // the re-encoded (and now correct) version won't match the original one.
            // To address this, we take Charm's output and disassemble it using
            // LLVM. We then compare the formatted instruction to the one returned
            // by Charm and make sure they correspond.
            if charm_insn_bytes != initial_insn_bytes {
                let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                let llvm_insn_formatted = llvm_insn_array[0].clone();
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            }
        }

        // Make sure that at least one instrution was decoded, and that LLVM and
        // Charm decoded the same amount of instructions.
        assert!(
            llvm_decoded_insn_count != 0 
            || charm_decoded_insn_count == llvm_decoded_insn_count
        );
        }

    #[test]
    fn test_it_add_r_t3_alt_2() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, Rn: u32, imm3: u32, Rd: u32, imm2: u32, stype: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b0) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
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
        let insn_base = 0b11101011000000000000000000000000u32;

        for cond in 0..15 {
            // TODO:
            if cond == 14 {
                continue;
            }

            // Bitwidths of variable fields used in the encoding.
            let operand_values_bitwidths = [4, 3, 4, 2, 2, 4];

            // The iterator that will generate values for each variable fields.
            let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

            // The number of instructions Charm was able to decode.
            let mut charm_decoded_insn_count = 0;
            // The number of instructions LLVM was able to decode.
            let mut llvm_decoded_insn_count = 0;

            for operand_values in operand_values_iter {
                // Make sure the generated values correspond to the current instruction.
                if !insn_fields_check(
                    117,
                    8,
                    0,
                    0,
                    operand_values[0] & 15,
                    operand_values[1] & 7,
                    operand_values[2] & 15,
                    operand_values[3] & 3,
                    operand_values[4] & 3,
                    operand_values[5] & 15,
                ) {
                    continue;
                }

                // We use the test values to create the instruction encoding.
                let mut initial_insn = insn_base;
                initial_insn |= (operand_values[0] & 15) << 16;
                initial_insn |= (operand_values[1] & 7) << 12;
                initial_insn |= (operand_values[2] & 15) << 8;
                initial_insn |= (operand_values[3] & 3) << 6;
                initial_insn |= (operand_values[4] & 3) << 4;
                initial_insn |= (operand_values[5] & 15) << 0;
                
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
                    continue;
                }

                llvm_decoded_insn_count += 1;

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

                let mut charm_insn_bytes = encoder.take();
                formatter.format(&mut charm_it_formatted, &config, &charm_it).unwrap();
                formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

                charm_decoded_insn_count += 1;

                // We make sure both the encoded and formatted instruction correspond to
                // LLVM's output.
                assert_eq!(charm_it_formatted, llvm_it_formatted);
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);

                // Instructions are sometimes decoded from incorrect encodings, thus
                // the re-encoded (and now correct) version won't match the original one.
                // To address this, we take Charm's output and disassemble it using
                // LLVM. We then compare the formatted instruction to the one returned
                // by Charm and make sure they correspond.
                if charm_insn_bytes != initial_insn_bytes {
                    let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                    let llvm_insn_formatted = llvm_insn_array[1].clone();
                    assert_eq!(charm_insn_formatted, llvm_insn_formatted);
                }
            }

            // Make sure that at least one instrution was decoded, and that LLVM and
            // Charm decoded the same amount of instructions.
            assert!(
                llvm_decoded_insn_count != 0 
                || charm_decoded_insn_count == llvm_decoded_insn_count
            );
            }
    }

    #[test]
    fn test_add_r_t3_alt_3() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, Rn: u32, imm3: u32, Rd: u32, imm2: u32, stype: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b0) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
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
        let insn_base = 0b11101011000000000000000000000000u32;

        // Bitwidths of variable fields used in the encoding.
        let operand_values_bitwidths = [4, 3, 4, 2, 2, 4];

        // The iterator that will generate values for each variable fields.
        let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

        // The number of instructions Charm was able to decode.
        let mut charm_decoded_insn_count = 0;
        // The number of instructions LLVM was able to decode.
        let mut llvm_decoded_insn_count = 0;

        for operand_values in operand_values_iter {
            // Make sure the generated values correspond to the current instruction.
            if !insn_fields_check(
                117,
                8,
                0,
                0,
                operand_values[0] & 15,
                operand_values[1] & 7,
                operand_values[2] & 15,
                operand_values[3] & 3,
                operand_values[4] & 3,
                operand_values[5] & 15,
            ) {
                continue;
            }

            // We use the test values to create the instruction encoding.
            let mut initial_insn = insn_base;
            initial_insn |= (operand_values[0] & 15) << 16;
            initial_insn |= (operand_values[1] & 7) << 12;
            initial_insn |= (operand_values[2] & 15) << 8;
            initial_insn |= (operand_values[3] & 3) << 6;
            initial_insn |= (operand_values[4] & 3) << 4;
            initial_insn |= (operand_values[5] & 15) << 0;
            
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
                continue;
            }
            llvm_decoded_insn_count += 1;

            // LLVM returns an array of string, since we disassembled one instruction
            // we only need the first one.
            let llvm_insn_formatted = llvm_insn_array[0].clone();
            let llvm_insn_formatted = llvm_insn_formatted
                .split_once(" /")
                .unwrap_or((llvm_insn_formatted.as_str(), ""))
                .0.to_owned();

            // TODO: We skip hints for now.
            if llvm_insn_formatted.starts_with("hint") {
                continue;
            }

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
            
            let mut charm_insn_bytes = encoder.take();
            formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

            charm_decoded_insn_count += 1;

            // We make sure both the encoded and formatted instruction correspond to
            // LLVM's output.
            assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            
            // Instructions are sometimes decoded from incorrect encodings, thus
            // the re-encoded (and now correct) version won't match the original one.
            // To address this, we take Charm's output and disassemble it using
            // LLVM. We then compare the formatted instruction to the one returned
            // by Charm and make sure they correspond.
            if charm_insn_bytes != initial_insn_bytes {
                let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                let llvm_insn_formatted = llvm_insn_array[0].clone();
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            }
        }

        // Make sure that at least one instrution was decoded, and that LLVM and
        // Charm decoded the same amount of instructions.
        assert!(
            llvm_decoded_insn_count != 0 
            || charm_decoded_insn_count == llvm_decoded_insn_count
        );
        }

    #[test]
    fn test_it_add_r_t3_alt_3() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, Rn: u32, imm3: u32, Rd: u32, imm2: u32, stype: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b0) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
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
        let insn_base = 0b11101011000000000000000000000000u32;

        for cond in 0..15 {
            // TODO:
            if cond == 14 {
                continue;
            }

            // Bitwidths of variable fields used in the encoding.
            let operand_values_bitwidths = [4, 3, 4, 2, 2, 4];

            // The iterator that will generate values for each variable fields.
            let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

            // The number of instructions Charm was able to decode.
            let mut charm_decoded_insn_count = 0;
            // The number of instructions LLVM was able to decode.
            let mut llvm_decoded_insn_count = 0;

            for operand_values in operand_values_iter {
                // Make sure the generated values correspond to the current instruction.
                if !insn_fields_check(
                    117,
                    8,
                    0,
                    0,
                    operand_values[0] & 15,
                    operand_values[1] & 7,
                    operand_values[2] & 15,
                    operand_values[3] & 3,
                    operand_values[4] & 3,
                    operand_values[5] & 15,
                ) {
                    continue;
                }

                // We use the test values to create the instruction encoding.
                let mut initial_insn = insn_base;
                initial_insn |= (operand_values[0] & 15) << 16;
                initial_insn |= (operand_values[1] & 7) << 12;
                initial_insn |= (operand_values[2] & 15) << 8;
                initial_insn |= (operand_values[3] & 3) << 6;
                initial_insn |= (operand_values[4] & 3) << 4;
                initial_insn |= (operand_values[5] & 15) << 0;
                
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
                    continue;
                }

                llvm_decoded_insn_count += 1;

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

                let mut charm_insn_bytes = encoder.take();
                formatter.format(&mut charm_it_formatted, &config, &charm_it).unwrap();
                formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

                charm_decoded_insn_count += 1;

                // We make sure both the encoded and formatted instruction correspond to
                // LLVM's output.
                assert_eq!(charm_it_formatted, llvm_it_formatted);
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);

                // Instructions are sometimes decoded from incorrect encodings, thus
                // the re-encoded (and now correct) version won't match the original one.
                // To address this, we take Charm's output and disassemble it using
                // LLVM. We then compare the formatted instruction to the one returned
                // by Charm and make sure they correspond.
                if charm_insn_bytes != initial_insn_bytes {
                    let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                    let llvm_insn_formatted = llvm_insn_array[1].clone();
                    assert_eq!(charm_insn_formatted, llvm_insn_formatted);
                }
            }

            // Make sure that at least one instrution was decoded, and that LLVM and
            // Charm decoded the same amount of instructions.
            assert!(
                llvm_decoded_insn_count != 0 
                || charm_decoded_insn_count == llvm_decoded_insn_count
            );
            }
    }

    #[test]
    fn test_adds_r_t3_rrx() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, imm3: u32, imm2: u32, stype: u32, Rn: u32, Rd: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b1) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
                return false;
            }
            if !(imm3 == 0b0) {
                return false;
            }
            if !(imm2 == 0b0) {
                return false;
            }
            if !(stype == 0b11) {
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
        let insn_base = 0b11101011000100000000000000110000u32;

        // Bitwidths of variable fields used in the encoding.
        let operand_values_bitwidths = [4, 4, 4];

        // The iterator that will generate values for each variable fields.
        let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

        // The number of instructions Charm was able to decode.
        let mut charm_decoded_insn_count = 0;
        // The number of instructions LLVM was able to decode.
        let mut llvm_decoded_insn_count = 0;

        for operand_values in operand_values_iter {
            // Make sure the generated values correspond to the current instruction.
            if !insn_fields_check(
                117,
                8,
                1,
                0,
                0,
                0,
                3,
                operand_values[0] & 15,
                operand_values[1] & 15,
                operand_values[2] & 15,
            ) {
                continue;
            }

            // We use the test values to create the instruction encoding.
            let mut initial_insn = insn_base;
            initial_insn |= (operand_values[0] & 15) << 16;
            initial_insn |= (operand_values[1] & 15) << 8;
            initial_insn |= (operand_values[2] & 15) << 0;
            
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
                continue;
            }
            llvm_decoded_insn_count += 1;

            // LLVM returns an array of string, since we disassembled one instruction
            // we only need the first one.
            let llvm_insn_formatted = llvm_insn_array[0].clone();
            let llvm_insn_formatted = llvm_insn_formatted
                .split_once(" /")
                .unwrap_or((llvm_insn_formatted.as_str(), ""))
                .0.to_owned();

            // TODO: We skip hints for now.
            if llvm_insn_formatted.starts_with("hint") {
                continue;
            }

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
            
            let mut charm_insn_bytes = encoder.take();
            formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

            charm_decoded_insn_count += 1;

            // We make sure both the encoded and formatted instruction correspond to
            // LLVM's output.
            assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            
            // Instructions are sometimes decoded from incorrect encodings, thus
            // the re-encoded (and now correct) version won't match the original one.
            // To address this, we take Charm's output and disassemble it using
            // LLVM. We then compare the formatted instruction to the one returned
            // by Charm and make sure they correspond.
            if charm_insn_bytes != initial_insn_bytes {
                let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                let llvm_insn_formatted = llvm_insn_array[0].clone();
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            }
        }

        // Make sure that at least one instrution was decoded, and that LLVM and
        // Charm decoded the same amount of instructions.
        assert!(
            llvm_decoded_insn_count != 0 
            || charm_decoded_insn_count == llvm_decoded_insn_count
        );
        }

    #[test]
    fn test_it_adds_r_t3_rrx() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, imm3: u32, imm2: u32, stype: u32, Rn: u32, Rd: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b1) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
                return false;
            }
            if !(imm3 == 0b0) {
                return false;
            }
            if !(imm2 == 0b0) {
                return false;
            }
            if !(stype == 0b11) {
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
        let insn_base = 0b11101011000100000000000000110000u32;

        for cond in 0..15 {
            // TODO:
            if cond == 14 {
                continue;
            }

            // Bitwidths of variable fields used in the encoding.
            let operand_values_bitwidths = [4, 4, 4];

            // The iterator that will generate values for each variable fields.
            let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

            // The number of instructions Charm was able to decode.
            let mut charm_decoded_insn_count = 0;
            // The number of instructions LLVM was able to decode.
            let mut llvm_decoded_insn_count = 0;

            for operand_values in operand_values_iter {
                // Make sure the generated values correspond to the current instruction.
                if !insn_fields_check(
                    117,
                    8,
                    1,
                    0,
                    0,
                    0,
                    3,
                    operand_values[0] & 15,
                    operand_values[1] & 15,
                    operand_values[2] & 15,
                ) {
                    continue;
                }

                // We use the test values to create the instruction encoding.
                let mut initial_insn = insn_base;
                initial_insn |= (operand_values[0] & 15) << 16;
                initial_insn |= (operand_values[1] & 15) << 8;
                initial_insn |= (operand_values[2] & 15) << 0;
                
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
                    continue;
                }

                llvm_decoded_insn_count += 1;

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

                let mut charm_insn_bytes = encoder.take();
                formatter.format(&mut charm_it_formatted, &config, &charm_it).unwrap();
                formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

                charm_decoded_insn_count += 1;

                // We make sure both the encoded and formatted instruction correspond to
                // LLVM's output.
                assert_eq!(charm_it_formatted, llvm_it_formatted);
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);

                // Instructions are sometimes decoded from incorrect encodings, thus
                // the re-encoded (and now correct) version won't match the original one.
                // To address this, we take Charm's output and disassemble it using
                // LLVM. We then compare the formatted instruction to the one returned
                // by Charm and make sure they correspond.
                if charm_insn_bytes != initial_insn_bytes {
                    let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                    let llvm_insn_formatted = llvm_insn_array[1].clone();
                    assert_eq!(charm_insn_formatted, llvm_insn_formatted);
                }
            }

            // Make sure that at least one instrution was decoded, and that LLVM and
            // Charm decoded the same amount of instructions.
            assert!(
                llvm_decoded_insn_count != 0 
                || charm_decoded_insn_count == llvm_decoded_insn_count
            );
            }
    }

    #[test]
    fn test_adds_r_t3_alt_1() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, Rn: u32, imm3: u32, Rd: u32, imm2: u32, stype: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b1) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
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
        let insn_base = 0b11101011000100000000000000000000u32;

        // Bitwidths of variable fields used in the encoding.
        let operand_values_bitwidths = [4, 3, 4, 2, 2, 4];

        // The iterator that will generate values for each variable fields.
        let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

        // The number of instructions Charm was able to decode.
        let mut charm_decoded_insn_count = 0;
        // The number of instructions LLVM was able to decode.
        let mut llvm_decoded_insn_count = 0;

        for operand_values in operand_values_iter {
            // Make sure the generated values correspond to the current instruction.
            if !insn_fields_check(
                117,
                8,
                1,
                0,
                operand_values[0] & 15,
                operand_values[1] & 7,
                operand_values[2] & 15,
                operand_values[3] & 3,
                operand_values[4] & 3,
                operand_values[5] & 15,
            ) {
                continue;
            }

            // We use the test values to create the instruction encoding.
            let mut initial_insn = insn_base;
            initial_insn |= (operand_values[0] & 15) << 16;
            initial_insn |= (operand_values[1] & 7) << 12;
            initial_insn |= (operand_values[2] & 15) << 8;
            initial_insn |= (operand_values[3] & 3) << 6;
            initial_insn |= (operand_values[4] & 3) << 4;
            initial_insn |= (operand_values[5] & 15) << 0;
            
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
                continue;
            }
            llvm_decoded_insn_count += 1;

            // LLVM returns an array of string, since we disassembled one instruction
            // we only need the first one.
            let llvm_insn_formatted = llvm_insn_array[0].clone();
            let llvm_insn_formatted = llvm_insn_formatted
                .split_once(" /")
                .unwrap_or((llvm_insn_formatted.as_str(), ""))
                .0.to_owned();

            // TODO: We skip hints for now.
            if llvm_insn_formatted.starts_with("hint") {
                continue;
            }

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
            
            let mut charm_insn_bytes = encoder.take();
            formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

            charm_decoded_insn_count += 1;

            // We make sure both the encoded and formatted instruction correspond to
            // LLVM's output.
            assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            
            // Instructions are sometimes decoded from incorrect encodings, thus
            // the re-encoded (and now correct) version won't match the original one.
            // To address this, we take Charm's output and disassemble it using
            // LLVM. We then compare the formatted instruction to the one returned
            // by Charm and make sure they correspond.
            if charm_insn_bytes != initial_insn_bytes {
                let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                let llvm_insn_formatted = llvm_insn_array[0].clone();
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            }
        }

        // Make sure that at least one instrution was decoded, and that LLVM and
        // Charm decoded the same amount of instructions.
        assert!(
            llvm_decoded_insn_count != 0 
            || charm_decoded_insn_count == llvm_decoded_insn_count
        );
        }

    #[test]
    fn test_it_adds_r_t3_alt_1() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, Rn: u32, imm3: u32, Rd: u32, imm2: u32, stype: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b1) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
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
        let insn_base = 0b11101011000100000000000000000000u32;

        for cond in 0..15 {
            // TODO:
            if cond == 14 {
                continue;
            }

            // Bitwidths of variable fields used in the encoding.
            let operand_values_bitwidths = [4, 3, 4, 2, 2, 4];

            // The iterator that will generate values for each variable fields.
            let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

            // The number of instructions Charm was able to decode.
            let mut charm_decoded_insn_count = 0;
            // The number of instructions LLVM was able to decode.
            let mut llvm_decoded_insn_count = 0;

            for operand_values in operand_values_iter {
                // Make sure the generated values correspond to the current instruction.
                if !insn_fields_check(
                    117,
                    8,
                    1,
                    0,
                    operand_values[0] & 15,
                    operand_values[1] & 7,
                    operand_values[2] & 15,
                    operand_values[3] & 3,
                    operand_values[4] & 3,
                    operand_values[5] & 15,
                ) {
                    continue;
                }

                // We use the test values to create the instruction encoding.
                let mut initial_insn = insn_base;
                initial_insn |= (operand_values[0] & 15) << 16;
                initial_insn |= (operand_values[1] & 7) << 12;
                initial_insn |= (operand_values[2] & 15) << 8;
                initial_insn |= (operand_values[3] & 3) << 6;
                initial_insn |= (operand_values[4] & 3) << 4;
                initial_insn |= (operand_values[5] & 15) << 0;
                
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
                    continue;
                }

                llvm_decoded_insn_count += 1;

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

                let mut charm_insn_bytes = encoder.take();
                formatter.format(&mut charm_it_formatted, &config, &charm_it).unwrap();
                formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

                charm_decoded_insn_count += 1;

                // We make sure both the encoded and formatted instruction correspond to
                // LLVM's output.
                assert_eq!(charm_it_formatted, llvm_it_formatted);
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);

                // Instructions are sometimes decoded from incorrect encodings, thus
                // the re-encoded (and now correct) version won't match the original one.
                // To address this, we take Charm's output and disassemble it using
                // LLVM. We then compare the formatted instruction to the one returned
                // by Charm and make sure they correspond.
                if charm_insn_bytes != initial_insn_bytes {
                    let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                    let llvm_insn_formatted = llvm_insn_array[1].clone();
                    assert_eq!(charm_insn_formatted, llvm_insn_formatted);
                }
            }

            // Make sure that at least one instrution was decoded, and that LLVM and
            // Charm decoded the same amount of instructions.
            assert!(
                llvm_decoded_insn_count != 0 
                || charm_decoded_insn_count == llvm_decoded_insn_count
            );
            }
    }

    #[test]
    fn test_adds_r_t3_alt_2() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, Rn: u32, imm3: u32, Rd: u32, imm2: u32, stype: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b1) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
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
        let insn_base = 0b11101011000100000000000000000000u32;

        // Bitwidths of variable fields used in the encoding.
        let operand_values_bitwidths = [4, 3, 4, 2, 2, 4];

        // The iterator that will generate values for each variable fields.
        let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

        // The number of instructions Charm was able to decode.
        let mut charm_decoded_insn_count = 0;
        // The number of instructions LLVM was able to decode.
        let mut llvm_decoded_insn_count = 0;

        for operand_values in operand_values_iter {
            // Make sure the generated values correspond to the current instruction.
            if !insn_fields_check(
                117,
                8,
                1,
                0,
                operand_values[0] & 15,
                operand_values[1] & 7,
                operand_values[2] & 15,
                operand_values[3] & 3,
                operand_values[4] & 3,
                operand_values[5] & 15,
            ) {
                continue;
            }

            // We use the test values to create the instruction encoding.
            let mut initial_insn = insn_base;
            initial_insn |= (operand_values[0] & 15) << 16;
            initial_insn |= (operand_values[1] & 7) << 12;
            initial_insn |= (operand_values[2] & 15) << 8;
            initial_insn |= (operand_values[3] & 3) << 6;
            initial_insn |= (operand_values[4] & 3) << 4;
            initial_insn |= (operand_values[5] & 15) << 0;
            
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
                continue;
            }
            llvm_decoded_insn_count += 1;

            // LLVM returns an array of string, since we disassembled one instruction
            // we only need the first one.
            let llvm_insn_formatted = llvm_insn_array[0].clone();
            let llvm_insn_formatted = llvm_insn_formatted
                .split_once(" /")
                .unwrap_or((llvm_insn_formatted.as_str(), ""))
                .0.to_owned();

            // TODO: We skip hints for now.
            if llvm_insn_formatted.starts_with("hint") {
                continue;
            }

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
            
            let mut charm_insn_bytes = encoder.take();
            formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

            charm_decoded_insn_count += 1;

            // We make sure both the encoded and formatted instruction correspond to
            // LLVM's output.
            assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            
            // Instructions are sometimes decoded from incorrect encodings, thus
            // the re-encoded (and now correct) version won't match the original one.
            // To address this, we take Charm's output and disassemble it using
            // LLVM. We then compare the formatted instruction to the one returned
            // by Charm and make sure they correspond.
            if charm_insn_bytes != initial_insn_bytes {
                let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                let llvm_insn_formatted = llvm_insn_array[0].clone();
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);
            }
        }

        // Make sure that at least one instrution was decoded, and that LLVM and
        // Charm decoded the same amount of instructions.
        assert!(
            llvm_decoded_insn_count != 0 
            || charm_decoded_insn_count == llvm_decoded_insn_count
        );
        }

    #[test]
    fn test_it_adds_r_t3_alt_2() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, op1: u32, S: u32, field_15: u32, Rn: u32, imm3: u32, Rd: u32, imm2: u32, stype: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1110101) {
                return false;
            }
            if !(op1 == 0b1000) {
                return false;
            }
            if !(S == 0b1) {
                return false;
            }
            if !(Rn != 0b1101) {
                return false;
            }
            if !(field_15 == 0b0) {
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
        let insn_base = 0b11101011000100000000000000000000u32;

        for cond in 0..15 {
            // TODO:
            if cond == 14 {
                continue;
            }

            // Bitwidths of variable fields used in the encoding.
            let operand_values_bitwidths = [4, 3, 4, 2, 2, 4];

            // The iterator that will generate values for each variable fields.
            let operand_values_iter = TestIterator::new(&operand_values_bitwidths);

            // The number of instructions Charm was able to decode.
            let mut charm_decoded_insn_count = 0;
            // The number of instructions LLVM was able to decode.
            let mut llvm_decoded_insn_count = 0;

            for operand_values in operand_values_iter {
                // Make sure the generated values correspond to the current instruction.
                if !insn_fields_check(
                    117,
                    8,
                    1,
                    0,
                    operand_values[0] & 15,
                    operand_values[1] & 7,
                    operand_values[2] & 15,
                    operand_values[3] & 3,
                    operand_values[4] & 3,
                    operand_values[5] & 15,
                ) {
                    continue;
                }

                // We use the test values to create the instruction encoding.
                let mut initial_insn = insn_base;
                initial_insn |= (operand_values[0] & 15) << 16;
                initial_insn |= (operand_values[1] & 7) << 12;
                initial_insn |= (operand_values[2] & 15) << 8;
                initial_insn |= (operand_values[3] & 3) << 6;
                initial_insn |= (operand_values[4] & 3) << 4;
                initial_insn |= (operand_values[5] & 15) << 0;
                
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
                    continue;
                }

                llvm_decoded_insn_count += 1;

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

                let mut charm_insn_bytes = encoder.take();
                formatter.format(&mut charm_it_formatted, &config, &charm_it).unwrap();
                formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

                charm_decoded_insn_count += 1;

                // We make sure both the encoded and formatted instruction correspond to
                // LLVM's output.
                assert_eq!(charm_it_formatted, llvm_it_formatted);
                assert_eq!(charm_insn_formatted, llvm_insn_formatted);

                // Instructions are sometimes decoded from incorrect encodings, thus
                // the re-encoded (and now correct) version won't match the original one.
                // To address this, we take Charm's output and disassemble it using
                // LLVM. We then compare the formatted instruction to the one returned
                // by Charm and make sure they correspond.
                if charm_insn_bytes != initial_insn_bytes {
                    let llvm_insn_array = llvm_disassemble(llvm_disassembler, &mut charm_insn_bytes, 0);
                    let llvm_insn_formatted = llvm_insn_array[1].clone();
                    assert_eq!(charm_insn_formatted, llvm_insn_formatted);
                }
            }

            // Make sure that at least one instrution was decoded, and that LLVM and
            // Charm decoded the same amount of instructions.
            assert!(
                llvm_decoded_insn_count != 0 
                || charm_decoded_insn_count == llvm_decoded_insn_count
            );
            }
    }
}