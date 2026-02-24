#[cfg(test)]
mod tests {
    use crate::*;
    use charm::core::a64::config::*;
    use charm::core::a64::decoder::*;
    use charm::core::a64::encoder::*;
    use charm::core::a64::formatter::*;

    #[test]
    fn test_retaa_64e_branch_reg() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, Z: u32, field_23: u32, op: u32, op2: u32, field_15: u32, A: u32, M: u32, Rn: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1101011) {
                return false;
            }
            if !(Z == 0b0) {
                return false;
            }
            if !(field_23 == 0b0) {
                return false;
            }
            if !(op == 0b10) {
                return false;
            }
            if !(op2 == 0b11111) {
                return false;
            }
            if !(field_15 == 0b00) {
                return false;
            }
            if !(A == 0b1) {
                return false;
            }
            if !(M == 0b0) {
                return false;
            }
            if !(Rn == 0b11111) {
                return false;
            }
            if !(Rm == 0b11111) {
                return false;
            }
            return true;
        }

        let llvm_disassembler = llvm_create_disassembler(
            "aarch64",
            "cortex-a725",
            "+v9.6a,+cssc,+mte,+cpa,+pauth,+pauth-lr,+gcs,+ls64,+rcpc3,+lse128,+d128,+the",
        ).unwrap();

        // The instruction encoding with only fixed values.
        let insn_base = 0b11010110010111110000101111111111u32;

        // The instruction has no operand, we decode it using the base encoding only.
        let initial_insn = insn_base;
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
        assert_eq!(charm_insn_size, 4);
        let charm_insn_bytes = encoder.take();
        formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

        // We make sure both the encoded and formatted instruction correspond to
        // LLVM's output.

        assert_eq!(charm_insn_bytes, initial_insn_bytes);
        assert_eq!(charm_insn_formatted, llvm_insn_formatted);
        
    }

    #[test]
    fn test_retab_64e_branch_reg() {
        // Checks if the values of each field corresponds to the ones expected by
        // the instruction currently being tested. This allows us to detect and
        // skip generated values that would make the resulting encoding correspond
        // to another instruction.
        #[allow(non_snake_case, unused)] 
        fn insn_fields_check(field_31: u32, Z: u32, field_23: u32, op: u32, op2: u32, field_15: u32, A: u32, M: u32, Rn: u32, Rm: u32) -> bool {
            if !(field_31 == 0b1101011) {
                return false;
            }
            if !(Z == 0b0) {
                return false;
            }
            if !(field_23 == 0b0) {
                return false;
            }
            if !(op == 0b10) {
                return false;
            }
            if !(op2 == 0b11111) {
                return false;
            }
            if !(field_15 == 0b00) {
                return false;
            }
            if !(A == 0b1) {
                return false;
            }
            if !(M == 0b1) {
                return false;
            }
            if !(Rn == 0b11111) {
                return false;
            }
            if !(Rm == 0b11111) {
                return false;
            }
            return true;
        }

        let llvm_disassembler = llvm_create_disassembler(
            "aarch64",
            "cortex-a725",
            "+v9.6a,+cssc,+mte,+cpa,+pauth,+pauth-lr,+gcs,+ls64,+rcpc3,+lse128,+d128,+the",
        ).unwrap();

        // The instruction encoding with only fixed values.
        let insn_base = 0b11010110010111110000111111111111u32;

        // The instruction has no operand, we decode it using the base encoding only.
        let initial_insn = insn_base;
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
        assert_eq!(charm_insn_size, 4);
        let charm_insn_bytes = encoder.take();
        formatter.format(&mut charm_insn_formatted, &config, &charm_insn).unwrap();

        // We make sure both the encoded and formatted instruction correspond to
        // LLVM's output.

        assert_eq!(charm_insn_bytes, initial_insn_bytes);
        assert_eq!(charm_insn_formatted, llvm_insn_formatted);
        
    }
}